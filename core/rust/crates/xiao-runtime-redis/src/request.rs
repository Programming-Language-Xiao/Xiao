//! Request-owned slots. Weak registrations allow both last-reference release and request cleanup.

use std::any::Any;
use std::cell::{RefCell, RefMut};
use std::rc::{Rc, Weak};

use xiao_runtime::component_support::{ComponentHandle, ObjectPayload};
use xiao_runtime::{ObjectLayout, RuntimeError, RuntimeResult, RuntimeTypeTag, WeakHandle};
use xiao_runtime_db::{Error, Permit, Quota};

use crate::{connection::Connection, resp::Item};

const REQUEST_LIMIT: usize = 8;
const PROCESS_LIMIT: usize = 32;
static CONNECTIONS: Quota<PROCESS_LIMIT> = Quota::new();
static RESULTS: Quota<PROCESS_LIMIT> = Quota::new();

#[derive(Default)]
pub(crate) struct Request {
    connections: Registry<Connection>,
    results: Registry<Vec<Item>>,
}

impl Request {
    pub(crate) fn reserve_connection(self: &Rc<Self>) -> RuntimeResult<ComponentHandle> {
        self.connections.reserve(self, &CONNECTIONS)
    }

    pub(crate) fn reserve_result(self: &Rc<Self>) -> RuntimeResult<ComponentHandle> {
        self.results.reserve(self, &RESULTS)
    }
}

pub(crate) trait Resource: 'static {
    const TAG: RuntimeTypeTag;
    fn owned_bytes(value: &Self) -> usize;
}

impl Resource for Connection {
    const TAG: RuntimeTypeTag = RuntimeTypeTag::RedisConnection;

    fn owned_bytes(_: &Self) -> usize {
        0
    }
}

impl Resource for Vec<Item> {
    const TAG: RuntimeTypeTag = RuntimeTypeTag::RedisResult;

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

struct Registry<T: Resource> {
    entries: RefCell<[Option<WeakHandle>; REQUEST_LIMIT]>,
    resource: std::marker::PhantomData<T>,
}

impl<T: Resource> Default for Registry<T> {
    fn default() -> Self {
        Self {
            entries: Default::default(),
            resource: std::marker::PhantomData,
        }
    }
}

impl<T: Resource> Registry<T> {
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
    fn drop(&mut self) {
        for entry in self.entries.get_mut().iter().flatten() {
            if let Ok(handle) = entry.upgrade() {
                let _ = ComponentHandle::from_strong_handle(handle)
                    .with_payload_mut(|slot: &mut Slot<T>| slot.state.get_mut().close());
            }
        }
    }
}

pub(crate) struct State<T> {
    pub(crate) value: Option<T>,
    permit: Option<Permit>,
}

impl<T> State<T> {
    pub(crate) fn close(&mut self) {
        self.value = None;
        self.permit = None;
    }
}

struct Slot<T: Resource> {
    owner: Weak<Request>,
    state: RefCell<State<T>>,
}

impl<T: Resource> ObjectPayload for Slot<T> {
    fn type_tag(&self) -> RuntimeTypeTag {
        T::TAG
    }

    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(T::TAG)
    }

    fn owned_bytes(&self) -> usize {
        self.state
            .try_borrow()
            .ok()
            .and_then(|state| state.value.as_ref().map(T::owned_bytes))
            .unwrap_or(0)
    }

    fn on_drop(&mut self) -> RuntimeResult<()> {
        self.state.get_mut().close();
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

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
mod tests {
    use super::*;

    #[test]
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
