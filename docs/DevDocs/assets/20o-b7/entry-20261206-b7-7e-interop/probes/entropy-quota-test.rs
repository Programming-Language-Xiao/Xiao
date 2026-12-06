/// 在受控熵等待前后核对实际系统读取、暂存擦除和三项预约。
#[test]
fn b7_7e_entropy_wait_returns_quota() {
    const COUNT: usize = 32;
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    for reason in ["X09-DRIVER-001", "X09-DRIVER-002"] {
        assert_released();
        assert_eq!(CLEANUP.take(), None);
        let interrupted = Cell::new(None);
        let result = thread::scope(|scope| {
            let (enter, waiting) = mpsc::sync_channel(0);
            let (resume, released) = mpsc::sync_channel(0);
            scope.spawn(move || {
                waiting.recv_timeout(Duration::from_secs(5)).unwrap();
                resume.send(reason).unwrap();
            });
            run(
                COUNT as i64,
                || interrupted.get().map_or(Ok(()), Err),
                |dest| {
                    assert_eq!(LIVE_SECRETS.load(Ordering::Relaxed), 1);
                    assert_eq!(ENTROPY_OPERATIONS.load(Ordering::Relaxed), 1);
                    assert_eq!(protected_bytes(), COUNT);
                    enter.send(()).unwrap();
                    interrupted.set(Some(released.recv_timeout(Duration::from_secs(5)).unwrap()));
                    SystemRandom::new().fill(dest).unwrap();
                    Some(dest.len())
                },
            )
        });
        assert!(matches!(result, Err(Failure::Interrupted(actual)) if actual == reason));
        assert_eq!(CLEANUP.take(), Some((COUNT, true)));
        assert_released();
        let retry = read(&RuntimeValue::Int(COUNT as i64), CAPABILITY_CRYPTO, ready).unwrap();
        assert_eq!(retry.len(), COUNT);
        drop(retry);
        assert_eq!(CLEANUP.take(), Some((COUNT, true)));
        assert_released();
        println!(
            "B7-CSPRNG-WAIT code={reason} published=false wiped_bytes={COUNT} live_secrets=0 entropy_slots=0 protected_bytes=0 retry=true"
        );
    }
}
