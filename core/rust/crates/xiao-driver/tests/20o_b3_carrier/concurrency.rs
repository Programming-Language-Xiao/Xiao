//! B3-6E 验证六模块结果在生产 VM 中跨越既有并发边界。

use super::{EVENT_CAPACITY, PREFIXES, replays::write_json};
use serde_json::json;
use std::{fs, path::Path, time::Duration};
use xiao_bytecode::{lower_program, verify_production};
use xiao_driver::{
    DriverOutcome, DriverRequest, FrontendCompiler, FrontendRequest, FrontendVmDriver,
};
use xiao_runtime::{
    arguments::ArgumentsSnapshot, environment::EnvironmentSnapshot, time::TimeContext,
};
use xiao_vm::VmEvent;

/// 受控输入仅使用六模块已冻结的五种能力。
const MASK: u64 = 0xA7;
/// 父任务填充配额，两个子任务各写一条，独立运行从新配额开始。
const JOBS: &str = r#"from stdlib.time import utc_now, monotonic, format_utc, sleep
from stdlib.args import program_name, argv
from stdlib.cli import split_terminator
from stdlib.fs import metadata
from stdlib.env import get as get_env, set as set_env, unset as unset_env
from stdlib.log import write as write_log
from std.concurrent import current_runtime, spawn, join, pool_create, submit, wait, shutdown

def fill() -> none
    int i = 0
    while i < 1022
        write_log("info", "root", "stdout")
        i = i + 1

def worker(str label, str path, int wall, str program, carried)
    before = monotonic("ns")
    print(utc_now("ms") == wall and carried[0] == wall)
    print(program_name() == program and carried[1][0] == program and carried[1][1] == format_utc(wall, "ms"))
    groups = split_terminator(argv())
    print(groups[1][0])
    print(get_env("XIAO_B3_6E")[0])
    sleep(7, "ns")
    logged = write_log("info", label, "stdout")
    return (wall, (format_utc(wall, "ms"), program), groups[0][0], metadata(path)["size"], unset_env("XIAO_B3_6E"), logged, before)

def report(result) -> none
    print(result[0])
    print(result[1][0])
    print(result[1][1])
    print(result[2])
    print(result[3])
    print(result[4])
    print(result[5] == none)
    print(result[6])

fill()
rt = current_runtime()
wall = utc_now("ms")
program = program_name()
path = argv()[1]
thread_values = (wall, (program, format_utc(wall, "ms")))
thread = spawn(rt, worker, "thread", path, wall, program, thread_values)
thread_result = join(thread)
report(thread_result)
for remainder in get_env("XIAO_B3_6E")
    print("remaining=" + remainder)
print(monotonic("ns"))

set_env("XIAO_B3_6E", "set-by-parent")
pool = pool_create(rt, 1)
task_values = (utc_now("ms"), (program_name(), format_utc(utc_now("ms"), "ms")))
task = submit(pool, worker, "task", argv()[1], utc_now("ms"), program_name(), task_values)
task_result = wait(task)
report(task_result)
for remainder in get_env("XIAO_B3_6E")
    print("remaining=" + remainder)
print(monotonic("ns"))
shutdown(pool)
try
    write_log("info", "over quota", "stdout")
catch err as Error
    print(error_code(err))
"#;
/// 一槽 worker 保持占用，在 wait 的 finally 中解除阻塞。
const QUEUE: &str = r#"from stdlib.time import utc_now, format_utc
from stdlib.args import program_name
from stdlib.fs import metadata
from std.concurrent import current_runtime, shared_mut, pool_create, submit, wait, cancel, lock, lock_read, lock_write
def read_flag(shared_mut<int> flag) -> int
    guard = lock(flag)
    return lock_read(guard)
def release(shared_mut<int> flag) -> none
    guard = lock(flag)
    lock_write(guard, 1)
def blocker(shared_mut<int> gate) -> int
    while read_flag(gate) == 0
        value = 1
    return 0
def queued(str program, str stamp, int size) -> int
    print("must-not-run")
    return size
