//! 本地单节点 transport：数值拨号、非阻塞收发及可唤醒的期限等待。

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
#[cfg(windows)]
use std::sync::OnceLock;
use std::time::Duration;

use xiao_runtime::RuntimeCancellation;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime::concurrency::CancelHookRegistration;
use xiao_runtime_db::{Budget, CHECK_BYTES, Error, Stage};

use crate::RedisProfile;

/// 非阻塞 socket 尚未就绪时，单次等待的最长时段。
const WAIT_STEP: Duration = Duration::from_millis(5);
/// 两次操作预算检查之间允许读写的最大字节数。
const IO_STEP: usize = CHECK_BYTES;
/// A session may transfer at most this many actual wire bytes in each direction.
const WIRE_BYTES: usize = 16 * 1024 * 1024;

/// Only actual socket progress renews the short no-progress deadline.
pub(crate) fn progress<C>(budget: &mut Budget<'_, Failure<C>>) {
    budget.start_stage(Stage::NoProgress, Some(Duration::from_secs(1)));
}

#[cfg(unix)]
/// Unix socket 系统调用使用的原始文件描述符。
type RawSocket = std::os::fd::RawFd;
#[cfg(windows)]
/// Winsock 调用使用的原始 socket 句柄。
type RawSocket = std::os::windows::io::RawSocket;

#[cfg(unix)]
/// 从 Rust TCP 流借用其 Unix 文件描述符。
fn raw_socket(stream: &TcpStream) -> RawSocket {
    use std::os::fd::AsRawFd;
    stream.as_raw_fd()
}

#[cfg(windows)]
/// 从 Rust TCP 流借用其 Winsock 句柄。
fn raw_socket(stream: &TcpStream) -> RawSocket {
    use std::os::windows::io::AsRawSocket;
    stream.as_raw_socket()
}

#[cfg(unix)]
/// 读取当前线程的 Unix socket 系统调用错误。
fn last_error() -> io::Error {
    io::Error::last_os_error()
}

#[cfg(windows)]
/// 把当前线程的 Winsock 错误转换为标准 I/O 错误。
fn last_error() -> io::Error {
    // SAFETY: retrieves the Winsock error for the current thread.
    io::Error::from_raw_os_error(unsafe {
        windows_sys::Win32::Networking::WinSock::WSAGetLastError()
    })
}

/// 持有等待期间的取消唤醒回调及其注册记录。
pub(crate) struct Wait<'a> {
    profile: Option<&'a RedisProfile>,
    _registration: Option<CancelHookRegistration>,
    _signal: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl<'a> Wait<'a> {
    /// 为当前线程注册取消唤醒回调，供非阻塞 I/O 等待使用。
    pub(crate) fn new(
        wake: Option<&RuntimeCancellation>,
        profile: Option<&'a RedisProfile>,
    ) -> Self {
        let signal = wake.map(|_| {
            let thread = std::thread::current();
            Arc::new(move || thread.unpark()) as Arc<dyn Fn() + Send + Sync>
        });
        let registration = wake
            .zip(signal.as_ref())
            .and_then(|(token, signal)| token.register_cancel_hook(signal));
        Self {
            profile,
            _registration: registration,
            _signal: signal,
        }
    }

    /// Honor root, task and lease control before observing credential revocation.
    pub(crate) fn check<C>(&self, budget: &mut Budget<'_, Failure<C>>) -> Result<(), C> {
        budget.check()?;
        if let Some(profile) = self.profile {
            profile.check()?;
        }
        Ok(())
    }

    /// 等待到取消唤醒或短时段结束，再检查宿主和操作预算。
    fn pause<C>(&self, budget: &mut Budget<'_, Failure<C>>) -> Result<(), C> {
        let duration = budget.remaining()?.min(WAIT_STEP);
        std::thread::park_timeout(duration);
        self.check(budget)
    }
}

