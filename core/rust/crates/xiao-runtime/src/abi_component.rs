//! 独立 Runtime 组件与核心 ABI 的线程作用域、借读及结果交付。

use std::any::Any;
use std::sync::Arc;

use super::{abi_data, abi_env, abi_time, *};
use crate::time::TimeContext;
use crate::{RuntimeCancellation, component_support::ComponentHandle};

/// 为组件复用 C 边界保护、槽校验与输出盒预约。
pub use super::abi_data::{OutputBox, guarded, invalid_slot, validate_output};
/// 将已校验结果与错误写回核心 ABI 槽。
pub use super::{status_from_error, write_value};

/// 一次组件操作借用原生入口的启动授权与运行控制。
pub struct Run(Option<Arc<abi_env::NativeEnvironment>>);

impl Run {
    /// 捕获当前入口，供本次操作的安全点重复访问。
    pub fn current() -> Self {
        Self(abi_env::entry_environment())
    }

    /// 将调用参数与启动授权取交集。
    pub fn capabilities(&self, requested: u64) -> u64 {
        requested & self.0.as_ref().map_or(u64::MAX, |entry| entry.capabilities)
    }

    /// Require a controlled entry grant before enabling a component capability.
    pub fn scoped_capabilities(&self, requested: u64) -> u64 {
        requested & self.0.as_ref().map_or(0, |entry| entry.capabilities)
    }

    /// 返回映射到宿主单调钟的运行期限。
    pub fn deadline(&self) -> Option<Instant> {
        self.0
            .as_deref()
            .and_then(abi_env::NativeEnvironment::deadline)
    }

    /// 检查入口中断和独立任务取消。
    pub fn checkpoint(&self) -> Result<(), i32> {
        abi_data::checkpoint(self.0.as_deref())
    }

    /// Attach a classified secondary diagnostic to an already reported interruption.
    pub fn suppress_on_interruption(&self, error: RuntimeError) {
        PENDING_ERROR.with_borrow_mut(|pending| match pending {
            Some(PendingError::Recoverable(primary)) => primary.push_suppressed(error),
            Some(PendingError::Fatal(primary)) => primary.push_suppressed(FatalError::new(
                FatalKind::Internal,
                error.code(),
                error.message_id(),
                error.message(),
            )),
            None => (),
        });
    }

    /// Obtain or publish sendable state shared by every task of this controlled entry.
    pub fn shared_request<T: Any + Send + Sync>(
        &self,
        create: impl FnOnce() -> RuntimeResult<T>,
    ) -> RuntimeResult<Arc<T>> {
        let Some(entry) = &self.0 else {
            return create().map(Arc::new);
        };
        let lock = || {
            entry
                .shared_components
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        let find = |components: &[Arc<dyn Any + Send + Sync>]| {
            components
                .iter()
                .find(|value| value.is::<T>())
                .and_then(|value| value.clone().downcast::<T>().ok())
        };
        if let Some(current) = find(&lock()) {
            return Ok(current);
        }
        let candidate = Arc::new(create()?);
        let mut components = lock();
        if let Some(current) = find(&components) {
            return Ok(current);
        }
        components.try_reserve(1).map_err(|_| {
            RuntimeError::new(
                crate::RuntimeErrorKind::Resource,
                crate::ALLOCATION_CODE,
                "runtime.allocation",
                "Cannot allocate component admission state",
            )
        })?;
        components.push(candidate.clone());
        Ok(candidate)
    }
}

/// 返回挂接宿主等待通知所需的任务取消上下文。
pub fn current_cancellation() -> Option<RuntimeCancellation> {
    crate::scheduler::current_cancellation_context()
}

/// Attach a component cause to the pending host diagnostic without changing its classification.
pub fn suppress_pending(error: RuntimeError) {
    PENDING_ERROR.with_borrow_mut(|pending| match pending.as_mut() {
        Some(PendingError::Recoverable(primary)) => primary.push_suppressed(error),
        Some(PendingError::Fatal(primary)) => {
            let mut cause = FatalError::new(
                FatalKind::Internal,
                error.code(),
                error.message_id(),
                error.message(),
            );
            for (name, value) in error.params() {
                cause = cause.with_param(name.clone(), value.clone());
            }
            primary.push_suppressed(cause);
        }
        None => {}
    });
}

/// 按需建立当前请求的组件上下文，并注册原生语句安全点的检查函数。
pub fn context<T: Any + Clone>(
    create: impl FnOnce(Arc<TimeContext>) -> T,
    checkpoint: fn(&dyn Any) -> RuntimeResult<()>,
) -> T {
    request_context(|| create(current_clock()), checkpoint)
}

/// Borrow the native clock from an authorized component operation.
pub fn current_clock() -> Arc<TimeContext> {
    abi_time::current_clock()
}

/// Register a component without obtaining a clock during input validation.
pub fn request_context<T: Any + Clone>(
    create: impl FnOnce() -> T,
    checkpoint: fn(&dyn Any) -> RuntimeResult<()>,
) -> T {
    abi_env::ENTRY_COMPONENT.with_borrow_mut(|scope| {
        if let Some(current) = scope.iter().find_map(|e| e.context.downcast_ref::<T>()) {
            return current.clone();
        }
        let current = create();
        scope.push(abi_env::ComponentEntry {
            context: Box::new(current.clone()),
            checkpoint,
        });
        current
    })
}

/// 借读并校验普通参数槽及拥有线程。
///
/// # Safety
/// 输入槽中的句柄须满足 C ABI 的有效性要求。
pub unsafe fn borrow_value(input: &XiaoValue) -> Result<RuntimeValue, i32> {
    unsafe { abi_value_validation::validate_structure_checked(input, false, true) }
        .map_err(invalid_slot)?;
    unsafe { value_to_runtime(input) }.map_err(invalid_slot)
}

/// 校验并借出指定种类的组件句柄。
///
/// # Safety
/// 输入槽须标为预期的组件类型，其句柄须满足 C ABI 的有效性要求。
pub unsafe fn borrow_handle(
    input: &XiaoValue,
    tag: RuntimeTypeTag,
) -> Result<ComponentHandle, i32> {
    unsafe { abi_value_validation::validate_structure_checked(input, false, true) }
        .map_err(invalid_slot)?;
    unsafe { expect_strong(input.payload.handle, tag) }
        .map(ComponentHandle::from_strong_handle)
        .map_err(invalid_slot)
}

/// 精确测试使用的作用域与值槽构造。
#[cfg(feature = "test-failpoints")]
pub mod testing {
    use super::*;

    /// 进入与外层请求隔离的原生作用域。
    pub fn enter_scope() -> impl Drop {
        abi_env::enter_environment(None)
    }
    /// Install a native request with an explicit authorization mask.
    pub fn enter_scope_with_capabilities(capabilities: u64) -> impl Drop {
        abi_env::enter_test_environment(capabilities)
    }

    /// 使用通用路径构造测试拥有槽。
    pub fn owned_value(value: &RuntimeValue) -> Result<XiaoValue, i32> {
        runtime_to_value(value)
    }

    /// 返回结果盒故障注入的目标分配大小。
    pub fn output_box_size() -> usize {
        size_of::<AbiStrong>()
    }
}
