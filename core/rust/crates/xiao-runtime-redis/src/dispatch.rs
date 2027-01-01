//! Shared dispatch for the VM, native slots and Rust host leases.

use std::rc::Rc;
use std::time::Instant;

use xiao_intrinsics::{KNOWN_CAPABILITY_MASK, RedisOperation, ValueType};
use xiao_runtime::component_support::ComponentHandle;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime::containers::ArrayHandle;
use xiao_runtime::data_intrinsics::Failure as ExecutionFailure;
use xiao_runtime::{
    RuntimeCancellation, RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue, StringHandle,
};
use xiao_runtime_abi::native_control::Interruption;
use xiao_runtime_db::{
    Budget, CHECK_ITEMS, ConnectionPhase, DbHost, DbRequest, Driver, Error, Resource, Timeout,
};

use crate::connection::Connection;
use crate::profile::{self, Destination};
use crate::request::{Direct, Request, Session, legacy_limit, verify_slot, with_slot};
use crate::resp::{self, Command, Item, Response};

/// The enclosing host deadline and a token that wakes synchronous waits on cancellation.
#[derive(Clone, Copy, Default)]
pub struct RedisControl<'a> {
    /// A root execution deadline in the host's monotonic clock.
    pub deadline: Option<Instant>,
    /// The current runtime task or root wakeup token.
    pub wake: Option<&'a RuntimeCancellation>,
}

impl RedisControl<'_> {
    /// Supply the host error for callers without a VM or C interruption channel.
    pub(crate) fn check(self) -> RuntimeResult<()> {
        if self.deadline.is_some_and(|end| Instant::now() >= end) {
            let reason = Interruption::Deadline;
            return Err(RuntimeError::new(
                RuntimeErrorKind::Resource,
                reason.code(),
                "x11.driver.rejected",
                reason.message(),
            ));
        }
        if self.wake.is_some_and(RuntimeCancellation::is_cancelled) {
            return Err(Error::Cancelled.into());
        }
        Ok(())
    }

    /// Inherit the absolute root deadline while applying the current call's public timeout.
    pub(crate) fn start<C>(
        self,
        budget: &mut Budget<'_, Failure<C>>,
        start: Instant,
        kind: Timeout,
        ms: Option<i64>,
    ) -> Result<(), C> {
        budget
            .start_at(start, kind, ms, None)
            .map_err(|_| Error::Config)?;
        if let Some(deadline) = self.deadline {
            budget.shorten(deadline);
        }
        Ok(())
    }
}

/// Redis handles on the current thread. The DB request provides immutable grants and shared admission.
#[derive(Clone)]
pub struct RedisContext(pub(crate) Rc<Request>);

impl Default for RedisContext {
    /// Preserve the standalone Rust entry point, where each execution supplies its own call mask.
    fn default() -> Self {
        Self::for_request(
            DbHost::global()
                .request(KNOWN_CAPABILITY_MASK)
                .expect("standalone DB request identity"),
        )
    }
}

impl RedisContext {
    /// Use the same admission identity as other drivers and attachments of this host request.
    pub fn for_request(request: DbRequest) -> Self {
        Self(Request::local(request))
    }

