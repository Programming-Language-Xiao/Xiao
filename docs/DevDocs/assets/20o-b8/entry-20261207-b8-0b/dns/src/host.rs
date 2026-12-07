use c_ares::Socket;
use std::{io, net::UdpSocket, time::Duration};

#[cfg(unix)]
use libc::{POLLERR, POLLHUP, POLLIN, POLLNVAL, POLLOUT, pollfd as PollFd};
#[cfg(windows)]
use windows_sys::Win32::Networking::WinSock::{
    POLLERR, POLLHUP, POLLIN, POLLNVAL, POLLOUT, WSAPOLLFD as PollFd,
};

pub fn socket_handle(socket: &UdpSocket) -> Socket {
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        socket.as_raw_fd()
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawSocket;
        socket.as_raw_socket() as Socket
    }
}

pub struct Interest {
    pub socket: Socket,
    pub read: bool,
    pub write: bool,
}

pub fn wait(interests: &[Interest], timeout: Duration) -> io::Result<Vec<Interest>> {
    let mut descriptors: Vec<_> = interests
        .iter()
        .map(|interest| PollFd {
            fd: interest.socket as _,
            events: (if interest.read { POLLIN } else { 0 })
                | (if interest.write { POLLOUT } else { 0 }),
            revents: 0,
        })
        .collect();
    let millis = timeout.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as i32;
    // Both APIs borrow the descriptor array for the duration of the wait.
    #[cfg(unix)]
    let result = unsafe { libc::poll(descriptors.as_mut_ptr(), descriptors.len() as _, millis) };
    #[cfg(windows)]
    let result = unsafe {
        use windows_sys::Win32::Networking::WinSock::WSAPoll;
        WSAPoll(descriptors.as_mut_ptr(), descriptors.len() as u32, millis)
    };
    if result < 0 {
        #[cfg(unix)]
        let error = io::Error::last_os_error();
        #[cfg(windows)]
        let error = unsafe {
            use windows_sys::Win32::Networking::WinSock::WSAGetLastError;
            io::Error::from_raw_os_error(WSAGetLastError())
        };
        return Err(error);
    }
    let mut ready = Vec::new();
    for (descriptor, interest) in descriptors.iter().zip(interests) {
        let flags = descriptor.revents;
        if flags & POLLNVAL != 0 {
            return Err(io::Error::other("invalid descriptor in resolver wait"));
        }
        let failed = flags & (POLLERR | POLLHUP) != 0;
        let read = interest.read && (flags & POLLIN != 0 || failed);
        let write = interest.write && (flags & POLLOUT != 0 || failed);
        if read || write {
            ready.push(Interest {
                socket: interest.socket,
                read,
                write,
            });
        }
    }
    Ok(ready)
}

pub fn is_closed(socket: Socket) -> bool {
    #[cfg(unix)]
    {
        // F_GETFD does not touch the network. EBADF proves the number is closed.
        (unsafe { libc::fcntl(socket, libc::F_GETFD) == -1 })
            && io::Error::last_os_error().raw_os_error() == Some(libc::EBADF)
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Networking::WinSock::{
            SO_TYPE, SOL_SOCKET, WSAENOTSOCK, WSAGetLastError, getsockopt,
        };
        let mut value = 0i32;
        let mut size = std::mem::size_of_val(&value) as i32;
        unsafe {
            getsockopt(
                socket as _,
                SOL_SOCKET,
                SO_TYPE,
                (&raw mut value).cast(),
                &mut size,
            ) == -1
                && WSAGetLastError() == WSAENOTSOCK
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Resources {
    pub handles: usize,
    pub threads: usize,
}

#[cfg(target_os = "linux")]
pub fn resources() -> Resources {
    // The fd snapshot includes the same temporary directory fd on each read.
    Resources {
        handles: std::fs::read_dir("/proc/self/fd").unwrap().count(),
        threads: std::fs::read_dir("/proc/self/task").unwrap().count(),
    }
}

#[cfg(target_os = "macos")]
pub fn resources() -> Resources {
    fn count<T: Copy + Default>(flavor: i32) -> usize {
        let mut items = [T::default(); 4096];
        let capacity = std::mem::size_of_val(&items);
        // libproc fills a caller-owned buffer with a count expressed in bytes.
        let size = unsafe {
            libc::proc_pidinfo(
                libc::getpid(),
                flavor,
                0,
                items.as_mut_ptr().cast(),
                capacity as i32,
            )
        };
        assert!(size > 0 && (size as usize) < capacity);
        assert_eq!(size as usize % std::mem::size_of::<T>(), 0);
        size as usize / std::mem::size_of::<T>()
    }
    // PROC_PIDLISTTHREADS (6) returns an array of uint64_t thread IDs.
    Resources {
        handles: count::<[u32; 2]>(libc::PROC_PIDLISTFDS),
        threads: count::<u64>(6),
    }
}

#[cfg(windows)]
pub fn resources() -> Resources {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First,
                Thread32Next,
            },
            Threading::{GetCurrentProcess, GetCurrentProcessId, GetProcessHandleCount},
        },
    };
    // Snapshot traversal includes only threads that belong to this process.
    unsafe {
        let pid = GetCurrentProcessId();
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        let mut entry = THREADENTRY32 {
            dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
            ..std::mem::zeroed()
        };
        let mut ok = Thread32First(snapshot, &mut entry);
        assert_ne!(ok, 0);
        let mut threads = 0;
        while ok != 0 {
            threads += usize::from(entry.th32OwnerProcessID == pid);
            ok = Thread32Next(snapshot, &mut entry);
        }
        assert_ne!(CloseHandle(snapshot), 0);
        let mut handles = 0;
        assert_ne!(GetProcessHandleCount(GetCurrentProcess(), &mut handles), 0);
        Resources {
            handles: handles as usize,
            threads,
        }
    }
}
