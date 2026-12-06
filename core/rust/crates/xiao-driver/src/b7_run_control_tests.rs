//! 从真实 Xiao 源码到密码内核的根控制证据。

use std::cell::Cell;

use super::{RunResult, VmEvent, VmRunOutcome};

/// 驱动器检查根控制并丢弃 VM 结果之前的观测。
#[derive(Clone, Copy, Debug)]
struct VmObservation {
    cancelled: bool,
    has_value: bool,
    user_events: usize,
    dropped_events: usize,
}

thread_local! {
    static VM_OUTCOME: Cell<Option<VmObservation>> = const { Cell::new(None) };
}

/// 保留被根控制拒绝覆盖前的真实 VM 结果和输出计数。
pub(super) fn observe_vm(outcome: &VmRunOutcome) {
    VM_OUTCOME.set(Some(VmObservation {
        cancelled: matches!(outcome.result, RunResult::Cancelled),
        has_value: outcome.value.is_some(),
        user_events: outcome
            .events
            .iter()
            .filter(|event| matches!(event, VmEvent::IntrinsicOutput { .. }))
            .count(),
        dropped_events: outcome.dropped_events,
    }));
}

/// 冻结的三个 B7 平台均执行同一组测试。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod supported {
    use std::{cell::RefCell, rc::Rc, sync::mpsc, thread, time::Duration};

    use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_CRYPTO, CAPABILITY_STDOUT};
    use xiao_runtime::b7_evidence::{BudgetUsage, Event, budget_usage, with_observer};

    use super::super::{
        CancellationToken, DeadlineClock, DriverOutcome, DriverPhase, DriverRequest,
        FrontendRequest, FrontendVmDriver, Instant,
    };
    use super::{VM_OUTCOME, VmObservation};

    /// 秘密创建成功时打印其长度，再调用公开销毁入口。
    const CSPRNG_SOURCE: &str = "import std.csprng as csprng\n\
        secret = csprng.read(32)\nprint(csprng.size(secret))\ncsprng.destroy(secret)\n";
    /// TLS 创建成功时从待发队列取一次数据，无网络连接。
    const TLS_SOURCE: &str = "import std.tls as tls\n\
        session = tls.client(\"example.com\", \"\", 5000)\n\
        print(len(tls.take_output(session, 16384)) > 0)\ntls.destroy(session)\n";
    /// 取消之后的正常源返回及紧随其后的中断检查。
    const INTERRUPTED_ENTROPY: [Event; 3] = [
        Event::EntropyWaiting,
        Event::EntropyReturned { filled: true },
        Event::EntropyPostCheck { interrupted: true },
    ];

    /// 授予密码调用和成功对照所需的时钟、密码、输出能力。
    fn request(source: &str) -> DriverRequest {
        DriverRequest::new(FrontendRequest::from_text(source))
            .with_capabilities(CAPABILITY_CLOCK | CAPABILITY_CRYPTO | CAPABILITY_STDOUT)
            .unwrap()
    }

    /// 串行捕获内核检查点及 VM 结果，核对真实计数器在调用前后均为空。
    fn run_observed(
        request: &DriverRequest,
        mut checkpoint: impl FnMut(Event) + 'static,
    ) -> (DriverOutcome, VmObservation, Vec<Event>) {
        assert_eq!(budget_usage(), BudgetUsage::default());
        VM_OUTCOME.set(None);
        let events = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&events);
        let outcome = with_observer(
            move |event| {
                recorded.borrow_mut().push(event);
                checkpoint(event);
            },
            || FrontendVmDriver::new().run(request),
        );
        let vm = VM_OUTCOME
            .take()
            .unwrap_or_else(|| panic!("必须实际执行 VM：{outcome:?}"));
        assert_eq!(budget_usage(), BudgetUsage::default());
        (outcome, vm, events.take())
    }

    /// 核对根控制结果、零用户输出及无丢失事件。
    fn assert_rejected(outcome: DriverOutcome, vm: VmObservation, expected: &str) {
        let DriverOutcome::Rejected(error) = outcome else {
            panic!("应由驱动器以 {expected} 拒绝，实际为 {outcome:?}");
        };
        assert_eq!(error.phase(), DriverPhase::Control);
        assert_eq!(error.code(), expected);
        assert!(vm.cancelled);
        assert!(!vm.has_value);
        assert_eq!(vm.user_events, 0);
        assert_eq!(vm.dropped_events, 0);
    }

    #[test]
    /// 在两种真实内核调用内推进根控制，验证两种并见顺序及仅根截止。
    fn driver_root_control_matrix() {
        /// 到达当前内核检查点后才依指定顺序呈现两种根信号。
        enum Signal {
            Cancel,
            Deadline,
        }
        use Signal::{Cancel, Deadline};

        let timeout = Duration::from_secs(1);
        for (operation, source, publication) in [
            ("csprng.read", CSPRNG_SOURCE, Event::SecretPublished),
            ("tls.client", TLS_SOURCE, Event::TlsSessionPublished),
        ] {
            let (outcome, vm, events) = run_observed(&request(source), |_| {});
            assert!(outcome.is_success(), "{operation}: {outcome:?}");
            assert_eq!(vm.user_events, 1);
            assert_eq!(vm.dropped_events, 0);
            assert_eq!(
                events.iter().filter(|&&event| event == publication).count(),
                1
            );
            println!("B7-7F operation={operation} case=uninterrupted user_events=1 published=1");

            for (case, arrivals, expected) in [
                (
                    "deadline_only",
                    &[(Deadline, (false, true))] as &[_],
                    "X09-DRIVER-002",
                ),
                (
                    "cancel_then_deadline",
                    &[(Cancel, (true, false)), (Deadline, (true, true))],
                    "X09-DRIVER-001",
                ),
                (
                    "deadline_then_cancel",
                    &[(Deadline, (false, true)), (Cancel, (true, true))],
                    "X09-DRIVER-001",
                ),
            ] {
                let start = Instant::now();
                let deadline = start + timeout;
                let token = CancellationToken::new();
                let request = request(source)
                    .with_cancellation(token.clone())
                    .with_timeout(timeout);
                let (outcome, vm, events) = DeadlineClock::with_time(start, || {
                    run_observed(&request, move |event| {
                        let held = budget_usage();
                        match (publication, event) {
                            (Event::SecretPublished, Event::EntropyWaiting) => {
                                assert_eq!(held.secret_slots, 1);
                                assert_eq!(held.tls_sessions, 0);
                                assert_eq!(held.protected_bytes, 32);
                            }
                            (Event::TlsSessionPublished, Event::TlsHelloStaged { bytes }) => {
                                assert!(bytes > 0);
                                assert_eq!(held.secret_slots, 0);
                                assert_eq!(held.tls_sessions, 1);
                                assert!(held.protected_bytes > 0);
                            }
                            _ => return,
                        }
                        assert_eq!(held.entropy_slots, 1);
                        let flags = || (token.is_cancelled(), DeadlineClock::now() >= deadline);
                        assert_eq!(flags(), (false, false));
                        for (signal, expected_flags) in arrivals {
                            match signal {
                                Cancel => token.cancel(),
                                Deadline => DeadlineClock::set(deadline),
                            }
                            assert_eq!(flags(), *expected_flags);
                        }
                        println!(
                            "B7-7F operation={operation} case={case} stage={event:?} held={held:?} first={:?} final={:?}",
                            arrivals[0].1,
                            flags(),
                        );
                    })
                });
                assert_rejected(outcome, vm, expected);
                if publication == Event::SecretPublished {
                    assert_eq!(events, INTERRUPTED_ENTROPY);
                } else {
                    assert!(matches!(events.as_slice(), [Event::TlsHelloStaged { .. }]));
                }
                println!(
                    "B7-7F operation={operation} case={case} driver={expected} vm_cancelled=true user_events=0 dropped_events=0 published=0 released={:?}",
                    budget_usage(),
                );
            }
        }
    }

    #[test]
    /// 在同一次系统源调用内闭合等待、跨线程根取消、返回及返回后检查。
    fn csprng_root_cancel_during_entropy_wait() {
        let token = CancellationToken::new();
        let request = request(CSPRNG_SOURCE).with_cancellation(token.clone());
        let origin = Instant::now();
        let watchdog = Duration::from_secs(30);
        let (outcome, vm, events) = thread::scope(|scope| {
            let (entered_tx, entered_rx) = mpsc::sync_channel(0);
            let (release_tx, release_rx) = mpsc::channel();
            let canceller = scope.spawn(move || {
                entered_rx
                    .recv_timeout(watchdog)
                    .expect("等待进入系统源门闩");
                assert!(!token.is_cancelled());
                token.cancel();
                release_tx.send(Instant::now()).expect("放行系统源门闩");
            });
            let run = run_observed(&request, move |event| match event {
                Event::EntropyWaiting => {
                    let entered = Instant::now();
                    let held = budget_usage();
                    assert_eq!(
                        held,
                        BudgetUsage {
                            secret_slots: 1,
                            entropy_slots: 1,
                            tls_sessions: 0,
                            protected_bytes: 32,
                        }
                    );
                    println!(
                        "B7-7F entropy_wait_enter_ns={} held={held:?}",
                        (entered - origin).as_nanos()
                    );
                    entered_tx.send(()).expect("通知取消线程已进入门闩");
                    let cancelled = release_rx
                        .recv_timeout(watchdog)
                        .expect("等待根取消与门闩放行");
                    let released = Instant::now();
                    assert!(entered <= cancelled && cancelled <= released);
                    println!(
                        "B7-7F root_cancel_ns={} entropy_wait_release_ns={} entropy_wait_ns={}",
                        (cancelled - origin).as_nanos(),
                        (released - origin).as_nanos(),
                        (released - entered).as_nanos(),
                    );
                }
                Event::EntropyReturned { filled } => println!(
                    "B7-7F entropy_system_return_ns={} filled={filled}",
                    origin.elapsed().as_nanos(),
                ),
                Event::EntropyPostCheck { interrupted } => println!(
                    "B7-7F entropy_post_checkpoint_ns={} interrupted={interrupted}",
                    origin.elapsed().as_nanos(),
                ),
                _ => {}
            });
            canceller.join().unwrap();
            run
        });
        assert_eq!(events, INTERRUPTED_ENTROPY);
        assert_rejected(outcome, vm, "X09-DRIVER-001");
        println!(
            "B7-7F operation=csprng.read case=entropy_wait driver=X09-DRIVER-001 vm_cancelled=true user_events=0 dropped_events=0 secret_published=0 released={:?}",
            budget_usage(),
        );
    }
}
