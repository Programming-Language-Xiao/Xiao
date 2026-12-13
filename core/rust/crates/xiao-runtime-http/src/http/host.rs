//! 非阻塞宿主套接字及调用线程上的有界等待。

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

#[cfg(unix)]
use libc::{POLLERR, POLLHUP, POLLIN, POLLNVAL, POLLOUT, pollfd as PollFd};
#[cfg(windows)]
use windows_sys::Win32::Networking::WinSock::{
    POLLERR, POLLHUP, POLLIN, POLLNVAL, POLLOUT, WSAPOLLFD as PollFd,
};

use xiao_runtime::RuntimeResult;
use xiao_runtime::component_support::host::CancelHookRegistration;
use xiao_runtime::component_support::values::Result;

use super::Error;
use super::budget::Budget;
use super::limits::{SOCKET_LIMIT, Sockets};
use super::protocol::IO_STEP;

#[cfg(test)]
use super::client::tests as observation;

/// 每个方向申请的 socket 缓冲，实测计入平台开销。
const BUFFER_BYTES: i32 = 64 * 1_024;
/// 与 c-ares 原生套接字号一致的目标平台类型。
pub(super) type Socket = c_ares::Socket;

/// 读取 Rust 持有的 socket，不转移其生命周期。
#[cfg(unix)]
fn raw_socket(socket: &impl std::os::fd::AsRawFd) -> Socket {
    socket.as_raw_fd()
}

/// 读取 Rust 持有的 socket，不转移其生命周期。
#[cfg(windows)]
fn raw_socket(socket: &impl std::os::windows::io::AsRawSocket) -> Socket {
    socket.as_raw_socket() as Socket
}

/// 读取本线程刚刚发生的宿主失败。
#[cfg(unix)]
fn last_error() -> io::Error {
    io::Error::last_os_error()
}

/// 读取本线程刚刚发生的宿主失败。
#[cfg(windows)]
fn last_error() -> io::Error {
    // SAFETY: 读取当前线程的 Winsock 错误。
    io::Error::from_raw_os_error(unsafe {
        windows_sys::Win32::Networking::WinSock::WSAGetLastError()
    })
}

/// poll 与 WSAPoll 的共同读写事件。
#[derive(Clone, Copy)]
pub(super) struct Interest(PollFd);

impl Interest {
    /// 初始化固定轮询数组的空位。
    pub(super) const EMPTY: Self = Self(PollFd {
        fd: 0,
        events: 0,
        revents: 0,
    });

    /// 构造指定方向的轮询登记。
    pub(super) fn new(fd: Socket, read: bool, write: bool) -> Self {
        Self(PollFd {
            fd: fd as _,
            events: (if read { POLLIN } else { 0 }) | (if write { POLLOUT } else { 0 }),
            revents: 0,
        })
    }

    /// 监听接入事件。
    pub(super) fn listener(listener: &TcpListener) -> Self {
        Self::new(raw_socket(listener), true, false)
    }

    /// 监听某个已接入连接的收发事件。
    pub(super) fn stream(stream: &TcpStream, write: bool) -> Self {
        Self::new(raw_socket(stream), !write, write)
    }

    /// 读取登记的原始套接字号。
    pub(super) fn socket(self) -> Socket {
        self.0.fd as _
    }

    /// 根据已登记方向交付实际就绪及终止事件。
    pub(super) fn readiness(self) -> (bool, bool) {
        let fault = self.0.revents & (POLLERR | POLLHUP) != 0;
        let read = self.0.events & POLLIN != 0 && (self.0.revents & POLLIN != 0 || fault);
        let write = self.0.events & POLLOUT != 0 && (self.0.revents & POLLOUT != 0 || fault);
        (read, write)
    }
}

/// 等待端、注册和信号发送端共用一份 socket 预约。
struct Wake {
    reader: UdpSocket,
    _registration: Option<CancelHookRegistration>,
    _signal: Arc<dyn Fn() + Send + Sync>,
    _lease: Arc<Sockets>,
}

/// 持有信号发送端及其预约至并发通知返回。
struct Signal {
    sender: UdpSocket,
    _lease: Arc<Sockets>,
}

impl Signal {
    /// 用非阻塞数据报唤醒接收端。
    fn notify(&self) {
        let _ = self.sender.send(&[1]);
    }
}

