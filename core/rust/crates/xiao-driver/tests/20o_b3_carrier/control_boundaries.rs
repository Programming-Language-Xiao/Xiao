//! 对照驱动控制、归档执行事件和受控 Runtime 提交。

use super::{
    ENV_KEY, INITIAL_FILES, Sample, assert_files, files, options, reset_files, write_json,
};
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::fs;
use std::io::{self, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};
use xiao_driver::{
    CORE_VERSION, CancellationToken, DriverRequest, FrontendCompiler, FrontendVmDriver,
    PROTOCOL_VERSION, ProtocolRequest, read_frame, serve, write_frame,
};
use xiao_runtime::environment::{self, EnvironmentSnapshot};
use xiao_runtime::filesystem::{self, Operation::WriteText};
use xiao_runtime::log::{self, LogOutput, LogState};
use xiao_runtime::time::TimeContext;
use xiao_runtime::{DiagnosticParam, RuntimeValue};
use xiao_runtime_abi::native_control::Interruption;
use xiao_vm::{ArgumentsSnapshot, CancellationSource, RunResult, VmEvent, VmOptions};
use xiao_xar::XarRunOptions;

/// 控制样本需要文件、时钟、参数和 stdout。
const CONTROL_MASK: u64 = 0x27;
/// 成功路径和中断路径共享同一个持有清理值的函数。
const CONTROL_SOURCE: &str = r#"from std.time import sleep
from std.fs import write_text
from std.args import argv

def work(int ms) -> none
    payload = ["held", "value"]
    try
        write_text("demo/control.txt", "started", false)
        sleep(ms, "ms")
        print("after sleep")
    finally
        print("finally-once")
        print(payload[0])

values = argv()
if values[0] == "wait"
    work(60000)
else
    work(1)
"#;

/// 让提交的文件充当屏障。禁用指令检查点后，提交之后的首个宿主检查来自 sleep。
fn after_commit<T>(action: impl FnOnce(CancellationToken) -> T) -> T {
    thread::scope(|scope| {
        let token = CancellationToken::new();
        let notifier = token.clone();
        let worker = scope.spawn(move || {
            let published = wait_for_commit();
            notifier.cancel();
            published
        });
        let result = action(token);
        assert!(worker.join().unwrap(), "运行应先提交控制探针文件");
        result
    })
}

/// 等待真实宿主文件替代固定延时，失败时在五秒内结束屏障。
fn wait_for_commit() -> bool {
    let marker = Path::new("demo/control.txt");
    let until = Instant::now() + Duration::from_secs(5);
    while !marker.exists() && Instant::now() < until {
        thread::sleep(Duration::from_millis(1));
    }
    marker.exists()
}

/// 保留归档服务的取消确认和终局响应，同时核对先前提交的文件。
fn check_archive_protocol_cancel(sample: &Sample) {
    reset_files();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (input, _) = listener.accept().unwrap();
    let evidence = sample.directory.join("archive-protocol-cancel.frames");
    let output = fs::File::create(&evidence).unwrap();
    let mut run_options = options(CONTROL_MASK);
    run_options.arguments.as_mut().unwrap().argv = vec!["wait".into()];
    run_options.checkpoints_enabled = false;
    run_options.timeout_ms = Some(10_000);
    let run = sample.request("xar", run_options);
    let hello = ProtocolRequest::Hello {
        request_id: "hello-d".into(),
        protocol_version: PROTOCOL_VERSION,
        core_version: CORE_VERSION,
    };
    let cancel = ProtocolRequest::Cancel {
        request_id: "cancel-d".into(),
        protocol_version: PROTOCOL_VERSION,
        core_version: CORE_VERSION,
        target_request_id: sample.case.name.clone(),
    };
    thread::scope(|scope| {
        let service = scope.spawn(|| serve(input, output).unwrap());
        write_frame(&mut client, &hello).unwrap();
        write_frame(&mut client, &run).unwrap();
        let entered = wait_for_commit();
        write_frame(&mut client, &cancel).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        service.join().unwrap();
        assert!(entered, "取消请求应发生在用户代码提交文件以后");
    });
    let mut responses = Vec::<serde_json::Value>::new();
    let mut frames = fs::File::open(evidence).unwrap();
    while let Some(frame) = read_frame(&mut frames).unwrap() {
        responses.push(serde_json::from_slice(&frame).unwrap());
    }
    write_json(
        &sample.directory.join("archive-protocol-cancel.json"),
        &json!({"requests": [hello, run, cancel], "responses": responses, "files": files()}),
    );
    assert_eq!(responses.len(), 3, "{responses:?}");
    let accepted = responses
        .iter()
        .find(|r| r["request_id"] == "cancel-d")
        .unwrap();
    assert_eq!(accepted["accepted"], true, "{responses:?}");
    let terminal = responses
        .iter()
        .find(|r| r["request_id"] == sample.case.name)
        .unwrap();
    super::assert_rejected(terminal, "X11-PROTOCOL-005");
    assert_commit(true);
}