    /// Execute an existing Redis intrinsic with the original host interruption type.
    pub fn execute<C>(
        &self,
        operation: RedisOperation,
        args: &[&RuntimeValue],
        mask: u64,
        wake: Option<&RuntimeCancellation>,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> Result<RuntimeValue, C> {
        self.execute_controlled(
            operation,
            args,
            mask,
            RedisControl {
                deadline: None,
                wake,
            },
            checkpoint,
        )
        .map_err(|failure| match failure {
            ExecutionFailure::Runtime(error) => Failure::Runtime(error),
            ExecutionFailure::Interrupted(control)
            | ExecutionFailure::InterruptedWithCleanup(control, _) => Failure::Interrupted(control),
            ExecutionFailure::Fatal(_) => unreachable!("Redis dispatch has no fatal conversion"),
        })
    }

    /// Execute under root control and provide a redacted write-outcome cause with a host interruption.
    pub fn execute_controlled<C>(
        &self,
        operation: RedisOperation,
        args: &[&RuntimeValue],
        mask: u64,
        control: RedisControl<'_>,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> std::result::Result<RuntimeValue, ExecutionFailure<C>> {
        self.execute_with_output(operation, args, mask, control, checkpoint, || Ok(()))
    }

    /// Allow the ABI to reserve an output box after slot and authority checks, before any I/O.
    pub(crate) fn execute_with_output<C>(
        &self,
        operation: RedisOperation,
        args: &[&RuntimeValue],
        mask: u64,
        control: RedisControl<'_>,
        mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
        prepare_output: impl FnOnce() -> RuntimeResult<()>,
    ) -> std::result::Result<RuntimeValue, ExecutionFailure<C>> {
        let mut unknown = false;
        let executed = (|| -> Result<RuntimeValue, C> {
            validate_slots(&self.0, operation, args)?;
            let mask = self.0.db.authorize(mask, operation.capability())?;
            let mut check = || {
                checkpoint().map_err(Failure::Interrupted)?;
                if let Err(fallback) = control.check() {
                    checkpoint().map_err(Failure::Interrupted)?;
                    return Err(fallback.into());
                }
                Ok(())
            };
            let mut budget = Budget::new(&mut check);
            budget.check_host()?;
            let start = Instant::now();

            use RedisOperation as Op;
            use RuntimeValue::{Array, Bool, Int, None, RedisConnection, RedisResult, Str};
            let request = &self.0;
            Ok(match (operation, args) {
                (Op::RedisConnectLocal, [Str(host), Int(port), Int(db), Int(ms)]) => {
                    let destination =
                        host.with_str(|host| Destination::local(host, *port, *db))??;
                    control.start(&mut budget, start, Timeout::Connect, Some(*ms))?;
                    budget.check()?;
                    prepare_output()?;
                    self.connect(&destination, mask, &mut budget, control.wake)?
                }
                (Op::RedisConnect, [Str(alias), Int(ms)]) => {
                    control.start(&mut budget, start, Timeout::Connect, Some(*ms))?;
                    budget.check()?;
                    let profile = alias.with_str(profile::profile)??;
                    budget.check()?;
                    prepare_output()?;
                    self.connect(&Destination::Tls(profile), mask, &mut budget, control.wake)?
                }
                (Op::RedisClose, [RedisConnection(connection)]) => {
                    control.start(&mut budget, start, Timeout::Cleanup, Option::None)?;
                    with_slot::<Session, _>(connection, |mut state| -> Result<(), C> {
                        if let Some(Session::Direct(mut direct)) = state.take() {
                            direct.permit.transition(ConnectionPhase::Closing)?;
                            direct.connection.close(&mut budget, control.wake)?;
                        }
                        Ok(())
                    })??;
                    None
                }
                (Op::RedisPing, [RedisConnection(connection), Int(ms)]) => {
                    self.exchange(
                        connection,
                        mask,
                        &mut budget,
                        control.wake,
                        &mut unknown,
                        |budget| {
                            control.start(budget, start, Timeout::Ping, Some(*ms))?;
                            Ok((Command::new("PING", &[], &request.db, budget)?, ()))
                        },
                    )?;
                    Bool(true)
                }
                (
                    Op::RedisCommand,
                    [RedisConnection(connection), Str(verb), Array(args), Int(ms)],
                ) => {
                    let (result, handle) = self.exchange(
                        connection,
                        mask,
                        &mut budget,
                        control.wake,
                        &mut unknown,
                        |budget| {
                            let command = verb.with_str(|verb| {
                                let kind = if verb == "PING" {
                                    Timeout::Ping
                                } else {
                                    Timeout::Operation
                                };
                                control.start(budget, start, kind, Some(*ms))?;
                                copy_arguments(verb, args, &request.db, budget)
                            })??;
                            prepare_output()?;
                            Ok((command, request.results.reserve(request)?))
                        },
                    )?;
                    with_slot::<Response, _>(&handle, |mut state| state.value = Some(result))?;
                    RedisResult(handle)
                }
                (Op::RedisCount, [RedisResult(result)]) => {
                    Int(with_slot::<Response, _>(result, |state| {
                        Ok::<_, RuntimeError>(live(state.value.as_ref())?.items.len() as i64)
                    })??)
                }
                (
                    Op::RedisKind | Op::RedisFetchBytes | Op::RedisFetchInt,
                    [RedisResult(result), Int(index)],
                ) => with_slot::<Response, _>(result, |state| -> Result<RuntimeValue, C> {
                    let items = &live(state.value.as_ref())?.items;
                    let index = usize::try_from(*index).map_err(|_| Error::Index)?;
                    match (operation, items.get(index).ok_or(Error::Index)?) {
                        (Op::RedisKind, item) => {
                            prepare_output()?;
                            Ok(Str(StringHandle::new(item.kind())?))
                        }
                        (Op::RedisFetchBytes, Item::Bytes(bytes)) => {
                            prepare_output()?;
                            let mut memory = request.db.memory(Driver::Redis);
                            let mut values = Vec::new();
                            memory.reserve_vec(&mut values, bytes.len())?;
                            for chunk in bytes.chunks(CHECK_ITEMS) {
                                budget.check_host()?;
                                values.extend(chunk.iter().map(|&byte| Int(i64::from(byte))));
                            }
                            let array = ArrayHandle::try_new(values)?;
                            budget.check_host()?;
                            Ok(Array(array))
                        }
                        (Op::RedisFetchInt, Item::Int(value)) => Ok(Int(*value)),
                        _ => Err(Error::Type.into()),
                    }
                })??,
                (Op::RedisResultClose, [RedisResult(result)]) => {
                    with_slot::<Response, _>(result, |mut state| state.close())?;
                    None
                }
                _ => return Err(mismatch().into()),
            })
        })();
        executed.map_err(|failure| match failure {
            Failure::Interrupted(control) if unknown => {
                ExecutionFailure::InterruptedWithCleanup(control, Error::OutcomeUnknown.into())
            }
            other => other.into(),
        })
    }

    /// Reserve physical capacity and a handle before dialing, then publish only a verified session.
    fn connect<C>(
        &self,
        destination: &Destination,
        mask: u64,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
    ) -> Result<RuntimeValue, C> {
        budget.check()?;
        let request = &self.0;
        let mut permit = request
            .db
            .connection(Driver::Redis, Some(destination.accounting_target()))
            .map_err(legacy_limit)?;
        let handle = request.connections.reserve(request)?;
        let connection = Connection::open(destination, &request.db, mask, budget, wake)?;
        budget.check()?;
        connection.check()?;
        permit.transition(ConnectionPhase::Leased)?;
        with_slot::<Session, _>(&handle, |mut state| {
            state.value = Some(Session::Direct(Direct { connection, permit }))
        })?;
        Ok(RuntimeValue::RedisConnection(handle))
    }

    /// Run one command on a direct connection or a live lease. Any uncertain session is immediately retired.
    fn exchange<C, T>(
        &self,
        handle: &ComponentHandle,
        mask: u64,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
        unknown: &mut bool,
        prepare: impl FnOnce(&mut Budget<'_, Failure<C>>) -> Result<(Command, T), C>,
    ) -> Result<(Response, T), C> {
        with_slot::<Session, _>(handle, |mut state| {
            let readiness = match state.value.as_mut().ok_or(Error::Closed)? {
                Session::Direct(direct) => direct.connection.check(),
                Session::Pooled(lease) => {
                    budget.watch_lease(lease.control());
                    lease.check()
                }
            };
            if let Err(error) = readiness {
                state.close();
                return Err(error.into());
            }
            let (command, output) = match prepare(budget) {
                Ok(prepared) => prepared,
                Err(error) => {
                    if matches!(&state.value, Some(Session::Pooled(lease)) if lease.check().is_err())
                    {
                        state.close();
                    }
                    return Err(error);
                }
            };
            let session = state.value.as_mut().ok_or(Error::Closed)?;
            let connection = match session {
                Session::Direct(direct) => Ok(&mut direct.connection),
                Session::Pooled(lease) => lease.operation(mask),
            };
            let connection =
                match connection.and_then(|connection| connection.check().map(|()| connection)) {
                    Ok(connection) => connection,
                    Err(error) => {
                        state.close();
                        return Err(error.into());
                    }
                };
            let outcome = connection.exchange(command, false, budget, wake);
            let publish = if outcome.is_ok() {
                budget.check_host()
            } else {
                Ok(())
            };
            if !connection.is_open() || publish.is_err() {
                state.close();
            }
            publish?;
            outcome.map(|response| (response, output)).map_err(|error| {
                *unknown = error.unknown;
                error.failure
            })
        })?
    }
}

/// Reject the wrong dynamic shape or a foreign resource before checking authority.
fn validate_slots(
    request: &Rc<Request>,
    op: RedisOperation,
    args: &[&RuntimeValue],
) -> RuntimeResult<()> {
    if args.len() != op.parameters().len() {
        return Err(mismatch());
    }
    use RuntimeValue as V;
    for (arg, &(_, expected)) in args.iter().zip(op.parameters()) {
        match (expected, arg) {
            (ValueType::Int, V::Int(_))
            | (ValueType::Str, V::Str(_))
            | (ValueType::IntArrayArray, V::Array(_)) => {}
            (ValueType::RedisConnection, V::RedisConnection(handle)) => {
                verify_slot::<Session>(request, handle)?
            }
            (ValueType::RedisResult, V::RedisResult(handle)) => {
                verify_slot::<Response>(request, handle)?
            }
            _ => return Err(mismatch()),
        }
    }
    Ok(())
}

/// Static operation shape diagnostic.
fn mismatch() -> RuntimeError {
    RuntimeError::type_mismatch("Redis 操作的声明参数", "Redis 实参")
}

/// Borrow an existing owned value without accepting a closed alias.
fn live<T>(value: Option<&T>) -> RuntimeResult<&T> {
    value.ok_or_else(RuntimeError::resource_closed)
}

/// Copy the validated argument shape into charged byte buffers, then encode while both copies are charged.
fn copy_arguments<C>(
    verb: &str,
    args: &ArrayHandle,
    request: &DbRequest,
    budget: &mut Budget<'_, Failure<C>>,
) -> Result<Command, C> {
    args.with_elements(|rows| {
        Command::shape(verb, rows.len())?;
        budget.check()?;
        let _parameters = request.reserve(Driver::Redis, Resource::Parameter)?;
        let mut memory = request.memory(Driver::Redis);
        let mut copied: [Vec<u8>; resp::MAX_ARGUMENTS] = std::array::from_fn(|_| Vec::new());
        for (index, (row, bytes)) in rows.iter().zip(&mut copied).enumerate() {
            let RuntimeValue::Array(array) = row else {
                return Err(RuntimeError::type_mismatch("[int]", "Redis 参数项").into());
            };
            array.with_elements(|values| {
                let max = match (verb, index) {
                    ("SET", 1) => resp::MAX_BULK,
                    ("EXPIRE", 1) => 10,
                    _ => 1024,
                };
                if values.len() > max {
                    return Err(if verb == "EXPIRE" && index == 1 {
                        Error::Config
                    } else {
                        Error::LimitExceeded
                    }
                    .into());
                }
                memory.reserve_vec(bytes, values.len())?;
                for chunk in values.chunks(CHECK_ITEMS) {
                    budget.check()?;
                    for value in chunk {
                        let RuntimeValue::Int(value) = value else {
                            return Err(RuntimeError::type_mismatch("int", "Redis 字节项").into());
                        };
                        bytes.push(u8::try_from(*value).map_err(|_| Error::Config)?);
                    }
                }
                Ok::<_, Failure<C>>(())
            })??;
        }
        let slices = copied.each_ref().map(Vec::as_slice);
        Command::new(verb, &slices[..rows.len()], request, budget)
    })?
}

#[cfg(test)]
/// 通过回环服务器校验请求资源、权限顺序和 socket 失效行为。
pub(crate) mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use super::*;
    use RuntimeValue::{Array, Bool, Int, RedisConnection, Str};
    use xiao_intrinsics::{
        CAPABILITY_CLOCK, CAPABILITY_CRYPTO, CAPABILITY_DATABASE, CAPABILITY_NETWORK,
    };
    use xiao_runtime::StringHandle;

    /// 回环测试执行网络操作时授予的能力集合。
    pub(crate) const AUTHORIZED: u64 =
        CAPABILITY_DATABASE | CAPABILITY_NETWORK | CAPABILITY_CLOCK | CAPABILITY_CRYPTO;
    /// 等待回环服务器和客户端交换的测试上限。
    pub(crate) const WAIT: Duration = Duration::from_secs(3);

    /// 在测试截止时间内接收本地客户端，并返回配置读写超时的缓冲流。
    pub(crate) fn accept(listener: &TcpListener) -> BufReader<std::net::TcpStream> {
        listener.set_nonblocking(true).unwrap();
        let deadline = Instant::now() + WAIT;
        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("Redis fixture accept failed: {error}"),
            }
        };
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(WAIT)).unwrap();
        stream.set_write_timeout(Some(WAIT)).unwrap();
        BufReader::new(stream)
    }

    /// 读取回环客户端发出的 RESP bulk 字符串数组。
    pub(crate) fn read_command(reader: &mut BufReader<std::net::TcpStream>) -> Vec<Vec<u8>> {
        /// 读取并验证以 CRLF 结尾的测试报文行，返回行内容。
        fn line(reader: &mut BufReader<std::net::TcpStream>) -> Vec<u8> {
            let mut bytes = Vec::new();
            reader.read_until(b'\n', &mut bytes).unwrap();
            assert!(bytes.ends_with(b"\r\n"));
            bytes.truncate(bytes.len() - 2);
            bytes
        }
        let count: usize = std::str::from_utf8(&line(reader)[1..])
            .unwrap()
            .parse()
            .unwrap();
        (0..count)
            .map(|_| {
                let len: usize = std::str::from_utf8(&line(reader)[1..])
                    .unwrap()
                    .parse()
                    .unwrap();
                let mut value = vec![0; len];
                reader.read_exact(&mut value).unwrap();
                let mut ending = [0; 2];
                reader.read_exact(&mut ending).unwrap();
                assert_eq!(&ending, b"\r\n");
                value
            })
            .collect()
    }

    /// 把测试字节切片构造成命令入口需要的嵌套整数数组。
    pub(crate) fn byte_args(values: &[&[u8]]) -> RuntimeValue {
        RuntimeValue::Array(
            ArrayHandle::try_new(
                values
                    .iter()
                    .map(|bytes| {
                        RuntimeValue::Array(
                            ArrayHandle::try_new(
                                bytes.iter().map(|byte| Int(i64::from(*byte))).collect(),
                            )
                            .unwrap(),
                        )
                    })
                    .collect(),
            )
            .unwrap(),
        )
    }

    /// 用指定的能力掩码和检查点调用请求上下文。
    fn invoke<C>(
        context: &RedisContext,
        operation: RedisOperation,
        values: &[&RuntimeValue],
        capabilities: u64,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> Result<RuntimeValue, C> {
        context.execute(operation, values, capabilities, None, checkpoint)
    }

    #[test]
    /// 校验句柄归属，以及关闭连接后结果快照仍可由原请求读取。
    fn request_owns_slots_and_materialized_results_outlive_connection_close() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let mut reader = accept(&listener);
            assert_eq!(read_command(&mut reader), [b"PING".to_vec()]);
            reader.get_mut().write_all(b"+PONG\r\n").unwrap();
            assert_eq!(
                read_command(&mut reader),
                [b"GET".to_vec(), b"key".to_vec()]
            );
            reader.get_mut().write_all(b"$3\r\na\0b\r\n").unwrap();
            assert_eq!(
                read_command(&mut reader),
                [b"GET".to_vec(), b"bad".to_vec()]
            );
            reader
                .get_mut()
                .write_all(b"-WRONGTYPE private detail\r\n")
                .unwrap();
            assert_eq!(read_command(&mut reader), [b"PING".to_vec()]);
            reader.get_mut().write_all(b"+PONG\r\n").unwrap();
        });

        let context = RedisContext::default();
        let host = Str(StringHandle::new("127.0.0.1").unwrap());
        let port = Int(i64::from(port));
        let db = Int(0);
        let timeout = Int(1000);
        let connection = invoke(
            &context,
            RedisOperation::RedisConnectLocal,
            &[&host, &port, &db, &timeout],
            AUTHORIZED,
            || Ok::<_, ()>(()),
        )
        .unwrap();
        assert!(matches!(&connection, RedisConnection(_)));

        for (verb, args, code) in [
            ("FLUSHALL", byte_args(&[]), "DB_UNSUPPORTED"),
            (
                "GET\r\nPING",
                byte_args(&[b"never-written"]),
                "DB_UNSUPPORTED",
            ),
            ("GET", byte_args(&[]), "DB_CONFIG"),
            ("EXPIRE", byte_args(&[b"key", b"2147483648"]), "DB_CONFIG"),
        ] {
            let verb = Str(StringHandle::new(verb).unwrap());
            let rejected = invoke(
                &context,
                RedisOperation::RedisCommand,
                &[&connection, &verb, &args, &timeout],
                AUTHORIZED,
                || Ok::<_, ()>(()),
            );
            assert!(matches!(rejected, Err(Failure::Runtime(error)) if error.code() == code));
        }

        let verb = Str(StringHandle::new("GET").unwrap());
        let key = byte_args(&[b"key"]);
        let result = invoke(
            &context,
            RedisOperation::RedisCommand,
            &[&connection, &verb, &key, &timeout],
            AUTHORIZED,
            || Ok::<_, ()>(()),
        )
        .unwrap();
        assert!(matches!(
            invoke(
                &context,
                RedisOperation::RedisCount,
                &[&result],
                CAPABILITY_DATABASE,
                || Ok::<_, ()>(())
            ),
            Ok(Int(1))
        ));

        let bad_key = byte_args(&[b"bad"]);
        let wrong_type = invoke(
            &context,
            RedisOperation::RedisCommand,
            &[&connection, &verb, &bad_key, &timeout],
            AUTHORIZED,
            || Ok::<_, ()>(()),
        );
        let Err(Failure::Runtime(error)) = wrong_type else {
            panic!("WRONGTYPE must produce a runtime error");
        };
        assert_eq!(error.code(), "DB_WRONGTYPE");
        assert!(!format!("{error:?} {error}").contains("private detail"));
        assert!(matches!(
            invoke(
                &context,
                RedisOperation::RedisPing,
                &[&connection, &timeout],
                AUTHORIZED,
                || Ok::<_, ()>(())
            ),
            Ok(Bool(true))
        ));

        let index = Int(0);
        let other_request = RedisContext::default();
        assert!(
            invoke(
                &other_request,
                RedisOperation::RedisCount,
                &[&result],
                CAPABILITY_DATABASE,
                || Ok::<_, ()>(())
            )
            .is_err()
        );
        invoke(
            &context,
            RedisOperation::RedisClose,
            &[&connection],
            AUTHORIZED,
            || Ok::<_, ()>(()),
        )
        .unwrap();
        invoke(
            &context,
            RedisOperation::RedisClose,
            &[&connection],
            AUTHORIZED,
            || Ok::<_, ()>(()),
        )
        .unwrap();
        assert!(
            matches!(invoke(&context, RedisOperation::RedisFetchBytes, &[&result, &index], CAPABILITY_DATABASE, || Ok::<_, ()>(())), Ok(Array(array)) if array.with_elements(|bytes| bytes.iter().map(|value| match value { Int(value) => *value as u8, _ => 255 }).collect::<Vec<_>>()).unwrap() == b"a\0b")
        );
        invoke(
            &context,
            RedisOperation::RedisResultClose,
            &[&result],
            CAPABILITY_DATABASE,
            || Ok::<_, ()>(()),
        )
        .unwrap();
        assert!(
            invoke(
                &context,
                RedisOperation::RedisKind,
                &[&result, &index],
                CAPABILITY_DATABASE,
                || Ok::<_, ()>(())
            )
            .is_err()
        );
        drop(result);
        drop(connection);
        drop(context);
        server.join().unwrap();
    }

    #[test]
    /// 校验超时或取消使 socket 失效，已发送的命令只发送一次。
    fn timeout_or_cancel_discards_socket_after_sending_once() {
        for cancel in [false, true] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let token = RuntimeCancellation::default();
            let peer_token = token.clone();
            let (sent, received) = mpsc::channel();
            let server = thread::spawn(move || {
                let mut reader = accept(&listener);
                assert_eq!(read_command(&mut reader), [b"PING".to_vec()]);
                reader.get_mut().write_all(b"+PONG\r\n").unwrap();
                assert_eq!(
                    read_command(&mut reader),
                    [b"INCR".to_vec(), b"key".to_vec()]
                );
                sent.send(()).unwrap();
                if cancel {
                    peer_token.cancel();
                }
                assert_eq!(reader.read(&mut [0]).unwrap(), 0);
            });
            let host = Str(StringHandle::new("127.0.0.1").unwrap());
            let context = RedisContext::default();
            let connection = invoke(
                &context,
                RedisOperation::RedisConnectLocal,
                &[&host, &Int(i64::from(port)), &Int(0), &Int(1000)],
                AUTHORIZED,
                || Ok::<_, ()>(()),
            )
            .unwrap();
            let verb = Str(StringHandle::new("INCR").unwrap());
            let key = byte_args(&[b"key"]);
            let outcome = context.execute(
                RedisOperation::RedisCommand,
                &[
                    &connection,
                    &verb,
                    &key,
                    &Int(if cancel { 3000 } else { 120 }),
                ],
                AUTHORIZED,
                Some(&token),
                || {
                    if token.is_cancelled() {
                        Err(73)
                    } else {
                        Ok(())
                    }
                },
            );
            received.recv_timeout(WAIT).unwrap();
            if cancel {
                assert!(matches!(outcome, Err(Failure::Interrupted(73))));
            } else {
                assert!(
                    matches!(outcome, Err(Failure::Runtime(error)) if error.code() == "DB_OUTCOME_UNKNOWN"
                        && error.suppressed().iter().any(|cause| cause.code() == "DB_TIMEOUT"))
                );
            }
            assert!(
                invoke(
                    &context,
                    RedisOperation::RedisPing,
                    &[&connection, &Int(1000)],
                    AUTHORIZED,
                    || Ok::<_, ()>(())
                )
                .is_err()
            );
            server.join().unwrap();
        }
    }

    #[test]
    /// 校验能力缺失先于配置解析与 socket 访问报告。
    fn capability_order_precedes_socket_and_profile_resolution() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let host = Str(StringHandle::new("127.0.0.1").unwrap());
        let port = Int(i64::from(port));
        let db = Int(0);
        let timeout = Int(1000);
        let context = RedisContext::default();
        let error = invoke(
            &context,
            RedisOperation::RedisConnectLocal,
            &[&host, &port, &db, &timeout],
            0,
            || Ok::<_, ()>(()),
        )
        .unwrap_err();
        assert!(matches!(error, Failure::Runtime(error) if error.code() == "X06-RUNTIME-026"));
        assert!(
            matches!(listener.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
        );

        let profile = Str(StringHandle::new("missing-profile").unwrap());
        let error = invoke(
            &context,
            RedisOperation::RedisConnect,
            &[&profile, &timeout],
            AUTHORIZED,
            || Ok::<_, ()>(()),
        )
        .unwrap_err();
        assert!(matches!(error, Failure::Runtime(error) if error.code() == "DB_CONFIG"));

        for (address, candidate_port, db, ms, code) in [
            (
                "localhost",
                port.clone(),
                Int(0),
                Int(1000),
                "DB_TARGET_DENIED",
            ),
            (
                "127.0.0.2",
                port.clone(),
                Int(0),
                Int(1000),
                "DB_TARGET_DENIED",
            ),
            (
                "192.0.2.1",
                port.clone(),
                Int(0),
                Int(1000),
                "DB_TARGET_DENIED",
            ),
            (
                "::ffff:127.0.0.1",
                port.clone(),
                Int(0),
                Int(1000),
                "DB_TARGET_DENIED",
            ),
            ("127.0.0.1", Int(65536), Int(0), Int(1000), "DB_CONFIG"),
            ("127.0.0.1", port.clone(), Int(1), Int(1000), "DB_CONFIG"),
            ("127.0.0.1", port.clone(), Int(0), Int(0), "DB_CONFIG"),
        ] {
            let host = Str(StringHandle::new(address).unwrap());
            let failure = invoke(
                &context,
                RedisOperation::RedisConnectLocal,
                &[&host, &candidate_port, &db, &ms],
                AUTHORIZED,
                || Ok::<_, ()>(()),
            );
            assert!(matches!(failure, Err(Failure::Runtime(error)) if error.code() == code));
        }
        assert!(matches!(listener.accept(), Err(error)
            if error.kind() == std::io::ErrorKind::WouldBlock));
    }

    #[test]
    /// 校验坏帧和已可见的额外响应使连接失效。
    fn bad_or_extra_reply_disposes_of_the_connection() {
        for (reply, code) in [
            (b"$2\r\nx".as_slice(), "DB_IO"),
            (b"$65537\r\n".as_slice(), "DB_LIMIT_EXCEEDED"),
            (b"$-1\r\n+PONG\r\n".as_slice(), "DB_PROTOCOL"),
            (
                b"-MOVED synthetic-private-detail\r\n".as_slice(),
                "DB_REDIRECT",
            ),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = Int(i64::from(listener.local_addr().unwrap().port()));
            let peer = thread::spawn(move || {
                let mut reader = accept(&listener);
                assert_eq!(read_command(&mut reader), [b"PING".to_vec()]);
                reader.get_mut().write_all(b"+PONG\r\n").unwrap();
                assert_eq!(
                    read_command(&mut reader),
                    [b"GET".to_vec(), b"test-key".to_vec()]
                );
                reader.get_mut().write_all(reply).unwrap();
                let _ = reader.get_mut().shutdown(std::net::Shutdown::Write);
                match reader.read(&mut [0]) {
                    Ok(0) => {}
                    Err(err) if err.kind() == std::io::ErrorKind::ConnectionReset => {}
                    other => panic!("expected the client to close, got {other:?}"),
                }
            });
            let context = RedisContext::default();
            let host = Str(StringHandle::new("127.0.0.1").unwrap());
            let timeout = Int(1000);
            let connection = invoke(
                &context,
                RedisOperation::RedisConnectLocal,
                &[&host, &port, &Int(0), &timeout],
                AUTHORIZED,
                || Ok::<_, ()>(()),
            )
            .unwrap();
            let verb = Str(StringHandle::new("GET").unwrap());
            let args = byte_args(&[b"test-key"]);
            let failure = invoke(
                &context,
                RedisOperation::RedisCommand,
                &[&connection, &verb, &args, &timeout],
                AUTHORIZED,
                || Ok::<_, ()>(()),
            )
            .unwrap_err();
            let Failure::Runtime(error) = failure else {
                panic!("expected a runtime error");
            };
            assert_eq!(error.code(), code);
            let diagnostic = format!("{error:?} {error}");
            assert!(
                !diagnostic.contains("synthetic-private-detail")
                    && !diagnostic.contains("test-key")
            );
            assert!(
                matches!(invoke(&context, RedisOperation::RedisPing, &[&connection, &timeout], AUTHORIZED, || Ok::<_, ()>(())), Err(Failure::Runtime(error)) if error.code() == "X06-RUNTIME-025")
            );
            peer.join().unwrap();
        }
    }

    #[test]
    /// Redis reopens a stale idle slot before sending a business command, keeping the same FIFO admission.
    fn stale_idle_socket_is_replaced_before_dispatch() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = i64::from(listener.local_addr().unwrap().port());
        let (retire, release) = mpsc::channel();
        let (finished, retired) = mpsc::channel();
        let peer = thread::spawn(move || {
            let mut first = accept(&listener);
            assert_eq!(read_command(&mut first), [b"PING".to_vec()]);
            first.get_mut().write_all(b"+PONG\r\n").unwrap();
            release.recv_timeout(WAIT).unwrap();
            first.get_mut().shutdown(std::net::Shutdown::Write).unwrap();
            finished.send(()).unwrap();
            assert_eq!(first.read(&mut [0]).unwrap(), 0);
            let mut second = accept(&listener);
            assert_eq!(read_command(&mut second), [b"PING".to_vec()]);
            second.get_mut().write_all(b"+PONG\r\n").unwrap();
            assert_eq!(read_command(&mut second), [b"PING".to_vec()]);
            second.get_mut().write_all(b"+PONG\r\n").unwrap();
            assert_eq!(second.read(&mut [0]).unwrap(), 0);
        });
        let context = RedisContext::default();
        let control = RedisControl::default();
        let pool = context
            .pool_open_local("stale", "127.0.0.1", port, Some(1), AUTHORIZED, control)
            .unwrap();
        let conn = context.acquire(&pool, None, AUTHORIZED, control).unwrap();
        context.release(&conn, None, AUTHORIZED, control).unwrap();
        retire.send(()).unwrap();
        retired.recv_timeout(WAIT).unwrap();
        let conn = context.acquire(&pool, None, AUTHORIZED, control).unwrap();
        invoke(
            &context,
            RedisOperation::RedisPing,
            &[&conn, &Int(1000)],
            AUTHORIZED,
            || Ok::<_, ()>(()),
        )
        .unwrap();
        context
            .pool_close(&pool, None, AUTHORIZED, control)
            .unwrap();
        peer.join().unwrap();
    }

    #[test]
    /// A creator drain interrupts the active socket on its attached thread and retires the physical slot.
    fn pool_drain_interrupts_a_stalled_redis_read() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = i64::from(listener.local_addr().unwrap().port());
        let (sent, received) = mpsc::channel();
        let peer = thread::spawn(move || {
            let mut reader = accept(&listener);
            assert_eq!(read_command(&mut reader), [b"PING".to_vec()]);
            reader.get_mut().write_all(b"+PONG\r\n").unwrap();
            assert_eq!(
                read_command(&mut reader),
                [b"GET".to_vec(), b"blocked".to_vec()]
            );
            sent.send(()).unwrap();
            assert_eq!(reader.read(&mut [0]).unwrap(), 0);
        });
        let request = DbHost::global().request(AUTHORIZED).unwrap();
        let context = RedisContext::for_request(request.clone());
        let control = RedisControl::default();
        let pool = context
            .pool_open_local("drain", "127.0.0.1", port, Some(1), AUTHORIZED, control)
            .unwrap();
        let worker = thread::spawn(move || {
            let context = RedisContext::for_request(request);
            let proxy = context.pool_attach("drain", AUTHORIZED, control).unwrap();
            let conn = context
                .acquire_proxy(&proxy, None, AUTHORIZED, control)
                .unwrap();
            let verb = Str(StringHandle::new("GET").unwrap());
            let args = byte_args(&[b"blocked"]);
            let result = invoke(
                &context,
                RedisOperation::RedisCommand,
                &[&conn, &verb, &args, &Int(1000)],
                AUTHORIZED,
                || Ok::<_, ()>(()),
            );
            assert!(
                matches!(result, Err(Failure::Runtime(error)) if error.code() == "DB_POOL_CLOSED")
            );
        });
        received.recv_timeout(WAIT).unwrap();
        let error = context
            .pool_close(&pool, Some(60), AUTHORIZED, control)
            .unwrap_err();
        assert_eq!(error.code(), "DB_CLOSE_TIMEOUT");
        worker.join().unwrap();
        peer.join().unwrap();
        assert_eq!(pool.status(), xiao_runtime_db::PoolStatus::Closed);
        context
            .pool_close(&pool, None, AUTHORIZED, control)
            .unwrap();
    }
}