/// 真实取消令牌通过回环 UDP 唤醒 poll，借同一次调用的套接字额度。
pub(super) struct Wait(Option<Wake>);

impl Wait {
    /// 在有取消令牌的调用中建立受额度约束的唤醒通道。
    pub(super) fn new<C>(budget: &mut Budget<'_, C>) -> Result<Self, C> {
        budget.check()?;
        let Some(token) = budget.wake() else {
            return Ok(Self(None));
        };
        let lease = Arc::new(Sockets::reserve(2)?);
        let open = || -> io::Result<_> {
            #[cfg(test)]
            observation::observe(observation::Event::Socket);
            let reader = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
            let sender = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
            reader.set_nonblocking(true)?;
            sender.set_nonblocking(true)?;
            sender.connect(reader.local_addr()?)?;
            reader.connect(sender.local_addr()?)?;
            buffers(raw_socket(&reader))?;
            buffers(raw_socket(&sender))?;
            Ok((reader, sender))
        };
        let (reader, sender) = budget.result(open().map_err(|_| Error::Io.into()))?;
        let signal = Signal {
            sender,
            _lease: Arc::clone(&lease),
        };
        let signal: Arc<dyn Fn() + Send + Sync> = Arc::new(move || signal.notify());
        let registration = token.register_cancel_hook(&signal);
        budget.check()?;
        Ok(Self(Some(Wake {
            reader,
            _registration: registration,
            _signal: signal,
            _lease: lease,
        })))
    }

    /// 唤醒后优先交付检查点原有的中断。保留其他描述符的就绪状态。
    pub(super) fn poll<C>(
        &self,
        interests: &mut [Interest],
        timeout: Duration,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        let timeout = budget.wait(timeout)?;
        let result = self.poll_once(interests, timeout);
        budget.result(result.map_err(Into::into))
    }

    /// 已持有描述符的调用方可在无检查点回调的短临界区内等待。
    pub(super) fn poll_once(
        &self,
        interests: &mut [Interest],
        timeout: Duration,
    ) -> RuntimeResult<()> {
        let mut fds = [Interest::EMPTY.0; SOCKET_LIMIT + 1];
        for (item, interest) in fds.iter_mut().zip(interests.iter()) {
            *item = interest.0;
            item.revents = 0;
        }
        let mut count = interests.len();
        if let Some(wake) = &self.0 {
            fds[count] = Interest::new(raw_socket(&wake.reader), true, false).0;
            count += 1;
        }
        let pending = &mut fds[..count];
        #[cfg(test)]
        observation::observe(observation::Event::Poll);
        let result = poll(pending, timeout);
        #[cfg(test)]
        if self.0.is_some() && pending[interests.len()].revents != 0 {
            observation::observe(observation::Event::Wake);
        }
        match result {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                for interest in interests {
                    interest.0.revents = 0;
                }
                return Ok(());
            }
            Err(_) => return Err(Error::Io.into()),
        }
        if let Some(wake) = &self.0
            && pending[interests.len()].revents != 0
        {
            // 一个信号足以令检查点识别取消，清空唤醒 socket 防止忙轮询。
            let _ = wake.reader.recv(&mut [0; 32]);
        }
        for (interest, item) in interests.iter_mut().zip(pending) {
            if item.revents & POLLNVAL != 0 {
                return Err(Error::Io.into());
            }
            interest.0.revents = item.revents;
        }
        Ok(())
    }

    /// 等待一个套接字的请求方向或终止事件。
    fn ready<C>(
        &self,
        stream: &TcpStream,
        write: bool,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        let mut interest = [Interest::new(raw_socket(stream), !write, write)];
        loop {
            self.poll(&mut interest, Duration::MAX, budget)?;
            if interest[0].0.revents != 0 {
                return Ok(());
            }
        }
    }
}

/// 将单调预算换算为 OS poll 的毫秒输入。
fn poll(fds: &mut [PollFd], timeout: Duration) -> io::Result<()> {
    if fds.is_empty() {
        std::thread::sleep(timeout);
        return Ok(());
    }
    let millis = timeout.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as i32;
    #[cfg(unix)]
    // SAFETY: poll 只在调用期间访问给定长度的描述符数组。
    let result = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, millis) };
    #[cfg(windows)]
    // SAFETY: WSAPoll 只在调用期间访问给定长度的描述符数组。
    let result = unsafe {
        windows_sys::Win32::Networking::WinSock::WSAPoll(fds.as_mut_ptr(), fds.len() as u32, millis)
    };
    if result < 0 {
        Err(last_error())
    } else {
        Ok(())
    }
}

