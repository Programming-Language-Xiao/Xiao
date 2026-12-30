//! Request-owned slots. Weak registrations allow both last-reference release and request cleanup.

use std::any::Any;
use std::cell::{RefCell, RefMut};
use std::rc::{Rc, Weak};

use xiao_runtime::component_support::{ComponentHandle, ObjectPayload};
use xiao_runtime::{ObjectLayout, RuntimeError, RuntimeResult, RuntimeTypeTag, WeakHandle};
use xiao_runtime_db::{Error, Permit, Quota};

use crate::{connection::Connection, resp::Item};

/// 一个请求内每种资源允许同时持有的句柄数量。
const REQUEST_LIMIT: usize = 8;
/// 进程内每种资源允许同时占用的配额。
const PROCESS_LIMIT: usize = 32;
/// 打开中和已打开的 Redis 连接共用的进程配额。
static CONNECTIONS: Quota<PROCESS_LIMIT> = Quota::new();
/// 已预约和已发布的 Redis 结果共用的进程配额。
static RESULTS: Quota<PROCESS_LIMIT> = Quota::new();

#[derive(Default)]
/// 一次执行请求持有的连接与已物化结果登记表。
pub(crate) struct Request {
    connections: Registry<Connection>,
    results: Registry<Vec<Item>>,
}

impl Request {
    /// 在拨号前预约请求连接槽和进程配额。
    pub(crate) fn reserve_connection(self: &Rc<Self>) -> RuntimeResult<ComponentHandle> {
        self.connections.reserve(self, &CONNECTIONS)
    }

    /// 在发送命令前预约结果槽和进程配额。
    pub(crate) fn reserve_result(self: &Rc<Self>) -> RuntimeResult<ComponentHandle> {
        self.results.reserve(self, &RESULTS)
    }
}

/// 为可登记的资源提供句柄标签和拥有内存的计量方式。
pub(crate) trait Resource: 'static {
    const TAG: RuntimeTypeTag;
    /// 计算为运行时对象统计所持有的堆字节数。
    fn owned_bytes(value: &Self) -> usize;
}

impl Resource for Connection {
    const TAG: RuntimeTypeTag = RuntimeTypeTag::RedisConnection;

    /// socket 连接无需计入由此句柄持有的堆缓冲区。
    fn owned_bytes(_: &Self) -> usize {
        0
    }
}

impl Resource for Vec<Item> {
    const TAG: RuntimeTypeTag = RuntimeTypeTag::RedisResult;

    /// 按结果向量容量和各 bulk 值缓冲区容量计算堆占用。
    fn owned_bytes(items: &Self) -> usize {
        items
            .capacity()
            .saturating_mul(size_of::<Item>())
            .saturating_add(
                items
                    .iter()
                    .map(|item| match item {
                        Item::Bytes(bytes) => bytes.capacity(),
                        Item::Nil | Item::Int(_) => 0,
                    })
                    .sum::<usize>(),
            )
    }
}

/// 用固定容量的弱句柄槽记录一种请求资源。
struct Registry<T: Resource> {
    entries: RefCell<[Option<WeakHandle>; REQUEST_LIMIT]>,
    resource: std::marker::PhantomData<T>,
}

impl<T: Resource> Default for Registry<T> {
    /// 创建全部条目为空的请求登记表。
    fn default() -> Self {
        Self {
            entries: Default::default(),
            resource: std::marker::PhantomData,
        }
    }
}

impl<T: Resource> Registry<T> {
    /// 分配带进程配额的资源槽，并在请求登记表中记录对其的弱引用。
    fn reserve(
        &self,
        request: &Rc<Request>,
        quota: &'static Quota<PROCESS_LIMIT>,
    ) -> RuntimeResult<ComponentHandle> {
        let mut entries = self.entries.try_borrow_mut().map_err(|_| Error::State)?;
        let entry = entries
            .iter_mut()
            .find(|entry| {
                let Some(handle) = entry.as_ref().and_then(|weak| weak.upgrade().ok()) else {
                    return true;
                };
                ComponentHandle::from_strong_handle(handle)
                    .with_payload(T::TAG, |slot: &Slot<T>| {
                        slot.state
                            .try_borrow()
                            .is_ok_and(|state| state.permit.is_none())
                    })
                    .unwrap_or(false)
            })
            .ok_or(Error::LimitExceeded)?;
        let handle = ComponentHandle::try_new(Slot::<T> {
            owner: Rc::downgrade(request),
            state: RefCell::new(State {
                value: None,
                permit: Some(quota.reserve().ok_or(Error::LimitExceeded)?),
            }),
        })?;
        *entry = Some(handle.clone().into_strong_handle().downgrade());
        Ok(handle)
    }
}

