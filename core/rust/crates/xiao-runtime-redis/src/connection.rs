//! Socket ownership and the single outstanding RESP2 exchange.

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};

use xiao_runtime::RuntimeCancellation;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime_db::{Budget, Error};

use crate::{
    net,
    resp::{self, Command, Item, Reply},
};

/// 持有单节点 Redis socket，关闭或丢弃传输后保留空槽状态。
pub(crate) struct Connection(Option<TcpStream>);

impl Connection {
    /// 校验数字回环地址、端口和数据库索引，生成允许拨号的本地目标。
    pub(crate) fn local_address(
        host: &str,
        port: i64,
        db: i64,
    ) -> std::result::Result<SocketAddr, Error> {
        let ip = match host {
            "127.0.0.1" => IpAddr::V4(Ipv4Addr::LOCALHOST),
            "::1" => IpAddr::V6(Ipv6Addr::LOCALHOST),
            _ => return Err(Error::TargetDenied),
        };
        if !(1..=65535).contains(&port) || db != 0 {
            return Err(Error::Config);
        }
        Ok(SocketAddr::new(ip, port as u16))
    }

    /// 拨号至已校验的本地端点，并在同一预算内通过 PING 确认连接可用。
    pub(crate) fn connect_local<C>(
        address: SocketAddr,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
    ) -> Result<Self, C> {
        let mut connection = Self(Some(net::connect(address, budget, wake)?));
        connection.exchange(Command::new("PING", &[])?, 1024, budget, wake)?;
        if !connection.is_open() {
            return Err(Error::Io.into());
        }
        Ok(connection)
    }

    /// 判断此连接是否仍持有可供命令交换的 socket。
    pub(crate) fn is_open(&self) -> bool {
        self.0.is_some()
    }

    /// 执行一次命令交换并按响应、EOF 或失败类别决定是否保留连接。
    pub(crate) fn exchange<C>(
        &mut self,
        command: Command,
        limit: usize,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
    ) -> Result<Vec<Item>, C> {
        let socket = self.0.as_mut().ok_or(Error::State)?;
        let outcome = exchange(socket, command, limit, budget, wake);
        let outcome = budget.check().and(outcome);
        match outcome {
            Ok((Reply::Items(items), eof)) => {
                if eof {
                    self.0.take();
                }
                Ok(items)
            }
            Ok((Reply::Rejected(error), eof)) => {
                if eof || error != Error::WrongType {
                    self.0.take();
                }
                Err(error.into())
            }
            Err(error) => {
                self.0.take();
                Err(error)
            }
        }
    }
}

/// 发送已编码帧，按命令形状解码单个响应，并探测响应后的 EOF 或额外数据。
fn exchange<C>(
    socket: &mut TcpStream,
    command: Command,
    limit: usize,
    budget: &mut Budget<'_, Failure<C>>,
    wake: Option<&RuntimeCancellation>,
) -> Result<(Reply, bool), C> {
    let wait = net::Wait::new(wake);
    if peer_finished(socket, budget)? {
        return Err(Error::Io.into());
    }
    net::write_all(socket, &command.frame, budget, &wait)?;
    let reply = resp::decode(command.shape, limit, |output| {
        net::read(socket, output, budget, &wait)
    })?;
    let eof = peer_finished(socket, budget)?;
    Ok((reply, eof))
}

/// Reject already-visible unsolicited data, including an extra reply in the same TCP read window.
fn peer_finished<C>(socket: &TcpStream, budget: &mut Budget<'_, Failure<C>>) -> Result<bool, C> {
    loop {
        budget.check()?;
        let result = socket.peek(&mut [0]);
        budget.check()?;
        match result {
            Ok(0) => return Ok(true),
            Ok(_) => return Err(Error::Protocol.into()),
            Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(false),
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return Err(Error::Io.into()),
        }
    }
}