rt = current_runtime()
gate = shared_mut(0)
pool = pool_create(rt, 1)
first = submit(pool, blocker, gate)
program = program_name()
stamp = format_utc(utc_now("ms"), "ms")
size = metadata("demo/first")["size"]
second = submit(pool, queued, program, stamp, size)
cancel(second)
try
    wait(second)
finally
    release(gate)
wait(first)
"#;
/// 源码中实际生成容器的公开入口，以及对应的返回类型。
const CONTAINERS: &[(&str, &str, &str, &str)] = &[
    ("argv", "args import argv", "[str]", "argv()"),
    (
        "cli",
        "cli import split_terminator",
        "[[str]]",
        "split_terminator([\"head\", \"--\", \"tail\"])",
    ),
    (
        "list_dir",
        "fs import list_dir",
        "[str]",
        "list_dir(\"demo\")",
    ),
    (
        "metadata",
        "fs import metadata",
        "dict<str, int>",
        "metadata(\"demo/first\")",
    ),
    ("env_some", "env import get", "[str]", "get(\"XIAO_B3_6E\")"),
    (
        "env_empty",
        "env import get",
        "[str]",
        "get(\"B3_6E_ABSENT\")",
    ),
];

/// 两路导入各用真实的公开函数，并复用同一驱动测试独立运行。
pub(super) fn check(root: &Path) {
    fs::write(root.join("demo/first"), "four").unwrap();
    fs::write(root.join("demo/second"), "three").unwrap();
    let mut driver = FrontendVmDriver::new();
    for prefix in PREFIXES {
        check_jobs(root, prefix, &mut driver);
        check_containers(root, prefix, &mut driver);
        check_queue(root, prefix, &mut driver);
    }
    check_handles(root, &mut driver);
}

/// 给每次运行显式接纳合成 argv、env 和时钟。
fn request(source: impl Into<String>, name: &str) -> DriverRequest {
    DriverRequest::new(FrontendRequest::from_text(source))
        .with_arguments_snapshot(
            ArgumentsSnapshot::new(
                format!("{name}.xiao"),
                vec![
                    format!("头-{name}"),
                    format!("demo/{name}"),
                    "--".into(),
                    format!("尾-{name}"),
                ],
            )
            .unwrap(),
        )
        .with_capabilities(MASK)
        .unwrap()
        .with_event_capacity(EVENT_CAPACITY)
        .with_timeout(Duration::from_secs(10))
}

