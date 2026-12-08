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
}

/// 返回挂接宿主等待通知所需的任务取消上下文。
pub fn current_cancellation() -> Option<RuntimeCancellation> {
    crate::scheduler::current_cancellation_context()
}

/// 按需建立当前请求的组件上下文，并注册原生语句安全点的检查函数。
pub fn context<T: Any + Clone>(
    create: impl FnOnce(Arc<TimeContext>) -> T,
    checkpoint: fn(&dyn Any) -> RuntimeResult<()>,
) -> T {
    abi_env::ENTRY_COMPONENT.with_borrow_mut(|scope| {
        scope
            .get_or_insert_with(|| abi_env::ComponentEntry {
                context: Box::new(create(abi_time::current_clock())),
                checkpoint,
            })
            .context
            .downcast_ref::<T>()
            .expect("原生线程的组件请求")
            .clone()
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

    /// 使用通用路径构造测试拥有槽。
    pub fn owned_value(value: &RuntimeValue) -> Result<XiaoValue, i32> {
        runtime_to_value(value)
    }

    /// 返回结果盒故障注入的目标分配大小。
    pub fn output_box_size() -> usize {
        size_of::<AbiStrong>()
    }
}