/// 绑定数值地址。只有尚未建立 TCP 时才返回 Connect，给调用方尝试下一地址。
pub(super) fn dial<C>(
    address: SocketAddr,
    wait: &Wait,
    budget: &mut Budget<'_, C>,
) -> Result<TcpStream, C> {
    budget.check()?;
    #[cfg(test)]
    observation::observe(observation::Event::Socket);
    let stream = budget.result(open_tcp(address).map_err(|_| Error::Io.into()))?;
    let fd = raw_socket(&stream);
    budget.result(buffers(fd).map_err(|_| Error::Io.into()))?;
    budget.check()?;
    let started = start_connect(fd, address);
    budget.check()?;
    if let Err(error) = started {
        if !connect_pending(&error) {
            return Err(Error::Connect.into());
        }
        wait.ready(&stream, true, budget)?;
        if budget
            .result(stream.take_error().map_err(|_| Error::Io.into()))?
            .is_some()
        {
            return Err(Error::Connect.into());
        }
    }
    // Windows 的失败连接可被 WSAPoll 标为 HUP；核对 TCP 实际已建立。
    let actual = budget.result(stream.peer_addr().map_err(|_| Error::Connect.into()))?;
    #[cfg(test)]
    let actual = observation::reported_peer(actual);
    if actual.port() != address.port() || actual.ip().to_canonical() != address.ip() {
        return Err(Error::TargetDenied.into());
    }
    Ok(stream)
}

/// 单次真实读取至多 16 KiB，WouldBlock 走同一个可取消等待。
pub(super) fn read<C>(
    stream: &TcpStream,
    output: &mut [u8],
    wait: &Wait,
    budget: &mut Budget<'_, C>,
    encrypted: bool,
) -> Result<usize, C> {
    debug_assert!(output.len() <= IO_STEP);
    loop {
        budget.check()?;
        let result = read_once(stream, output);
        budget.check()?;
        match result {
            Ok(count) => {
                if count != 0 {
                    budget.progressed();
                }
                return Ok(count);
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                wait.ready(stream, false, budget)?
            }
            Err(error) if encrypted && disconnected(&error) => return Ok(0),
            Err(_) => return Err(Error::Io.into()),
        }
    }
}

/// 读取一个非阻塞片段，调用方处理就绪、EOF 和清退。
pub(super) fn read_once(mut stream: &TcpStream, output: &mut [u8]) -> io::Result<usize> {
    debug_assert!(output.len() <= IO_STEP);
    #[cfg(test)]
    observation::observe(observation::Event::Read);
    stream.read(output)
}

/// TLS 将宿主终止交给 B7 关闭通知及记录完整性检查。
pub(super) fn disconnected(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted
    )
}

/// 短写仅续写剩余后缀。
pub(super) fn write<C>(
    stream: &TcpStream,
    mut input: &[u8],
    wait: &Wait,
    budget: &mut Budget<'_, C>,
) -> Result<(), C> {
    while !input.is_empty() {
        budget.check()?;
        let result = write_once(stream, input);
        budget.check()?;
        match result {
            Ok(0) => return Err(Error::Io.into()),
            Ok(count) => {
                budget.progressed();
                input = &input[count..];
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                wait.ready(stream, true, budget)?
            }
            Err(_) => return Err(Error::Io.into()),
        }
    }
    Ok(())
}

/// 发送至多一个非阻塞片段。
pub(super) fn write_once(mut stream: &TcpStream, input: &[u8]) -> io::Result<usize> {
    #[cfg(test)]
    observation::observe(observation::Event::Write);
    stream.write(&input[..input.len().min(IO_STEP)])
}

