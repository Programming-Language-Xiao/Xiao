//! 由 Cargo 启动的单线程 Linux 子进程归属回归。

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
mod linux {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use xiao_intrinsics::{
        CAPABILITY_CLOCK, CAPABILITY_CRYPTO, CryptoOperation, CryptoOperation::*,
    };
    use xiao_runtime::crypto_intrinsics::{CryptoRequest, Failure};
    use xiao_runtime::time::TimeContext;
    use xiao_runtime::{ArrayHandle, RESOURCE_CLOSED_CODE, RuntimeErrorKind, RuntimeValue};

    /// 运行一个继承的公开请求操作，检查 PID 拒绝早于首次控制回调。
    fn rejected(request: &CryptoRequest, op: CryptoOperation, args: &[&RuntimeValue]) {
        let result = request.execute(
            op,
            args,
            CAPABILITY_CLOCK | CAPABILITY_CRYPTO,
            clock(),
            || -> Result<(), ()> {
                panic!("继承的请求进入了操作检查点");
            },
        );
        assert!(matches!(result, Err(Failure::Runtime(error))
            if error.code() == RESOURCE_CLOSED_CODE && error.kind() == RuntimeErrorKind::Resource));
    }

    /// 给父进程和新请求提供固定测试钟。
    fn clock() -> Arc<TimeContext> {
        Arc::new(TimeContext::fixed(1_800_000_000_000, 0))
    }

    /// 调用正常密码分派路径。
    fn run(request: &CryptoRequest, op: CryptoOperation, args: &[&RuntimeValue]) -> RuntimeValue {
        request
            .execute(
                op,
                args,
                CAPABILITY_CLOCK | CAPABILITY_CRYPTO,
                clock(),
                || Ok::<_, ()>(()),
            )
            .unwrap()
    }

    /// 断言结果是从空明文解密出的空数组，不比较句柄身份。
    fn assert_empty(value: RuntimeValue) {
        let RuntimeValue::Array(array) = value else {
            panic!("期望数组结果");
        };
        assert!(array.is_empty());
    }

    /// 最多等待五秒，超时后终止并回收唯一的测试子进程。
    fn wait_for_child(child: libc::pid_t) {
        let end = Instant::now() + Duration::from_secs(5);
        let mut status = 0;
        loop {
            // SAFETY: child 是本测试 fork 返回的子进程 PID，status 指向可写整数。
            let result = unsafe { libc::waitpid(child, &mut status, libc::WNOHANG) };
            if result == child {
                assert!(
                    libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0,
                    "waitpid status={status}"
                );
                return;
            }
            if result < 0 {
                assert_eq!(
                    std::io::Error::last_os_error().kind(),
                    std::io::ErrorKind::Interrupted
                );
            }
            if Instant::now() >= end {
                // SAFETY: 尚未回收 child，PID 仍属于本测试。
                unsafe {
                    libc::kill(child, libc::SIGKILL);
                    while libc::waitpid(child, &mut status, 0) < 0
                        && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
                    {
                    }
                }
                panic!("Linux fork 子进程超时");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// 实际 fork 持有三类对象的进程，确认子进程须新建请求且父请求可继续。
    pub(super) fn run_probe() {
        let request = CryptoRequest::default();
        let count = RuntimeValue::Int(32);
        let auto = RuntimeValue::new_string("auto").unwrap();
        let name = RuntimeValue::new_string("example.com").unwrap();
        let alpn = RuntimeValue::new_string("").unwrap();
        let timeout = RuntimeValue::Int(120_000);
        let empty = RuntimeValue::Array(ArrayHandle::new(Vec::new()).unwrap());
        let secret = run(&request, CsprngRead, &[&count]);
        let key = run(&request, AeadNewKey, &[&auto]);
        let tls = run(&request, TlsClient, &[&name, &alpn, &timeout]);
        let frame = run(&request, AeadSeal, &[&key, &empty, &empty]);
        let inherited = [
            (CsprngSize, vec![&secret]),
            (AeadSeal, vec![&key, &empty, &empty]),
            (AeadOpen, vec![&key, &frame, &empty]),
            (TlsFeed, vec![&tls, &empty]),
            (TlsTakeOutput, vec![&tls, &count]),
        ];

        assert_eq!(std::fs::read_dir("/proc/self/task").unwrap().count(), 1);
        let parent = std::process::id();
        // SAFETY: 本入口绕过 libtest 线程，已检查 /proc 中只有当前线程。
        let child = unsafe { libc::fork() };
        assert!(child >= 0, "{}", std::io::Error::last_os_error());
        if child == 0 {
            let exit = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let pid = std::process::id();
                assert_ne!(pid, parent);
                rejected(&request, CsprngRead, &[&count]);
                let fresh = CryptoRequest::default();
                for (op, args) in &inherited {
                    rejected(&request, *op, args);
                    rejected(&fresh, *op, args);
                }
                let new_secret = run(&fresh, CsprngRead, &[&count]);
                assert_eq!(run(&fresh, CsprngSize, &[&new_secret]), count);
                let new_key = run(&fresh, AeadNewKey, &[&auto]);
                let new_frame = run(&fresh, AeadSeal, &[&new_key, &empty, &empty]);
                assert_empty(run(&fresh, AeadOpen, &[&new_key, &new_frame, &empty]));
                let new_tls = run(&fresh, TlsClient, &[&name, &alpn, &timeout]);
                let RuntimeValue::Array(output) = run(&fresh, TlsTakeOutput, &[&new_tls, &count])
                else {
                    panic!("新建 TLS 请求应有待发数据");
                };
                assert!(!output.is_empty());
            }));
            // SAFETY: 直接退出当前子进程，避开继承对象析构及父进程退出处理。
            unsafe { libc::_exit(i32::from(exit.is_err())) }
        }
        wait_for_child(child);
        assert_eq!(run(&request, CsprngSize, &[&secret]), count);
        assert_empty(run(&request, AeadOpen, &[&key, &frame, &empty]));
        let RuntimeValue::Array(output) = run(&request, TlsTakeOutput, &[&tls, &count]) else {
            panic!("父 TLS 请求应保留待发数据");
        };
        assert!(!output.is_empty());
        println!(
            "B7-FORK parent_pid={parent} child_pid={child} checks=11 error={RESOURCE_CLOSED_CODE} kind=Resource pre_checkpoint=true fresh=true parent_usable=true"
        );
    }
}

/// 单线程测试进程入口。
fn main() {
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    linux::run_probe();
}