/// 检查启动前拒绝和执行中取消、截止、清理。
fn check_control(root: &Path) {
    let sample = Sample::new(root, "run-control", CONTROL_SOURCE.into(), CONTROL_MASK);
    let frontend = super::Case::frontend_request(&sample.source);
    let artifact = FrontendCompiler::new().compile(&frontend).unwrap();
    let vm_options = VmOptions {
        checkpoints_enabled: false,
        ..VmOptions::default()
    };
    let driver = DriverRequest::new(frontend)
        .with_options(vm_options)
        .with_capabilities(CONTROL_MASK)
        .unwrap();
    let args = |arg: &str| ArgumentsSnapshot::new("carrier-d".into(), vec![arg.into()]).unwrap();
    let waiting = driver.clone().with_arguments_snapshot(args("wait"));
    let deadline = Duration::from_secs(10);
    let run = |request: &DriverRequest| FrontendVmDriver::new().run_artifact(&artifact, request);
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    for (name, reason, request) in [
        (
            "pre-deadline",
            Interruption::Deadline,
            waiting.clone().with_timeout(Duration::ZERO),
        ),
        (
            "pre-cancel-first",
            Interruption::Cancelled,
            waiting
                .clone()
                .with_timeout(Duration::ZERO)
                .with_cancellation(cancelled),
        ),
        (
            "running-deadline",
            Interruption::Deadline,
            waiting.clone().with_timeout(deadline),
        ),
    ] {
        reset_files();
        let result = run(&request);
        write_json(
            &sample.directory.join(format!("driver-{name}.json")),
            &json!({
                "result": format!("{result:?}"), "code": result.code(),
                "exit": result.exit_code().as_process_code(), "files": files()
            }),
        );
        assert_eq!(result.code(), Some(reason.code()), "{result:?}");
        assert_eq!(result.exit_code().as_process_code(), 2);
        assert_commit(name == "running-deadline");
    }
    reset_files();
    let result = after_commit(|token| run(&waiting.with_cancellation(token)));
    write_json(
        &sample.directory.join("driver-running-cancel.json"),
        &json!({
            "result": format!("{result:?}"), "code": result.code(),
            "exit": result.exit_code().as_process_code(), "files": files()
        }),
    );
    assert_eq!(result.exit_code().as_process_code(), 2);
    assert_eq!(result.code(), Some("X09-DRIVER-001"));
    assert_commit(true);

    let archive = fs::read(&sample.archive).unwrap();
    let run_archive = |arg, control| {
        xiao_driver::run_archive_with_control(
            &archive,
            XarRunOptions {
                vm_options,
                event_capacity: super::super::EVENT_CAPACITY,
                capabilities: CONTROL_MASK,
                arguments: Some(args(arg)),
                ..XarRunOptions::default()
            },
            control,
        )
        .unwrap()
    };
    reset_files();
    let normal = run_archive("go", None);
    assert!(normal.result.is_success(), "{normal:?}");
    assert_eq!(
        event_stdout(&normal.events),
        "after sleep\nfinally-once\nheld\n"
    );
    assert_commit(true);

    reset_files();
    let cancel = after_commit(|token| {
        run_archive("wait", Some(CancellationSource::new().with_token(token)))
    });
    assert_commit(true);
    reset_files();
    let timeout = run_archive(
        "wait",
        Some(CancellationSource::new().with_deadline(Instant::now() + deadline)),
    );
    assert_commit(true);
    for (phase, outcome) in [
        ("completed", &normal),
        ("cancelled", &cancel),
        ("deadline", &timeout),
    ] {
        write_json(
            &sample.directory.join(format!("archive-vm-{phase}.json")),
            &json!({
                "result": format!("{:?}", outcome.result), "report": format!("{:?}", outcome.report),
                "stdout": event_stdout(&outcome.events), "files": files(),
                "events": outcome.events.iter().map(|event| format!("{event:?}")).collect::<Vec<_>>(),
            }),
        );
    }
    for outcome in [&cancel, &timeout] {
        assert!(
            matches!(outcome.result, RunResult::Cancelled),
            "{outcome:?}"
        );
        assert!(outcome.report.is_none(), "{outcome:?}");
        assert_eq!(outcome.dropped_events, 0);
        assert_eq!(event_stdout(&outcome.events), "finally-once\nheld\n");
    }
    let trace = release_events(&cancel.events);
    assert!(!trace.is_empty());
    assert_eq!(trace, release_events(&timeout.events));
    assert!(
        trace
            .iter()
            .any(|event| matches!(event, VmEvent::ValueReleased {
        exit, kind, .. } if exit == "unmatched_error" && kind == "strong")),
        "{trace:?}"
    );
    check_archive_protocol_cancel(&sample);
    println!("B3-6D 运行取消优先、到期与归档 VM 的 finally/释放已对账");
}