/// 从实际 VM 事件获取用户输出。
fn stdout(outcome: &DriverOutcome) -> String {
    outcome
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|event| match event {
            VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// 检查共享运行状态和携带六模块安全值的递归 tuple。
fn check_jobs(root: &Path, prefix: &str, driver: &mut FrontendVmDriver) {
    let source = JOBS.replace("from stdlib.", &format!("from {prefix}."));
    for (name, wall, stamp, tick, size) in [
        ("first", 0, "1970-01-01T00:00:00.000Z", 13, 4),
        ("second", 1000, "1970-01-01T00:00:01.000Z", 31, 5),
    ] {
        let environment =
            EnvironmentSnapshot::from_pairs(&[("XIAO_B3_6E".into(), format!("env-{name}"))])
                .unwrap();
        let request = request(source.clone(), name);
        let outcome = TimeContext::fixed(wall, tick)
            .with_vm_clock(|| driver.run_with_environment(&request, environment));
        assert!(outcome.is_success(), "{prefix}/{name}: {outcome:?}");
        let output = stdout(&outcome);
        // 日志直接写运行流，子 VM 的 print 事件在 join/wait 刷新，两个流允许交错。
        let (logs, values): (Vec<_>, Vec<_>) = output
            .lines()
            .partition(|line| line.starts_with(stamp) && line.contains(" INFO "));
        let root_log = format!("{stamp} INFO root");
        let thread_log = format!("{stamp} INFO thread");
        let task_log = format!("{stamp} INFO task");
        assert_eq!(logs.len(), 1024, "{prefix}/{name}");
        assert!(logs[..1022].iter().all(|line| *line == root_log));
        assert_eq!(logs[1022..], [thread_log, task_log]);
        let mut expected = String::new();
        for (env, before) in [
            (format!("env-{name}"), tick),
            ("set-by-parent".into(), tick + 7),
        ] {
            expected.push_str(&format!(
                "true\ntrue\n尾-{name}\n{env}\n{wall}\n{stamp}\n{name}.xiao\n头-{name}\n{size}\ntrue\ntrue\n{before}\n{}\n",
                before + 7
            ));
        }
        expected.push_str("LOG_LIMIT_EXCEEDED\n");
        assert_eq!(
            values,
            expected.lines().collect::<Vec<_>>(),
            "{prefix}/{name}"
        );
        write_json(
            &root.join(format!("{prefix}-{name}.json")),
            &json!({"output": output, "clock": {"wall_ms": wall, "monotonic_ns": tick}, "log_deliveries": 1024}),
        );
        println!(
            "B3-6E {prefix}/{name}: spawn/join submit/wait shared_clock=true isolated_inputs=true log_deliveries=1024 quota=LOG_LIMIT_EXCEEDED"
        );
    }
}

/// 核对编译期拒绝及精确诊断码。
fn rejected_at_compile(source: String, expected: &str) -> Vec<String> {
    let error = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source.clone()))
        .unwrap_err();
    let codes: Vec<_> = error
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code().to_owned())
        .collect();
    assert!(
        codes.iter().any(|code| code == expected),
        "{source}\n{error:?}"
    );
    codes
}

/// 对同一入口构建 spawn/join 与 submit/wait 两条路径。
fn transfer(source: &str, pool: bool, arguments: &str) -> String {
    let boundary = if pool {
        format!("p = pool_create(rt, 1)\njob = submit(p, worker{arguments})\nwait(job)\n")
    } else {
        format!("job = spawn(rt, worker{arguments})\njoin(job)\n")
    };
    format!(
        "from std.concurrent import current_runtime, runtime_create, spawn, join, pool_create, submit, wait, shared_mut\n{source}\nrt = runtime_create()\n{boundary}print(\"parent-after\")\n"
    )
}

/// 可变容器实参由前端拒绝，子任务实际产生的容器结果由编码层拒绝。
fn check_containers(root: &Path, prefix: &str, driver: &mut FrontendVmDriver) {
    let mut evidence = Vec::new();
    for (label, import, ty, expression) in CONTAINERS {
        let imports = format!("from {prefix}.{import}\n");
        // 嵌套数组由公开调用推断，当前源码语法不能写成显式嵌套数组注解。
        let argument = format!("{imports}def worker(value) -> none\n    print(\"worker\")\n");
        let result = format!(
            "{imports}def worker()\n    value = {expression}\n    print(\"produced\")\n    return value\n"
        );
        let shared = rejected_at_compile(
            format!(
                "{imports}from std.concurrent import shared_mut\nvalue = {expression}\nshared_mut(value)\n"
            ),
            "X03-TYPE-030",
        );
        for (path, pool) in [("spawn/join", false), ("submit/wait", true)] {
            let codes = rejected_at_compile(
                transfer(&argument, pool, &format!(", {expression}")),
                "X03-TYPE-030",
            );
            let request = request(transfer(&result, pool, ""), "first");
            let environment =
                EnvironmentSnapshot::from_pairs(&[("XIAO_B3_6E".into(), "provided".into())])
                    .unwrap();
            let outcome = driver.run_with_environment(&request, environment);
            assert_eq!(
                outcome.code(),
                Some("X06-RUNTIME-029"),
                "{prefix}/{label}/{path}: {outcome:?}"
            );
            assert_eq!(stdout(&outcome), "produced\n");
            evidence.push(json!({
                "module_result": label, "type": ty, "path": path, "argument_codes": codes,
                "shared_mut_codes": shared, "result_code": outcome.code(), "output": stdout(&outcome),
            }));
        }
    }
    write_json(
        &root.join(format!("{prefix}-containers.json")),
        &json!(evidence),
    );
    println!(
        "B3-6E {prefix}: container_arguments=12 code=X03-TYPE-030 container_results=12 code=X06-RUNTIME-029 shared_mut_payloads=6"
    );
}