/// 使用已预约的非阻塞 socket，按指定地址族独占监听。
pub(super) fn listen<C>(address: SocketAddr, budget: &mut Budget<'_, C>) -> Result<TcpListener, C> {
    budget.check()?;
    #[cfg(test)]
    observation::observe(observation::Event::Socket);
    let socket = budget.result(open_tcp(address).map_err(|_| Error::Io.into()))?;
    let fd = raw_socket(&socket);
    let options = listen_options(fd, address);
    budget.result(options.map_err(|_| Error::Io.into()))?;
    #[cfg(test)]
    observation::observe(observation::Event::Bind);
    let bound = bind(fd, address);
    budget.result(bound.map_err(|error| {
        if error.kind() == io::ErrorKind::AddrInUse {
            Error::AddressInUse.into()
        } else {
            Error::Io.into()
        }
    }))?;
    #[cfg(unix)]
    // SAFETY: fd 仍由 socket 持有，队列请求值固定为 16。
    let code = unsafe { libc::listen(fd, 16) };
    #[cfg(windows)]
    // SAFETY: fd 仍由 socket 持有，队列请求值固定为 16。
    let code = unsafe { windows_sys::Win32::Networking::WinSock::listen(fd as _, 16) };
    budget.check()?;
    if code < 0 {
        return Err(Error::Io.into());
    }
    #[cfg(unix)]
    let owned = std::os::fd::OwnedFd::from(socket);
    #[cfg(windows)]
    let owned = std::os::windows::io::OwnedSocket::from(socket);
    Ok(TcpListener::from(owned))
}

/// 接入一个连接，额度由调用方在接入前预约。
pub(super) fn accept(listener: &TcpListener) -> io::Result<(TcpStream, SocketAddr)> {
    #[cfg(test)]
    observation::observe(observation::Event::Accept);
    listener.accept()
}

/// 限定每个已接入 socket 的缓冲与阻塞模式。
pub(super) fn configure_accepted(stream: &TcpStream) -> io::Result<()> {
    stream.set_nonblocking(true)?;
    let fd = raw_socket(stream);
    #[cfg(target_os = "macos")]
    set_option(fd, libc::SO_NOSIGPIPE, 1)?;
    buffers(fd)
}

/// 监听队列继承已限定的缓冲配置，IPv6 仅接入本地址族。
fn listen_options(fd: Socket, address: SocketAddr) -> io::Result<()> {
    #[cfg(windows)]
    set_option(
        fd,
        windows_sys::Win32::Networking::WinSock::SO_EXCLUSIVEADDRUSE,
        1,
    )?;
    if address.is_ipv6() {
        #[cfg(unix)]
        set_option_at(fd, libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, 1)?;
        #[cfg(windows)]
        {
            use windows_sys::Win32::Networking::WinSock::{IPPROTO_IPV6, IPV6_V6ONLY};
            set_option_at(fd, IPPROTO_IPV6, IPV6_V6ONLY, 1)?;
        }
    }
    buffers(fd)
}

/// 创建非阻塞、不可继承的 TCP socket。
#[cfg(unix)]
fn open_tcp(address: SocketAddr) -> io::Result<TcpStream> {
    use std::os::fd::FromRawFd;
    let domain = if address.is_ipv4() {
        libc::AF_INET
    } else {
        libc::AF_INET6
    };
    #[cfg(target_os = "linux")]
    let kind = libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC;
    #[cfg(target_os = "macos")]
    let kind = libc::SOCK_STREAM;
    // SAFETY: 成功后立刻将唯一文件描述符交给 TcpStream。
    let fd = unsafe { libc::socket(domain, kind, libc::IPPROTO_TCP) };
    if fd == -1 {
        return Err(last_error());
    }
    // SAFETY: fd 是刚创建的 TCP 描述符。
    let stream = unsafe { TcpStream::from_raw_fd(fd) };
    #[cfg(target_os = "macos")]
    {
        // SAFETY: 调用期间描述符存活，常量指定整数标志。
        if unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } == -1 {
            return Err(last_error());
        }
        set_option(fd, libc::SO_NOSIGPIPE, 1)?;
        stream.set_nonblocking(true)?;
    }
    Ok(stream)
}