/// 验证控制发生前的文件提交是否对宿主可见。
fn assert_commit(committed: bool) {
    assert_files(if committed {
        &[("control.txt", "started"), ("seed.txt", "before")]
    } else {
        INITIAL_FILES
    });
}

/// 按事件顺序重建归档 VM 的输出。
fn event_stdout(events: &[VmEvent]) -> String {
    events
        .iter()
        .filter_map(|event| match event {
            VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// 保留释放的顺序、退出边、作用域和值身份。
fn release_events(events: &[VmEvent]) -> Vec<&VmEvent> {
    events
        .iter()
        .filter(|event| matches!(event, VmEvent::ValueReleased { .. }))
        .collect()
}

/// 排队取消采用任务句柄自己的诊断通道，工作函数若真运行会留下文件。
fn check_child(root: &Path) {
    let source = r#"from std.concurrent import current_runtime, pool_create, submit, cancel, wait
from std.fs import write_text
from std.time import sleep

def block() -> int
    sleep(60000, "ms")
    return 1

def pending() -> int
    write_text("demo/unexpected.txt", "ran", false)
    return 2

rt = current_runtime()
pool = pool_create(rt, 1)
first = submit(pool, block)
second = submit(pool, pending)
cancel(second)
cancel(first)
wait(second)
"#;
    let sample = Sample::new(root, "child-cancel", source.into(), 0x03);
    for entry in ["source", "xiaoc", "xar"] {
        reset_files();
        let output = sample.run_with_clock(entry, "027", options(0x03), TimeContext::host());
        super::assert_runtime(&output, "X06-RUNTIME-027");
        super::assert_call_span(&output, source, "wait(second)");
        assert_files(INITIAL_FILES);
    }
    println!("B3-6D 独立任务取消 027，三载体退出 3，排队任务副作用为零");
}

/// 构造 Runtime 借读用的字符串值。
fn text(value: &str) -> RuntimeValue {
    RuntimeValue::new_string(value).unwrap()
}

/// 按暂存文件的实际进度触发取消/到期，观察目标和暂存的共同状态。
fn check_filesystem(root: &Path) {
    let path = text("demo/seed.txt");
    let payload = "data".repeat(64 * 1024);
    let data = text(&payload);
    for mode in ["cancel", "operation-deadline", "cleanup-fails", "commit"] {
        reset_files();
        let mut partial_bytes = None;
        let mut complete_checks = 0;
        let mut residue = None;
        let started = Instant::now();
        let result = filesystem::execute(
            WriteText,
            &[&path, &data, &RuntimeValue::Bool(true)],
            1,
            || {
                let staged = fs::read_dir("demo")
                    .unwrap()
                    .map(|entry| entry.unwrap())
                    .find(|entry| entry.file_name() != "seed.txt");
                let Some(staged) = staged else { return Ok(()) };
                let staged_path = staged.path();
                let bytes = fs::File::open(&staged_path)
                    .unwrap()
                    .metadata()
                    .unwrap()
                    .len();
                if mode == "cleanup-fails" && bytes == payload.len() as u64 {
                    complete_checks += 1;
                    if complete_checks == 2 {
                        // 第二次看见完整暂存时，Runtime 已关闭写句柄，尚未提交。
                        fs::remove_file(&staged_path).unwrap();
                        fs::create_dir(&staged_path).unwrap();
                        residue = Some(staged_path);
                        return Err(Interruption::Cancelled.code());
                    }
                }
                if partial_bytes.is_none()
                    && (0..payload.len() as u64).contains(&bytes)
                    && bytes > 0
                {
                    assert_eq!(fs::read("demo/seed.txt").unwrap(), b"before");
                    partial_bytes = Some(bytes);
                    if mode == "cancel" {
                        return Err(Interruption::Cancelled.code());
                    }
                    if mode == "operation-deadline" {
                        thread::sleep(Duration::from_secs(10));
                    }
                }
                Ok(())
            },
        );
        write_json(
            &root.join(format!("fs-{mode}.json")),
            &json!({
                "runtime": format!("{result:?}"), "staged_bytes": partial_bytes,
                "elapsed_ms": started.elapsed().as_millis(),
                "target_bytes": fs::metadata("demo/seed.txt").unwrap().len(),
                "entries": fs::read_dir("demo").unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect::<Vec<_>>(),
            }),
        );
        assert!(partial_bytes.is_some());
        match mode {
            "cancel" => assert!(
                matches!(
                    result,
                    Err(filesystem::Failure::Interrupted {
                        control: "X09-DRIVER-001",
                        cleanup: None,
                    })
                ),
                "{result:?}"
            ),
            "operation-deadline" => assert!(
                matches!(result, Err(filesystem::Failure::Runtime(ref error)) if error.code() == "FS_TIMEOUT"),
                "{result:?}"
            ),
            "cleanup-fails" => {
                let Err(filesystem::Failure::Interrupted {
                    control: "X09-DRIVER-001",
                    cleanup: Some(cleanup),
                }) = result
                else {
                    panic!("{result:?}")
                };
                assert_eq!(cleanup.code(), "FS_IO_FAILED");
                assert!(cleanup.params().contains_key("os_error"));
                fs::remove_dir(residue.unwrap()).unwrap();
            }
            "commit" => assert!(matches!(result, Ok(RuntimeValue::None)), "{result:?}"),
            _ => unreachable!(),
        }
        assert_files(&[(
            "seed.txt",
            if mode == "commit" { &payload } else { "before" },
        )]);
    }
    reset_files();
    let failed = filesystem::execute(
        WriteText,
        &[&path, &data, &RuntimeValue::Bool(false)],
        1,
        || Ok::<_, ()>(()),
    );
    assert!(
        matches!(failed, Err(filesystem::Failure::Runtime(ref error)) if error.code() == "FS_EXISTS"),
        "{failed:?}"
    );
    assert_files(INITIAL_FILES);
    write_json(
        &root.join("fs-exists.json"),
        &json!({"result": format!("{failed:?}"), "files": files()}),
    );
}

/// 第一次提交可见，第二次 set 或 unset 在线性化前被中断。
fn check_environment(root: &Path) {
    use environment::Operation::{Get, Set, Unset};
    let external = std::env::var_os(ENV_KEY);
    let key = text(ENV_KEY);
    for reason in [Interruption::Cancelled, Interruption::Deadline] {
        let view = EnvironmentSnapshot::from_pairs(&[(ENV_KEY.into(), "seed".into())]).unwrap();
        view.execute(Set, &[&key, &text("committed")], 0x80, || Ok::<_, ()>(()))
            .unwrap();
        let interrupted_set = view.execute(Set, &[&key, &text("uncommitted")], 0x80, || {
            Err(reason.code())
        });
        let interrupted_unset = view.execute(Unset, &[&key], 0x80, || Err(reason.code()));
        for result in [&interrupted_set, &interrupted_unset] {
            assert!(
                matches!(result, Err(environment::Failure::Interrupted(code)) if *code == reason.code()),
                "{result:?}"
            );
        }
        let RuntimeValue::Array(values) = view
            .execute(Get, &[&key], 0x80, || Ok::<_, ()>(()))
            .unwrap()
        else {
            panic!("env.get 应返回拥有数组");
        };
        let values = values
            .with_elements(|values| {
                values
                    .iter()
                    .map(|value| value.display_text().unwrap())
                    .collect::<Vec<_>>()
            })
            .unwrap();
        assert_eq!(values, ["committed"]);
        assert_eq!(std::env::var_os(ENV_KEY), external);
        write_json(
            &root.join(format!("env-{}.json", reason.code())),
            &json!({
                "set": format!("{interrupted_set:?}"), "unset": format!("{interrupted_unset:?}"),
                "snapshot": values, "host_env_unchanged": true,
            }),
        );
    }
}

/// 提供只接受七字节分块的受控日志输出。
struct ShortOutput {
    bytes: Rc<RefCell<Vec<u8>>>,
    fail: bool,
}

impl Write for ShortOutput {
    /// 写入下一段前缀或返回一次断管错误。
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut received = self.bytes.borrow_mut();
        if self.fail && !received.is_empty() {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let count = bytes.len().min(7);
        received.extend_from_slice(&bytes[..count]);
        Ok(count)
    }

    /// 正常完成内存流的刷新请求。
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl LogOutput for ShortOutput {
    /// 接纳记录，保持捕获字节为空。
    fn admit(&mut self, _: usize) -> io::Result<()> {
        Ok(())
    }
}

/// 用短写记录实际已交付字节，逐级证明校验和控制先于宿主写入。
fn check_log(root: &Path) {
    let clock = TimeContext::fixed(0, 0);
    let bytes = Rc::new(RefCell::new(vec![]));
    let output = |fail| {
        LogState::new(ShortOutput {
            bytes: bytes.clone(),
            fail,
        })
    };
    let level = text("info");
    let message = text("承载");
    let target = text("stdout");
    let record = super::LOG_BYTES.as_bytes();
    let log = output(false);
    let checkpoints = Cell::new(0);
    for (message, mask, code) in [
        (RuntimeValue::Int(0), 0, "X06-RUNTIME-002"),
        (text("bad\nline"), 0, "X06-RUNTIME-026"),
        (text("bad\nline"), 0x22, "X06-RUNTIME-012"),
        (text(&"z".repeat(4097)), 0x22, "LOG_LIMIT_EXCEEDED"),
    ] {
        let result = log.write([&level, &message, &target], mask, &clock, None, || {
            checkpoints.set(checkpoints.get() + 1);
            Err::<(), _>("unexpected")
        });
        assert!(
            matches!(&result, Err(log::Failure::Runtime(error)) if error.code() == code),
            "{result:?}"
        );
        assert_eq!(checkpoints.get(), 0);
        assert!(bytes.borrow().is_empty());
        write_json(
            &root.join(format!("log-{code}.json")),
            &json!({"result": format!("{result:?}"), "checkpoints": checkpoints.get(), "bytes": &*bytes.borrow()}),
        );
    }
    let preempted = log.write([&level, &message, &target], 0x22, &clock, None, || {
        Err("X09-DRIVER-001")
    });
    assert!(matches!(
        preempted,
        Err(log::Failure::Interrupted("X09-DRIVER-001"))
    ));
    assert!(bytes.borrow().is_empty());
    let partial = log.write([&level, &message, &target], 0x22, &clock, None, || {
        if bytes.borrow().is_empty() {
            Ok(())
        } else {
            Err("X09-DRIVER-002")
        }
    });
    assert!(matches!(
        partial,
        Err(log::Failure::Interrupted("X09-DRIVER-002"))
    ));
    assert_eq!(&*bytes.borrow(), &record[..7]);
    write_json(
        &root.join("log-partial-deadline.json"),
        &json!({
            "before_write": format!("{preempted:?}"), "after_short_write": format!("{partial:?}"), "bytes": &*bytes.borrow(),
        }),
    );

    bytes.borrow_mut().clear();
    let result = output(true).write([&level, &message, &target], 0x22, &clock, None, || {
        Ok::<_, ()>(())
    });
    let Err(log::Failure::Runtime(error)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(error.code(), "LOG_OUTPUT_FAILED");
    assert!(
        error
            .params()
            .values()
            .any(|param| param == &DiagnosticParam::Text("写入".into()))
    );
    assert_eq!(&*bytes.borrow(), &record[..7]);
    write_json(
        &root.join("log-short-write.json"),
        &json!({
            "error": format!("{error:?}"), "bytes": &*bytes.borrow(),
        }),
    );
    bytes.borrow_mut().clear();
    log.write([&level, &message, &target], 0x22, &clock, None, || {
        Ok::<_, ()>(())
    })
    .unwrap();
    assert_eq!(&*bytes.borrow(), record);
    write_json(
        &root.join("log-complete.json"),
        &json!({"bytes": &*bytes.borrow()}),
    );
}

/// 依次核对入口控制和 Runtime 已提交内容。
pub(super) fn check(root: &Path) {
    check_control(root);
    check_child(root);
    check_environment(root);
    check_log(root);
    check_filesystem(root);
    println!("B3-6D 已核对原子写入、环境快照、日志短写及十秒文件操作期限");
}