#[cfg(any(unix, windows))]
/// 在预算内完成非阻塞拨号，并核对实际连接的数字对端。
pub(crate) fn connect<C>(
    address: SocketAddr,
    budget: &mut Budget<'_, Failure<C>>,
    wait: &Wait<'_>,
) -> Result<TcpStream, C> {
    wait.check(budget)?;
    let stream = open_tcp(address).map_err(|_| Error::Connect)?;
    wait.check(budget)?;
    let started = start_connect(raw_socket(&stream), address);
    wait.check(budget)?;
    match started {
        Ok(()) => {}
        Err(error) if connect_pending(&error) => loop {
            wait.check(budget)?;
            if let Some(error) = stream.take_error().map_err(|_| Error::Connect)?
                && !connect_pending(&error)
            {
                return Err(Error::Connect.into());
            }
            match stream.peer_addr() {
                Ok(peer) if peer == address => break,
                Ok(_) => return Err(Error::TargetDenied.into()),
                Err(error) if connect_pending(&error) => wait.pause(budget)?,
                Err(_) => return Err(Error::Connect.into()),
            }
        },
        Err(_) => return Err(Error::Connect.into()),
    }
    wait.check(budget)?;
    let peer = stream.peer_addr().map_err(|_| Error::Connect)?;
    if peer != address {
        return Err(Error::TargetDenied.into());
    }
    stream.set_nodelay(true).map_err(|_| Error::Io)?;
    wait.check(budget)?;
    Ok(stream)
}

#[cfg(not(any(unix, windows)))]
/// 在缺少受支持 socket 实现的平台报告连接不受支持。
pub(crate) fn connect<C>(
    _: SocketAddr,
    _: &mut Budget<'_, Failure<C>>,
    _: &Wait<'_>,
) -> Result<TcpStream, C> {
    Err(Error::Unsupported.into())
}

/// Nonblocking socket with actual wire accounting across calls and leases.
pub(crate) struct Wire {
    socket: TcpStream,
    received: usize,
    pub(crate) sent: usize,
}

impl Wire {
    /// Take ownership of an already verified socket.
    pub(crate) fn new(socket: TcpStream) -> Self {
        Self {
            socket,
            received: 0,
            sent: 0,
        }
    }

    /// Check the pinned address against the connected peer.
    pub(crate) fn verify_peer(&self, peer: SocketAddr) -> xiao_runtime_db::Result<()> {
        match self.socket.peer_addr() {
            Ok(actual) if actual == peer => Ok(()),
            Ok(_) => Err(Error::TargetDenied),
            Err(_) => Err(Error::Io),
        }
    }

