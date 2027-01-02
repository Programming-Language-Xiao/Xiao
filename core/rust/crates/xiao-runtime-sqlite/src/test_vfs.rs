//! Test-only SQLite VFS forwarding real storage calls through one-shot failures.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::path::Path;
use std::ptr;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, ffi};

/// SQLite driver I/O fault injected into an actual VFS call.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Failure {
    ShortRead,
    Write,
    Delete,
}

thread_local! {
    /// Only connections opened in a test scope opt into the forwarding VFS.
    static SELECTED: Cell<bool> = const { Cell::new(false) };
    /// One-shot failure belongs to the thread driving the synchronous test operation.
    static ACTIVE: Cell<Option<Failure>> = const { Cell::new(None) };
    /// Expose whether the underlying SQLite file reached the requested fault boundary.
    static FIRED: Cell<bool> = const { Cell::new(false) };
    /// Hold the next main database read to exercise a VFS call that has yet to return.
    static PAUSE_READ: RefCell<Option<(Sender<()>, Receiver<()>)>> = const { RefCell::new(None) };
}

/// Original SQLite file methods, retained flags and owned forwarding methods.
struct OpenFile {
    original: usize,
    _methods: Box<ffi::sqlite3_io_methods>,
    flags: c_int,
}

/// Keep each file's original VFS methods alive until the original xClose completes.
static OPEN_FILES: LazyLock<Mutex<HashMap<usize, OpenFile>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Registered name for the test-only forwarding VFS.
const NAME: &CStr = c"xiao-sqlite-evidence";

/// Register the process-lifetime forwarding VFS once without changing the default VFS.
fn original_vfs() -> *mut ffi::sqlite3_vfs {
    /// Original process default file system.
    static VFS: OnceLock<usize> = OnceLock::new();
    // SAFETY: SQLite owns the default VFS. This separate registration retains a
    // heap-allocated copy for the lifetime of the test process.
    *VFS.get_or_init(|| unsafe {
        let original = ffi::sqlite3_vfs_find(ptr::null());
        assert!(!original.is_null());
        let mut wrapped = *original;
        wrapped.pNext = ptr::null_mut();
        wrapped.zName = NAME.as_ptr();
        wrapped.xOpen = Some(open);
        wrapped.xDelete = Some(delete);
        let wrapped = Box::into_raw(Box::new(wrapped));
        assert_eq!(ffi::sqlite3_vfs_register(wrapped, 0), ffi::SQLITE_OK);
        original as usize
    }) as *mut ffi::sqlite3_vfs
}

/// Select the test VFS during an open without changing policy for other connections.
pub(super) fn with_vfs<T>(operation: impl FnOnce() -> T) -> T {
    assert!(!SELECTED.replace(true));
    /// Return the test thread to the system VFS even after an unwinding callback.
    struct Restore;
    impl Drop for Restore {
        /// Clear the test-only open policy for the remaining connection calls.
        fn drop(&mut self) {
            SELECTED.set(false);
        }
    }
    let _restore = Restore;
    operation()
}

/// Open a regular connection unless the test explicitly selected the forwarding VFS.
pub(super) fn open_connection(path: &Path, flags: OpenFlags) -> rusqlite::Result<Connection> {
    if SELECTED.get() {
        original_vfs();
        Connection::open_with_flags_and_vfs(path, flags, NAME)
    } else {
        Connection::open_with_flags(path, flags)
    }
}

/// Pause the next 20-byte read at the main-database header.
pub(super) fn pause_next_main_read(entered: Sender<()>, resume: Receiver<()>) {
    PAUSE_READ.replace(Some((entered, resume)));
}

/// Run a synchronous operation with one selected failure and report whether SQLite invoked it.
pub(super) fn inject<T>(failure: Failure, operation: impl FnOnce() -> T) -> (T, bool) {
    let previous = ACTIVE.with(|active| active.replace(Some(failure)));
    assert!(previous.is_none(), "nested SQLite I/O failure injection");
    /// Retire a pending one-shot fault if the operation unwinds during cleanup.
    struct ClearFailure;
    impl Drop for ClearFailure {
        /// Clear the thread-local fault when the injected operation exits.
        fn drop(&mut self) {
            ACTIVE.with(|active| active.set(None));
        }
    }
    let clear = ClearFailure;
    FIRED.with(|fired| fired.set(false));
    let result = operation();
    let fired = FIRED.with(Cell::get);
    drop(clear);
    (result, fired)
}

/// Claim the pending matching fault once before returning an SQLite I/O error.
fn trip(failure: Failure) -> bool {
    ACTIVE.with(|active| {
        if active.get() == Some(failure) {
            active.set(None);
            FIRED.with(|fired| fired.set(true));
            true
        } else {
            false
        }
    })
}

