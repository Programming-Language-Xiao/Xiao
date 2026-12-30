//! Shared dispatch for the VM and the native value slots.

use std::rc::Rc;

use xiao_intrinsics::RedisOperation;
use xiao_runtime::component_support::values::{CHECKPOINT_NODES, Failure, Result, reserve};
use xiao_runtime::containers::ArrayHandle;
use xiao_runtime::{RuntimeCancellation, RuntimeError, RuntimeValue, StringHandle};
use xiao_runtime_db::{Budget, Error, authorize};

use crate::connection::Connection;
use crate::request::{Request, with_slot};
use crate::resp::{self, Command, Item};

/// 校验网络操作超时，绑定宿主检查点并建立绝对截止时间。
fn network_budget<'a, C>(
    ms: i64,
    check: &'a mut dyn FnMut() -> Result<(), C>,
) -> Result<Budget<'a, Failure<C>>, C> {
    let mut budget = Budget::new(check);
    budget.start(ms, 30_000, Error::Config)?;
    budget.check()?;
    Ok(budget)
}

/// Holds the resources belonging to one execution scope on the current thread.
#[derive(Clone, Default)]
pub struct RedisContext(Rc<Request>);

impl RedisContext {
    /// Executes a declared operation using the request's capabilities and interruption channel.
    pub fn execute<C>(
        &self,
        operation: RedisOperation,
        args: &[&RuntimeValue],
        capabilities: u64,
        wake: Option<&RuntimeCancellation>,
        mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> Result<RuntimeValue, C> {
        authorize(capabilities, operation.capability())?;
        checkpoint().map_err(Failure::Interrupted)?;

        use RedisOperation as Op;
        use RuntimeValue::{Array, Bool, Int, None, RedisConnection, RedisResult, Str};
        let request = &self.0;
        let value = match (operation, args) {
            (Op::RedisConnectLocal, [Str(host), Int(port), Int(db), Int(ms)]) => {
                let mut check = || checkpoint().map_err(Failure::Interrupted);
                let mut budget = network_budget(*ms, &mut check)?;
                let address =
                    host.with_str(|host| Connection::local_address(host, *port, *db))??;
                let handle = request.reserve_connection()?;
                let connection = Connection::connect_local(address, &mut budget, wake)?;
                budget.check()?;
                with_slot::<Connection, _>(request, &handle, |mut state| {
                    state.value = Some(connection)
                })?;
                RedisConnection(handle)
            }
            (Op::RedisConnect, [Str(_), Int(_)]) => return Err(Error::Config.into()),
            (Op::RedisClose, [RedisConnection(connection)]) => {
                with_slot::<Connection, _>(request, connection, |mut state| state.close())?;
                None
            }
            (Op::RedisPing, [RedisConnection(connection), Int(ms)]) => {
                let mut check = || checkpoint().map_err(Failure::Interrupted);
                let mut budget = network_budget(*ms, &mut check)?;
                self.exchange(connection, &mut budget, wake, |_| {
                    Ok((Command::new("PING", &[])?, ()))
                })?;
                Bool(true)
            }
            (Op::RedisCommand, [RedisConnection(connection), Str(verb), Array(args), Int(ms)]) => {
                let mut check = || checkpoint().map_err(Failure::Interrupted);
                let mut budget = network_budget(*ms, &mut check)?;
                let (items, handle) = self.exchange(connection, &mut budget, wake, |budget| {
                    let command = verb.with_str(|verb| {
                        let bytes = copy_arguments(args, budget)?;
                        Ok::<_, Failure<C>>(Command::new(verb, &bytes)?)
                    })??;
                    Ok((command, request.reserve_result()?))
                })?;
                with_slot::<Vec<Item>, _>(request, &handle, |mut state| state.value = Some(items))?;
                RedisResult(handle)
            }
            (Op::RedisCount, [RedisResult(result)]) => {
                Int(with_slot::<Vec<Item>, _>(request, result, |state| {
                    Ok::<_, RuntimeError>(live(&state.value)?.len() as i64)
                })??)
            }
            (
                Op::RedisKind | Op::RedisFetchBytes | Op::RedisFetchInt,
                [RedisResult(result), Int(index)],
            ) => with_slot::<Vec<Item>, _>(request, result, |state| -> Result<RuntimeValue, C> {
                let items = live(&state.value)?;
                let index = usize::try_from(*index).map_err(|_| Error::Index)?;
                let item = items.get(index).ok_or(Error::Index)?;
                match (operation, item) {
                    (Op::RedisKind, item) => Ok(Str(StringHandle::new(item.kind())?)),
                    (Op::RedisFetchBytes, Item::Bytes(bytes)) => {
                        let mut values = reserve(bytes.len(), "Redis result bytes")?;
                        for chunk in bytes.chunks(CHECKPOINT_NODES) {
                            checkpoint().map_err(Failure::Interrupted)?;
                            values.extend(chunk.iter().map(|&byte| Int(i64::from(byte))));
                        }
                        checkpoint().map_err(Failure::Interrupted)?;
                        Ok(Array(ArrayHandle::try_new(values)?))
                    }
                    (Op::RedisFetchInt, Item::Int(value)) => Ok(Int(*value)),
                    _ => Err(Error::Type.into()),
                }
            })??,
            (Op::RedisResultClose, [RedisResult(result)]) => {
                with_slot::<Vec<Item>, _>(request, result, |mut state| state.close())?;
                None
            }
            _ => {
                return Err(
                    RuntimeError::type_mismatch("Redis 操作的声明参数", "Redis 实参").into(),
                );
            }
        };
        Ok(value)
    }

    /// 在拥有句柄的请求中准备并执行命令，传输关闭后归还该连接的配额。
    fn exchange<C, T>(
        &self,
        handle: &xiao_runtime::component_support::ComponentHandle,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
        prepare: impl FnOnce(&mut Budget<'_, Failure<C>>) -> Result<(Command, T), C>,
    ) -> Result<(Vec<Item>, T), C> {
        with_slot::<Connection, _>(&self.0, handle, |mut state| {
            let connection = state
                .value
                .as_mut()
                .ok_or_else(RuntimeError::resource_closed)?;
            let (command, output) = prepare(budget)?;
            budget.check()?;
            let outcome = connection.exchange(command, resp::MAX_RESPONSE, budget, wake);
            if !connection.is_open() {
                state.close();
            }
            outcome.map(|items| (items, output))
        })?
    }
}

/// 借用仍处于打开状态的资源，空槽对应资源已关闭。
fn live<T>(value: &Option<T>) -> xiao_runtime::RuntimeResult<&T> {
    value.as_ref().ok_or_else(RuntimeError::resource_closed)
}

/// 在参数个数、单值和总字节限制下，把运行时整数数组复制为 RESP 参数。
fn copy_arguments<C>(
    array: &ArrayHandle,
    budget: &mut Budget<'_, Failure<C>>,
) -> Result<Vec<Vec<u8>>, C> {
    array.with_elements(|rows| {
        if rows.len() > resp::MAX_ARGUMENTS {
            return Err(Error::LimitExceeded.into());
        }
        let mut copied = reserve(rows.len(), "Redis arguments")?;
        let mut total = 0;
        for row in rows {
            budget.check()?;
            let RuntimeValue::Array(array) = row else {
                return Err(RuntimeError::type_mismatch("[int]", "Redis 参数项").into());
            };
            let bytes = array.with_elements(|values| {
                total += values.len().min(resp::MAX_BULK + 1);
                if values.len() > resp::MAX_BULK || total > resp::MAX_REQUEST {
                    return Err(Error::LimitExceeded.into());
                }
                let mut bytes = reserve(values.len(), "Redis argument bytes")?;
                for chunk in values.chunks(CHECKPOINT_NODES) {
                    budget.check()?;
                    for value in chunk {
                        let RuntimeValue::Int(value) = value else {
                            return Err(RuntimeError::type_mismatch("int", "Redis 字节项").into());
                        };
                        bytes.push(u8::try_from(*value).map_err(|_| Error::Config)?);
                    }
                }
                Ok::<_, Failure<C>>(bytes)
            })??;
            copied.push(bytes);
        }
        Ok(copied)
    })?
}

#[cfg(test)]
/// 通过回环服务器校验请求资源、权限顺序和 socket 失效行为。
mod tests {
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
    const AUTHORIZED: u64 =
        CAPABILITY_DATABASE | CAPABILITY_NETWORK | CAPABILITY_CLOCK | CAPABILITY_CRYPTO;
    /// 等待回环服务器和客户端交换的测试上限。
    const WAIT: Duration = Duration::from_secs(3);

    /// 在测试截止时间内接收本地客户端，并返回配置读写超时的缓冲流。
    fn accept(listener: TcpListener) -> BufReader<std::net::TcpStream> {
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
    fn read_command(reader: &mut BufReader<std::net::TcpStream>) -> Vec<Vec<u8>> {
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
    fn byte_args(values: &[&[u8]]) -> RuntimeValue {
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
            let mut reader = accept(listener);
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
                let mut reader = accept(listener);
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
                    matches!(outcome, Err(Failure::Runtime(error)) if error.code() == "DB_TIMEOUT")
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
                let mut reader = accept(listener);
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
}
