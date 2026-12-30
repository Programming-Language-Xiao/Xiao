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
use xiao_runtime_db::{Budget, Error};

/// 非阻塞 socket 尚未就绪时，单次等待的最长时段。
const WAIT_STEP: Duration = Duration::from_millis(5);
/// 两次操作预算检查之间允许读写的最大字节数。
const IO_STEP: usize = 4 * 1024;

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
pub(crate) struct Wait {
    _registration: Option<CancelHookRegistration>,
    _signal: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Wait {
    /// 为当前线程注册取消唤醒回调，供非阻塞 I/O 等待使用。
    pub(crate) fn new(wake: Option<&RuntimeCancellation>) -> Self {
        let signal = wake.map(|_| {
            let thread = std::thread::current();
            Arc::new(move || thread.unpark()) as Arc<dyn Fn() + Send + Sync>
        });
        let registration = wake
            .zip(signal.as_ref())
            .and_then(|(token, signal)| token.register_cancel_hook(signal));
        Self {
            _registration: registration,
            _signal: signal,
        }
    }

    /// 等待到取消唤醒或短时段结束，再检查宿主和操作预算。
    fn pause<C>(&self, budget: &mut Budget<'_, Failure<C>>) -> Result<(), C> {
        let duration = budget.remaining()?.min(WAIT_STEP);
        std::thread::park_timeout(duration);
        budget.check()
    }
}

#[cfg(any(unix, windows))]
/// 在预算内完成非阻塞拨号，并核对实际连接的数字对端。
pub(crate) fn connect<C>(
    address: SocketAddr,
    budget: &mut Budget<'_, Failure<C>>,
    wake: Option<&RuntimeCancellation>,
) -> Result<TcpStream, C> {
    budget.check()?;
    let stream = open_tcp(address).map_err(|_| Error::Connect)?;
    let wait = Wait::new(wake);
    budget.check()?;
    let started = start_connect(raw_socket(&stream), address);
    budget.check()?;
    match started {
        Ok(()) => {}
        Err(error) if connect_pending(&error) => loop {
            budget.check()?;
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
    budget.check()?;
    let peer = stream.peer_addr().map_err(|_| Error::Connect)?;
    if peer != address {
        return Err(Error::TargetDenied.into());
    }
    stream.set_nodelay(true).map_err(|_| Error::Io)?;
    Ok(stream)
}

#[cfg(not(any(unix, windows)))]
/// 在缺少受支持 socket 实现的平台报告连接不受支持。
pub(crate) fn connect<C>(
    _: SocketAddr,
    _: &mut Budget<'_, Failure<C>>,
    _: Option<&RuntimeCancellation>,
) -> Result<TcpStream, C> {
    Err(Error::Unsupported.into())
}

/// 读取至多一段数据，在重试和等待前后检查预算。
pub(crate) fn read<C>(
    stream: &mut TcpStream,
    output: &mut [u8],
    budget: &mut Budget<'_, Failure<C>>,
    wait: &Wait,
) -> Result<usize, C> {
    let limit = output.len().min(IO_STEP);
    let output = &mut output[..limit];
    loop {
        budget.check()?;
        let result = stream.read(output);
        budget.check()?;
        match result {
            Ok(count) => return Ok(count),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => wait.pause(budget)?,
            Err(_) => return Err(Error::Io.into()),
        }
    }
}

/// 分段写完命令帧，短写继续，零进度或 I/O 失败返回诊断。
pub(crate) fn write_all<C>(
    stream: &mut TcpStream,
    mut input: &[u8],
    budget: &mut Budget<'_, Failure<C>>,
    wait: &Wait,
) -> Result<(), C> {
    while !input.is_empty() {
        budget.check()?;
        let output = &input[..input.len().min(IO_STEP)];
        let result = stream.write(output);
        budget.check()?;
        match result {
            Ok(0) => return Err(Error::Io.into()),
            Ok(count) => {
                input = &input[count..];
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => wait.pause(budget)?,
            Err(_) => return Err(Error::Io.into()),
        }
    }
    Ok(())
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
            let stream = connect(address, &mut budget, None).unwrap();
            assert_eq!(stream.peer_addr().unwrap(), address);
            assert!(stream.take_error().unwrap().is_none());
        }
    }
}