/// Call the default VFS open implementation, then wrap this file's method table.
unsafe extern "C" fn open(
    _: *mut ffi::sqlite3_vfs,
    name: ffi::sqlite3_filename,
    file: *mut ffi::sqlite3_file,
    flags: c_int,
    out_flags: *mut c_int,
) -> c_int {
    let original_vfs = original_vfs();
    let Some(open) = (unsafe { (*original_vfs).xOpen }) else {
        return ffi::SQLITE_IOERR;
    };
    // SAFETY: the outer SQLite call provides its usual live filename, file storage and flags.
    let code = unsafe { open(original_vfs, name, file, flags, out_flags) };
    if code != ffi::SQLITE_OK || file.is_null() {
        return code;
    }
    let methods = unsafe { (*file).pMethods };
    if methods.is_null() {
        return ffi::SQLITE_IOERR;
    }
    let mut wrapped = Box::new(unsafe { *methods });
    let original = methods as usize;
    wrapped.xClose = Some(close);
    wrapped.xRead = Some(read);
    wrapped.xWrite = Some(write);
    let address = file as usize;
    let pointer = (&*wrapped) as *const ffi::sqlite3_io_methods;
    OPEN_FILES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(
            address,
            OpenFile {
                original,
                _methods: wrapped,
                flags,
            },
        );
    unsafe { (*file).pMethods = pointer };
    ffi::SQLITE_OK
}

/// Fail the one matching main-database short read.
unsafe extern "C" fn read(
    file: *mut ffi::sqlite3_file,
    output: *mut c_void,
    amount: c_int,
    offset: ffi::sqlite3_int64,
) -> c_int {
    if offset == 0 && amount == 20 && opened_as(file, ffi::SQLITE_OPEN_MAIN_DB) {
        if let Some((entered, resume)) = PAUSE_READ.take() {
            let _ = entered.send(());
            if resume.recv_timeout(Duration::from_secs(5)).is_err() {
                return ffi::SQLITE_IOERR_READ;
            }
        }
        if trip(Failure::ShortRead) {
            // SAFETY: xRead gets a writable buffer for exactly `amount` bytes.
            unsafe { ptr::write_bytes(output.cast::<u8>(), 0, amount as usize) };
            return ffi::SQLITE_IOERR_SHORT_READ;
        }
    }
    let Some(read) = original(file).and_then(|methods| unsafe { (*methods).xRead }) else {
        return ffi::SQLITE_IOERR_READ;
    };
    unsafe { read(file, output, amount, offset) }
}

/// Fail one write to the journal or main database and retain normal rollback behavior afterwards.
unsafe extern "C" fn write(
    file: *mut ffi::sqlite3_file,
    input: *const c_void,
    amount: c_int,
    offset: ffi::sqlite3_int64,
) -> c_int {
    if opened_as(file, ffi::SQLITE_OPEN_MAIN_JOURNAL) && trip(Failure::Write) {
        return ffi::SQLITE_IOERR_WRITE;
    }
    let Some(write) = original(file).and_then(|methods| unsafe { (*methods).xWrite }) else {
        return ffi::SQLITE_IOERR_WRITE;
    };
    unsafe { write(file, input, amount, offset) }
}

/// Forward close to the original handle before releasing its copied method table.
unsafe extern "C" fn close(file: *mut ffi::sqlite3_file) -> c_int {
    let methods = original(file);
    let result = methods
        .and_then(|methods| unsafe { (*methods).xClose })
        .map_or(ffi::SQLITE_IOERR_CLOSE, |close| unsafe { close(file) });
    OPEN_FILES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(&(file as usize));
    result
}

/// Look up the original method table while SQLite's file remains registered.
fn original(file: *mut ffi::sqlite3_file) -> Option<*const ffi::sqlite3_io_methods> {
    OPEN_FILES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&(file as usize))
        .map(|open| open.original as *const ffi::sqlite3_io_methods)
}

/// Check the file's type supplied by SQLite during xOpen.
fn opened_as(file: *mut ffi::sqlite3_file, flags: c_int) -> bool {
    OPEN_FILES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&(file as usize))
        .is_some_and(|open| open.flags & flags != 0)
}

/// Fail deletion of the real rollback journal while leaving ordinary VFS deletes untouched.
unsafe extern "C" fn delete(
    _: *mut ffi::sqlite3_vfs,
    name: *const c_char,
    sync_dir: c_int,
) -> c_int {
    // SAFETY: SQLite supplies the complete NUL-terminated path during xDelete.
    if !name.is_null()
        && unsafe { CStr::from_ptr(name) }
            .to_bytes()
            .ends_with(b"-journal")
        && trip(Failure::Delete)
    {
        return ffi::SQLITE_IOERR_DELETE;
    }
    let original_vfs = original_vfs();
    let Some(delete) = (unsafe { (*original_vfs).xDelete }) else {
        return ffi::SQLITE_IOERR_DELETE;
    };
    unsafe { delete(original_vfs, name, sync_dir) }
}