/// 普通并发句柄 031 和跨 Runtime 的 shared_mut 拒绝沿用 22 系列诊断。
fn check_handles(root: &Path, driver: &mut FrontendVmDriver) {
    let mut evidence = Vec::new();
    for (path, pool) in [("spawn/join", false), ("submit/wait", true)] {
        let ordinary = rejected_at_compile(
            transfer(
                "def worker(thread<int> value) -> int\n    return 1\ndef first() -> int\n    return 1\nhandle = spawn(current_runtime(), first)",
                pool,
                ", handle",
            ),
            "X03-TYPE-031",
        );
        let cross = rejected_at_compile(
            transfer(
                "def worker(shared_mut<int> value) -> int\n    return 1\nvalue = shared_mut(1)",
                pool,
                ", value",
            ),
            "X06-LIFETIME-008",
        );
        let request = request(
            transfer(
                "def worker() -> shared_mut<int>\n    return shared_mut(1)",
                pool,
                "",
            ),
            "first",
        );
        let outcome = driver.run(&request);
        assert_eq!(
            outcome.code(),
            Some("X06-RUNTIME-031"),
            "{path}: {outcome:?}"
        );
        assert_eq!(stdout(&outcome), "");
        evidence.push(json!({
            "path": path, "ordinary_codes": ordinary, "shared_mut_argument_codes": cross,
            "shared_mut_result_code": outcome.code(), "output": stdout(&outcome),
        }));
    }
    write_json(&root.join("handles.json"), &json!(evidence));
    println!(
        "B3-6E handles: ordinary=X03-TYPE-031 shared_mut_argument=X06-LIFETIME-008 shared_mut_result=X06-RUNTIME-031"
    );
}

/// 按同份 TAC 的 transfer 比较排队取消后的边界副本和全序事件。
fn check_queue(root: &Path, prefix: &str, driver: &mut FrontendVmDriver) {
    let request = request(
        QUEUE.replace("from stdlib.", &format!("from {prefix}.")),
        "first",
    );
    let artifact = FrontendCompiler::new().compile(&request.frontend).unwrap();
    let program = lower_program(&artifact.ir);
    verify_production(&artifact.ir, &program).unwrap();
    let plan = program
        .concurrency_plans
        .iter()
        .find(|plan| {
            plan.operation == "submit"
                && plan
                    .transfer
                    .as_ref()
                    .is_some_and(|item| item.parameters.len() == 3)
        })
        .unwrap();
    let transfer = plan.transfer.as_ref().unwrap();
    let reversed: Vec<_> = transfer.parameters.iter().rev().copied().collect();
    assert_eq!(transfer.cleanup_order, reversed);
    let outcome =
        TimeContext::fixed(0, 13).with_vm_clock(|| driver.run_artifact(&artifact, &request));
    let events = outcome.as_executed().unwrap().events();
    let releases: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            VmEvent::BoundaryCopyReleased { value } => Some(*value),
            _ => None,
        })
        .collect();
    write_json(
        &root.join(format!("{prefix}-queue.json")),
        &json!({
            "expected_releases": reversed, "actual_releases": releases, "plan": format!("{plan:#?}"),
            "code": outcome.code(), "output": stdout(&outcome), "events": format!("{events:#?}"),
        }),
    );
    assert_eq!(outcome.code(), Some("X06-RUNTIME-027"), "{outcome:?}");
    assert_eq!(stdout(&outcome), "");
    assert_eq!(
        releases, reversed,
        "{prefix}: transfer={transfer:?}, events={events:?}"
    );
    println!(
        "B3-6E {prefix}: queued_body_runs=0 cancel=X06-RUNTIME-027 copies_released_in_order={releases:?}"
    );
}