impl<T: Resource> Drop for Registry<T> {
    /// 请求销毁时关闭仍可升级的资源槽，让幸存的句柄失效。
    fn drop(&mut self) {
        for entry in self.entries.get_mut().iter().flatten() {
            if let Ok(handle) = entry.upgrade() {
                let _ = ComponentHandle::from_strong_handle(handle)
                    .with_payload_mut(|slot: &mut Slot<T>| slot.state.get_mut().close());
            }
        }
    }
}

/// 保存已发布的资源值及可独立归还的进程配额。
pub(crate) struct State<T> {
    pub(crate) value: Option<T>,
    permit: Option<Permit>,
}

impl<T> State<T> {
    /// 释放资源值并归还配额，保留可识别的已关闭状态。
    pub(crate) fn close(&mut self) {
        self.value = None;
        self.permit = None;
    }
}

/// 运行时载荷，包含弱请求归属和可变资源状态。
struct Slot<T: Resource> {
    owner: Weak<Request>,
    state: RefCell<State<T>>,
}

impl<T: Resource> ObjectPayload for Slot<T> {
    /// 返回资源种类对应的运行时标签。
    fn type_tag(&self) -> RuntimeTypeTag {
        T::TAG
    }

    /// 返回与资源标签匹配的句柄载荷布局。
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(T::TAG)
    }

    /// 在资源当前可借用时统计其持有的动态存储。
    fn owned_bytes(&self) -> usize {
        self.state
            .try_borrow()
            .ok()
            .and_then(|state| state.value.as_ref().map(T::owned_bytes))
            .unwrap_or(0)
    }

    /// 销毁句柄时关闭资源并归还配额。
    fn on_drop(&mut self) -> RuntimeResult<()> {
        self.state.get_mut().close();
        Ok(())
    }

    /// 允许运行时以已检查的类型不可变借用载荷。
    fn as_any(&self) -> &dyn Any {
        self
    }

    /// 允许运行时以已检查的类型可变借用载荷。
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// 核验标签与请求归属，取得资源状态的独占借用后执行操作。
pub(crate) fn with_slot<T: Resource, R>(
    request: &Rc<Request>,
    handle: &ComponentHandle,
    action: impl FnOnce(RefMut<'_, State<T>>) -> R,
) -> RuntimeResult<R> {
    let result = handle.with_payload(T::TAG, |slot: &Slot<T>| {
        let belongs = slot
            .owner
            .upgrade()
            .is_some_and(|owner| Rc::ptr_eq(&owner, request));
        if !belongs {
            return Err(RuntimeError::resource_closed());
        }
        let state = slot.state.try_borrow_mut().map_err(|_| Error::State)?;
        Ok(action(state))
    })?;
    if result.is_ok() {
        handle.refresh_memory_usage();
    }
    result
}

#[cfg(test)]
/// 验证请求资源配额复用及请求结束后的句柄失效。
mod tests {
    use super::*;

    #[test]
    /// 将结果配额用满后验证释放可复用槽，并检查请求销毁后的存活别名。
    fn quota_is_reused_and_request_drop_invalidates_surviving_aliases() {
        let request = Rc::new(Request::default());
        let mut results = (0..REQUEST_LIMIT)
            .map(|_| request.reserve_result().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            request.reserve_result().unwrap_err().code(),
            "DB_LIMIT_EXCEEDED"
        );
        with_slot::<Vec<Item>, _>(&request, &results[0], |mut state| state.close()).unwrap();
        results.push(request.reserve_result().unwrap());
        let surviving = results.last().unwrap().clone();
        with_slot::<Vec<Item>, _>(&request, &surviving, |mut state| {
            state.value = Some(vec![Item::Int(1)])
        })
        .unwrap();
        drop(request);
        assert!(
            surviving
                .with_payload(RuntimeTypeTag::RedisResult, |slot: &Slot<Vec<Item>>| {
                    let state = slot.state.borrow();
                    slot.owner.upgrade().is_none()
                        && state.value.is_none()
                        && state.permit.is_none()
                })
                .unwrap()
        );
    }
}
