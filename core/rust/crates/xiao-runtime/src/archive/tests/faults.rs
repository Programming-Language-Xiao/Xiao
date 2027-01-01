//! 故障只在安装注入器的测试线程生效。

use std::{cell::RefCell, io};

/// 允许在实际宿主调用前重现稳定的错误或状态变化。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::archive) enum Step {
    OpenInput,
    Read,
    Write,
    Sync,
    Discard,
}

type Inject = Box<dyn FnMut(Step) -> io::Result<()>>;

thread_local! {
    static INJECT: RefCell<Option<Inject>> = const { RefCell::new(None) };
}

/// 测试结束或展开时清除注入器。
struct Reset;

impl Drop for Reset {
    fn drop(&mut self) {
        INJECT.take();
    }
}

/// 在一个用例内安装注入器。
pub(in crate::archive) fn with<T>(
    inject: impl FnMut(Step) -> io::Result<()> + 'static,
    operation: impl FnOnce() -> T,
) -> T {
    assert!(INJECT.replace(Some(Box::new(inject))).is_none());
    let _reset = Reset;
    operation()
}

/// 允许真实调用继续，或在它的错误处理入口交付模拟错误。
pub(in crate::archive) fn check(step: Step) -> io::Result<()> {
    INJECT.with_borrow_mut(|inject| inject.as_mut().map_or(Ok(()), |inject| inject(step)))
}