    /// Inspect readable data or a FIN without consuming any bytes.
    pub(crate) fn peek<C>(
        &self,
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<Option<usize>, C> {
        loop {
            wait.check(budget)?;
            let result = self.socket.peek(&mut [0]);
            wait.check(budget)?;
            match result {
                Ok(count) => return Ok(Some(count)),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(None),
                Err(_) => return Err(Error::Io.into()),
            }
        }
    }

    /// Read up to one chunk without waiting. None means the socket would block.
    pub(crate) fn try_read<C>(
        &mut self,
        output: &mut [u8],
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<Option<usize>, C> {
        wait.check(budget)?;
        let size = output.len().min(IO_STEP).min(WIRE_BYTES - self.received);
        if size == 0 {
            return Err(Error::LimitExceeded.into());
        }
        loop {
            wait.check(budget)?;
            let result = self.socket.read(&mut output[..size]);
            if let Ok(count) = result {
                self.received += count;
            }
            wait.check(budget)?;
            match result {
                Ok(count) if count != 0 => {
                    progress(budget);
                    return Ok(Some(count));
                }
                Ok(count) => return Ok(Some(count)),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(None),
                Err(_) => return Err(Error::Io.into()),
            }
        }
    }

    /// Read one chunk, checking cancellation while the socket has no data.
    pub(crate) fn read<C>(
        &mut self,
        output: &mut [u8],
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<usize, C> {
        loop {
            if let Some(count) = self.try_read(output, budget, wait)? {
                return Ok(count);
            }
            wait.pause(budget)?;
        }
    }

    /// Send a bounded frame or TLS chunk, recording delivery before any post-write checkpoint.
    pub(crate) fn write<C>(
        &mut self,
        mut input: &[u8],
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<(), C> {
        wait.check(budget)?;
        if input.len() > WIRE_BYTES - self.sent {
            return Err(Error::LimitExceeded.into());
        }
        while !input.is_empty() {
            wait.check(budget)?;
            let result = self.socket.write(&input[..input.len().min(IO_STEP)]);
            if let Ok(count) = result {
                self.sent += count;
            }
            wait.check(budget)?;
            match result {
                Ok(0) => return Err(Error::Io.into()),
                Ok(count) => {
                    progress(budget);
                    input = &input[count..];
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => wait.pause(budget)?,
                Err(_) => return Err(Error::Io.into()),
            }
        }
        Ok(())
    }
}

#[cfg(unix)]
/// 创建对应地址族的 Unix 非阻塞 TCP socket 并交给 Rust 流持有。
fn open_tcp(address: SocketAddr) -> io::Result<TcpStream> {
    use std::os::fd::FromRawFd;

    let domain = if address.is_ipv4() {
        libc::AF_INET
    } else {
        libc::AF_INET6
    };
    #[cfg(target_os = "linux")]
    let kind = libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC;
    #[cfg(not(target_os = "linux"))]
    let kind = libc::SOCK_STREAM;
    // SAFETY: the returned descriptor is immediately transferred to TcpStream.
    let descriptor = unsafe { libc::socket(domain, kind, libc::IPPROTO_TCP) };
    if descriptor < 0 {
        return Err(last_error());
    }
    // SAFETY: descriptor is a newly-created TCP socket and is uniquely owned here.
    let stream = unsafe { TcpStream::from_raw_fd(descriptor) };
    #[cfg(not(target_os = "linux"))]
    {
        // SAFETY: descriptor still belongs to stream and the flag is valid for F_SETFD.
        if unsafe { libc::fcntl(descriptor, libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
            return Err(last_error());
        }
        stream.set_nonblocking(true)?;
    }
    #[cfg(target_os = "macos")]
    {
        // SAFETY: descriptor is live and the option value is a valid integer.
        let enabled = 1_i32;
        let result = unsafe {
            libc::setsockopt(
                descriptor,
                libc::SOL_SOCKET,
                libc::SO_NOSIGPIPE,
                (&raw const enabled).cast(),
                size_of::<i32>() as _,
            )
        };
        if result < 0 {
            return Err(last_error());
        }
    }
    Ok(stream)
}

#[cfg(windows)]
/// 初始化 Winsock，创建对应地址族的非阻塞 socket 并转移所有权。
fn open_tcp(address: SocketAddr) -> io::Result<TcpStream> {
    use std::os::windows::io::FromRawSocket;
    use windows_sys::Win32::Networking::WinSock::*;

    /// 缓存进程首次 Winsock 初始化的返回状态。
    static WINSOCK: OnceLock<i32> = OnceLock::new();
    let initialized = *WINSOCK.get_or_init(|| {
        let mut data = std::mem::MaybeUninit::<WSADATA>::uninit();
        // SAFETY: WSADATA is writable and Winsock initialization is process-scoped.
        unsafe { WSAStartup(0x0202, data.as_mut_ptr()) }
    });
    if initialized != 0 {
        return Err(io::Error::from_raw_os_error(initialized));
    }
    let domain = i32::from(if address.is_ipv4() { AF_INET } else { AF_INET6 });
    // SAFETY: creates one uniquely-owned non-inheritable TCP socket.
    let socket = unsafe {
        WSASocketW(
            domain,
            SOCK_STREAM,
            IPPROTO_TCP,
            std::ptr::null(),
            0,
            WSA_FLAG_OVERLAPPED | WSA_FLAG_NO_HANDLE_INHERIT,
        )
    };
    if socket == INVALID_SOCKET {
        return Err(last_error());
    }
    // SAFETY: socket is newly created and transfers unique ownership.
    let stream = unsafe { TcpStream::from_raw_socket(socket as _) };
    stream.set_nonblocking(true)?;
    Ok(stream)
}

#[cfg(unix)]
/// 为指定数字地址构造 Unix socket 地址并发起连接。
fn start_connect(socket: RawSocket, address: SocketAddr) -> io::Result<()> {
    use std::mem::size_of;

    let result = match address {
        SocketAddr::V4(address) => {
            // SAFETY: zero initializes platform-reserved fields before filling the address.
            let mut raw: libc::sockaddr_in = unsafe { std::mem::zeroed() };
            raw.sin_family = libc::AF_INET as _;
            raw.sin_port = address.port().to_be();
            raw.sin_addr.s_addr = u32::from_ne_bytes(address.ip().octets());
            #[cfg(target_os = "macos")]
            {
                raw.sin_len = size_of::<libc::sockaddr_in>() as u8;
            }
            // SAFETY: raw is a valid IPv4 sockaddr for the live socket.
            unsafe {
                libc::connect(
                    socket,
                    (&raw const raw).cast(),
                    size_of::<libc::sockaddr_in>() as _,
                )
            }
        }
        SocketAddr::V6(address) => {
            // SAFETY: zero initializes platform-reserved fields before filling the address.
            let mut raw: libc::sockaddr_in6 = unsafe { std::mem::zeroed() };
            raw.sin6_family = libc::AF_INET6 as _;
            raw.sin6_port = address.port().to_be();
            raw.sin6_addr.s6_addr = address.ip().octets();
            #[cfg(target_os = "macos")]
            {
                raw.sin6_len = size_of::<libc::sockaddr_in6>() as u8;
            }
            // SAFETY: raw is a valid IPv6 sockaddr for the live socket.
            unsafe {
                libc::connect(
                    socket,
                    (&raw const raw).cast(),
                    size_of::<libc::sockaddr_in6>() as _,
                )
            }
        }
    };
    if result < 0 {
        Err(last_error())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
/// 为指定数字地址构造 Winsock 地址结构并发起连接。
fn start_connect(fd: RawSocket, address: SocketAddr) -> io::Result<()> {
    use std::mem::size_of;
    use windows_sys::Win32::Networking::WinSock::*;

    let result = match address {
        SocketAddr::V4(address) => {
            let raw = SOCKADDR_IN {
                sin_family: AF_INET,
                sin_port: address.port().to_be(),
                sin_addr: IN_ADDR {
                    S_un: IN_ADDR_0 {
                        S_addr: u32::from_ne_bytes(address.ip().octets()),
                    },
                },
                sin_zero: [0; 8],
            };
            // SAFETY: raw is a valid IPv4 sockaddr for the live socket.
            unsafe {
                windows_sys::Win32::Networking::WinSock::connect(
                    fd as _,
                    (&raw const raw).cast(),
                    size_of::<SOCKADDR_IN>() as i32,
                )
            }
        }
        SocketAddr::V6(address) => {
            let raw = SOCKADDR_IN6 {
                sin6_family: AF_INET6,
                sin6_port: address.port().to_be(),
                sin6_addr: IN6_ADDR {
                    u: IN6_ADDR_0 {
                        Byte: address.ip().octets(),
                    },
                },
                ..Default::default()
            };
            // SAFETY: raw is a valid IPv6 sockaddr for the live socket.
            unsafe {
                windows_sys::Win32::Networking::WinSock::connect(
                    fd as _,
                    (&raw const raw).cast(),
                    size_of::<SOCKADDR_IN6>() as i32,
                )
            }
        }
    };
    if result < 0 {
        Err(last_error())
    } else {
        Ok(())
    }
}

#[cfg(unix)]
/// 识别 Unix 上仍可等待连接完成的错误状态。
fn connect_pending(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::EINPROGRESS)
            | Some(libc::EINTR)
            | Some(libc::EALREADY)
            | Some(libc::EWOULDBLOCK)
    ) || error.kind() == io::ErrorKind::NotConnected
}

#[cfg(windows)]
/// 识别 Winsock 上仍可等待连接完成的错误状态。
fn connect_pending(error: &io::Error) -> bool {
    use windows_sys::Win32::Networking::WinSock::{WSAEALREADY, WSAEINPROGRESS, WSAEWOULDBLOCK};
    matches!(
        error.raw_os_error(),
        Some(WSAEINPROGRESS) | Some(WSAEWOULDBLOCK) | Some(WSAEALREADY)
    ) || error.kind() == io::ErrorKind::NotConnected
}

#[cfg(test)]
/// 覆盖对本地 IPv4 和可用 IPv6 回环端点的拨号。
mod tests {
    use super::*;

    #[test]
    /// 确认连接返回的实际对端与测试监听地址一致。
    fn local_nonblocking_dial_checks_the_actual_peer() {
        let ipv4 = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let ipv6 = std::net::TcpListener::bind("[::1]:0");
        if let Ok(listener) = &ipv6 {
            eprintln!(
                "Redis fixture exercises IPv6 peer {}",
                listener.local_addr().unwrap().ip()
            );
        }
        for listener in std::iter::once(ipv4).chain(ipv6) {
            let address = listener.local_addr().unwrap();
            let mut checkpoint = || Ok::<_, Failure<()>>(());
            let mut budget = Budget::new(&mut checkpoint);
            budget.start(1000, 30_000, Error::Config).unwrap();
            let stream = connect(address, &mut budget, &Wait::new(None, None)).unwrap();
            assert_eq!(stream.peer_addr().unwrap(), address);
            assert!(stream.take_error().unwrap().is_none());
        }
    }
}