/// 创建非阻塞、不可继承的 TCP socket。
#[cfg(windows)]
fn open_tcp(address: SocketAddr) -> io::Result<TcpStream> {
    use std::os::windows::io::FromRawSocket;
    use std::sync::OnceLock;
    use windows_sys::Win32::Networking::WinSock::*;

    /// 作进程级 Winsock 初始化并复用结果。
    static WINSOCK: OnceLock<i32> = OnceLock::new();
    let code = *WINSOCK.get_or_init(|| {
        let mut data = std::mem::MaybeUninit::<WSADATA>::uninit();
        // SAFETY: data 指向 Winsock 所需的可写 WSADATA；进程保留这份初始化引用。
        unsafe { WSAStartup(0x0202, data.as_mut_ptr()) }
    });
    if code != 0 {
        return Err(io::Error::from_raw_os_error(code));
    }
    let domain = i32::from(if address.is_ipv4() { AF_INET } else { AF_INET6 });
    // SAFETY: 参数指明 TCP；协议描述为空时 Winsock 选用系统提供者。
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
    // SAFETY: socket 是刚创建的 TCP 套接字，移交唯一所有权。
    let stream = unsafe { TcpStream::from_raw_socket(socket as _) };
    stream.set_nonblocking(true)?;
    Ok(stream)
}

/// 在活动套接字上设置单个整数套接字选项。
#[cfg(unix)]
fn set_option(fd: Socket, name: i32, value: i32) -> io::Result<()> {
    set_option_at(fd, libc::SOL_SOCKET, name, value)
}

/// 在活动套接字上设置指定协议层的选项。
#[cfg(unix)]
fn set_option_at(fd: Socket, level: i32, name: i32, value: i32) -> io::Result<()> {
    // SAFETY: 调用期间 fd 存活，value 是指定大小的整数选项。
    let result = unsafe {
        libc::setsockopt(
            fd,
            level,
            name,
            (&raw const value).cast(),
            size_of::<i32>() as _,
        )
    };
    if result < 0 {
        Err(last_error())
    } else {
        Ok(())
    }
}

/// 在活动套接字上设置单个整数套接字选项。
#[cfg(windows)]
fn set_option(fd: Socket, name: i32, value: i32) -> io::Result<()> {
    set_option_at(
        fd,
        windows_sys::Win32::Networking::WinSock::SOL_SOCKET,
        name,
        value,
    )
}

/// 在活动套接字上设置指定协议层的选项。
#[cfg(windows)]
fn set_option_at(fd: Socket, level: i32, name: i32, value: i32) -> io::Result<()> {
    use windows_sys::Win32::Networking::WinSock::setsockopt;
    // SAFETY: 调用期间 fd 存活，value 是指定大小的整数选项。
    let result = unsafe {
        setsockopt(
            fd as _,
            level,
            name,
            (&raw const value).cast(),
            size_of::<i32>() as _,
        )
    };
    if result < 0 {
        Err(last_error())
    } else {
        Ok(())
    }
}

/// 在启用传输前设置双向 socket 缓冲。
fn buffers(fd: Socket) -> io::Result<()> {
    #[cfg(unix)]
    use libc::{SO_RCVBUF, SO_SNDBUF};
    #[cfg(windows)]
    use windows_sys::Win32::Networking::WinSock::{SO_RCVBUF, SO_SNDBUF};

    set_option(fd, SO_RCVBUF, BUFFER_BYTES)?;
    set_option(fd, SO_SNDBUF, BUFFER_BYTES)
}

/// 保留 getsockopt 的两个方向，避免求和后丢失失败证据。
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(super) struct BufferBytes {
    pub(super) rcvbuf: usize,
    pub(super) sndbuf: usize,
}

#[cfg(test)]
#[cfg(unix)]
pub(super) fn buffer_bytes(socket: &impl std::os::fd::AsRawFd) -> io::Result<BufferBytes> {
    buffer_options(raw_socket(socket))
}

#[cfg(test)]
#[cfg(windows)]
pub(super) fn buffer_bytes(
    socket: &impl std::os::windows::io::AsRawSocket,
) -> io::Result<BufferBytes> {
    buffer_options(raw_socket(socket))
}

/// 回读同一个存活描述符的双向缓冲。
#[cfg(test)]
fn buffer_options(fd: Socket) -> io::Result<BufferBytes> {
    #[cfg(unix)]
    use libc::{SO_RCVBUF, SO_SNDBUF, SOL_SOCKET, getsockopt};
    #[cfg(windows)]
    use windows_sys::Win32::Networking::WinSock::{SO_RCVBUF, SO_SNDBUF, SOL_SOCKET, getsockopt};

    let mut values = [0usize; 2];
    for (index, name) in [SO_RCVBUF, SO_SNDBUF].into_iter().enumerate() {
        let mut value = 0_i32;
        let mut size = size_of::<i32>() as _;
        // SAFETY: 套接字在调用期间存活，value 和 size 提供可写的选项输出。
        let result = unsafe {
            getsockopt(
                fd as _,
                SOL_SOCKET,
                name,
                (&raw mut value).cast(),
                &mut size,
            )
        };
        if result < 0 {
            return Err(last_error());
        }
        values[index] = value as usize;
    }
    Ok(BufferBytes {
        rcvbuf: values[0],
        sndbuf: values[1],
    })
}

