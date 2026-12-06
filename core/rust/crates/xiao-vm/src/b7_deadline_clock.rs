//! 驱动器与 VM 共用的测试根时钟，证据运行可在指定检查点推进时间。

use std::{cell::Cell, time::Instant};

thread_local! {
    static NOW: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// 根截止时间的时钟，未安装测试时间时读取宿主单调钟。
pub struct DeadlineClock;

impl DeadlineClock {
    /// 读取本线程在驱动器与 VM 根截止检查中共用的时刻。
    #[must_use]
    pub fn now() -> Instant {
        NOW.get().unwrap_or_else(Instant::now)
    }

    /// 设置证据运行中的当前时刻。
    pub fn set(now: Instant) {
        NOW.set(Some(now));
    }

    /// 以指定时刻执行证据用例，退出时恢复先前时钟。
    pub fn with_time<T>(now: Instant, run: impl FnOnce() -> T) -> T {
        /// 保证断言失败展开时也恢复时钟。
        struct Restore(Option<Instant>);

        impl Drop for Restore {
            fn drop(&mut self) {
                NOW.set(self.0);
            }
        }

        let _restore = Restore(NOW.replace(Some(now)));
        run()
    }
}
