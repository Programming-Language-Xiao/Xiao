//! B7 测试构建观测实际密码调用的宿主阶段、发布点及进程额度。

use std::cell::RefCell;

/// 取熵、TLS 暂存与实际句柄发布的观测点。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    /// 已通过宿主调用前检查，可以在系统源阶段等待。
    EntropyWaiting,
    /// 真实系统源已返回。
    EntropyReturned {
        /// 系统源是否成功填满请求的片段。
        filled: bool,
    },
    /// 紧随系统源返回的运行检查点已经完成。
    EntropyPostCheck {
        /// 该检查点是否交付了运行中断。
        interrupted: bool,
    },
    /// TLS 已把真实 ClientHello 暂存到出站队列。
    TlsHelloStaged {
        /// 已暂存的出站字节数。
        bytes: usize,
    },
    /// 秘密材料已移交给结果句柄。
    SecretPublished,
    /// 会话材料已移交给结果句柄。
    TlsSessionPublished,
}

/// 证据用例在调用等待中和结束后读取的进程额度。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BudgetUsage {
    /// 已预约的秘密槽数。
    pub secret_slots: usize,
    /// 已预约的取熵槽数。
    pub entropy_slots: usize,
    /// 已预约的 TLS 会话槽数。
    pub tls_sessions: usize,
    /// 已预约的保护内存字节数。
    pub protected_bytes: usize,
}

/// 从内核原有计数器读取当前用量，串行证据用例独占这些计数器。
#[must_use]
pub fn budget_usage() -> BudgetUsage {
    let (secret_slots, entropy_slots) = crate::csprng::slots_used();
    BudgetUsage {
        secret_slots,
        entropy_slots,
        tls_sessions: crate::tls::sessions_used(),
        protected_bytes: crate::crypto::protected_bytes(),
    }
}

/// 同线程记录检查点或在该检查点执行证据用例的门闩。
type Observer = Box<dyn FnMut(Event)>;

thread_local! {
    static OBSERVER: RefCell<Option<Observer>> = const { RefCell::new(None) };
}

/// 在当前线程捕获一次调用的观测，退出时恢复先前的观测器。
pub fn with_observer<T>(observer: impl FnMut(Event) + 'static, run: impl FnOnce() -> T) -> T {
    /// 保证断言失败展开时也恢复观测器。
    struct Restore(Option<Observer>);

    impl Drop for Restore {
        fn drop(&mut self) {
            OBSERVER.replace(self.0.take());
        }
    }

    let _restore = Restore(OBSERVER.replace(Some(Box::new(observer))));
    run()
}

/// 仅向本线程已安装的证据观测器交付检查点。
pub(crate) fn observe(event: Event) {
    OBSERVER.with_borrow_mut(|observer| {
        if let Some(observer) = observer {
            observer(event);
        }
    });
}