/// 把已批准的数值地址交给非阻塞 connect。
fn start_connect(fd: Socket, address: SocketAddr) -> io::Result<()> {
    #[cfg(unix)]
    let operation = libc::connect;
    #[cfg(windows)]
    let operation = windows_sys::Win32::Networking::WinSock::connect;
    address_call(fd, address, operation)
}

/// 把已批准的数值地址交给显式 bind。
fn bind(fd: Socket, address: SocketAddr) -> io::Result<()> {
    #[cfg(unix)]
    let operation = libc::bind;
    #[cfg(windows)]
    let operation = windows_sys::Win32::Networking::WinSock::bind;
    address_call(fd, address, operation)
}

/// 按对应的宿主地址族构建原生数值地址。
#[cfg(unix)]
fn address_call(
    fd: Socket,
    address: SocketAddr,
    operation: unsafe extern "C" fn(Socket, *const libc::sockaddr, libc::socklen_t) -> i32,
) -> io::Result<()> {
    let result = match address {
        SocketAddr::V4(address) => {
            // SAFETY: 全零初始化包含平台特有的保留字段。
            let mut raw: libc::sockaddr_in = unsafe { std::mem::zeroed() };
            raw.sin_family = libc::AF_INET as _;
            raw.sin_port = address.port().to_be();
            raw.sin_addr.s_addr = u32::from_ne_bytes(address.ip().octets());
            #[cfg(target_os = "macos")]
            {
                raw.sin_len = size_of::<libc::sockaddr_in>() as u8;
            }
            // SAFETY: raw 为与长度一致的 IPv4 地址，fd 在调用期间存活。
            unsafe {
                operation(
                    fd,
                    (&raw const raw).cast(),
                    size_of::<libc::sockaddr_in>() as _,
                )
            }
        }
        SocketAddr::V6(address) => {
            // SAFETY: 全零初始化包含平台特有的保留字段。
            let mut raw: libc::sockaddr_in6 = unsafe { std::mem::zeroed() };
            raw.sin6_family = libc::AF_INET6 as _;
            raw.sin6_port = address.port().to_be();
            raw.sin6_addr.s6_addr = address.ip().octets();
            #[cfg(target_os = "macos")]
            {
                raw.sin6_len = size_of::<libc::sockaddr_in6>() as u8;
            }
            // SAFETY: raw 为与长度一致的 IPv6 地址，fd 在调用期间存活。
            unsafe {
                operation(
                    fd,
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

/// 按对应的宿主地址族构建原生数值地址。
#[cfg(windows)]
fn address_call(
    fd: Socket,
    address: SocketAddr,
    operation: unsafe extern "system" fn(
        windows_sys::Win32::Networking::WinSock::SOCKET,
        *const windows_sys::Win32::Networking::WinSock::SOCKADDR,
        i32,
    ) -> i32,
) -> io::Result<()> {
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
            // SAFETY: raw 为与长度一致的 IPv4 地址，fd 在调用期间存活。
            unsafe {
                operation(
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
            // SAFETY: raw 为与长度一致的 IPv6 地址，fd 在调用期间存活。
            unsafe {
                operation(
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

/// 识别宿主尚未完成的非阻塞建连。
#[cfg(unix)]
fn connect_pending(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::EINPROGRESS | libc::EINTR | libc::EALREADY)
    )
}

/// 识别宿主尚未完成的非阻塞建连。
#[cfg(windows)]
fn connect_pending(error: &io::Error) -> bool {
    use windows_sys::Win32::Networking::WinSock::{WSAEALREADY, WSAEINPROGRESS, WSAEWOULDBLOCK};
    matches!(
        error.raw_os_error(),
        Some(WSAEINPROGRESS | WSAEWOULDBLOCK | WSAEALREADY)
    )
}
