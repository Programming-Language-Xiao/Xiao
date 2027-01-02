//! Static SQLite component for the Xiao VM and native runtime.
#![cfg(feature = "db-sqlite")]

/// Native entry points that share the VM request context implementation.
mod abi;
/// SQLite connection hardening, statement execution and result materialization.
mod backend;
/// File and journal path preflight before opening a local database.
mod path;
/// Named pool entry points for Rust hosts.
mod pool;
/// Request ownership of database resources and typed intrinsic dispatch.
mod resources;
#[cfg(test)]
/// SQLite VFS forwarding tests with deterministic file, allocation and deletion failures.
mod test_vfs;
#[cfg(test)]
/// Serialize tests that share the process-wide database ledger and SQLite heap counters.
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[cfg(test)]
/// Behavior checks for SQLite operations and the native result-slot contract.
mod tests;

use std::any::Any;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::Instant;

use xiao_intrinsics::{Capability, SqliteOperation as Op, ValueType};
use xiao_runtime::component_support::{ComponentHandle, ObjectPayload, values::Result};
use xiao_runtime::{
    ObjectLayout, RuntimeCancellation, RuntimeError, RuntimeResult, RuntimeTypeTag as Tag,
    RuntimeValue as V,
};
/// Shared accounting identity and process host for Rust embedders.
pub use xiao_runtime_db::{DbHost, DbRequest};
use xiao_runtime_db::{Error, Timeout, write_outcome};

use backend::Budget;
/// SQLite named pools and same-request proxies for embedders.
pub use pool::{SqlitePool, SqlitePoolProxy};
use resources::Resources;
/// Runtime failure type used to distinguish database errors from host interruptions.
pub use xiao_runtime::component_support::values::Failure;

/// The registry, not a value slot, owns the connections. Dropping the request
/// destroys them even when an external ABI caller retains a stale handle.
#[derive(Clone)]
pub struct SqliteContext(Rc<RefCell<Resources>>);

impl Default for SqliteContext {
    /// Compatibility constructor for Rust callers that already scope the call mask.
    fn default() -> Self {
        Self::with_grant(xiao_intrinsics::KNOWN_CAPABILITY_MASK).expect("valid SQLite host grant")
    }
}

/// Runtime handle payload holding a resource key and a weak reference to its request owner.
struct Slot {
    owner: Weak<RefCell<Resources>>,
    tag: Tag,
    key: u64,
    file: bool,
}

impl ObjectPayload for Slot {
    /// Identify the SQLite resource type stored in this handle.
    fn type_tag(&self) -> Tag {
        self.tag
    }
    /// Report the runtime layout for this handle payload and its resource tag.
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.tag)
    }
    /// Expose the payload for checked immutable downcasting by the runtime.
    fn as_any(&self) -> &dyn Any {
        self
    }
    /// Expose the payload for checked mutable downcasting by the runtime.
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    /// Close the matching registry resource while its request owner still exists.
    fn on_drop(&mut self) -> RuntimeResult<()> {
        if let Some(owner) = self.owner.upgrade() {
            owner
                .try_borrow_mut()
                .map_err(|_| Error::State)?
                .close(self.tag, self.key)?;
        }
        Ok(())
    }
}

/// Validate the argument type and identify any SQLite handle that needs an ownership check.
fn handle(value: &V, expected: ValueType) -> RuntimeResult<Option<(&ComponentHandle, Tag)>> {
    Ok(Some(match (value, expected) {
        (V::SqliteConn(h), ValueType::SqliteConn) => (h, Tag::SqliteConn),
        (V::SqliteTx(h), ValueType::SqliteTx) => (h, Tag::SqliteTx),
        (V::SqliteStmt(h), ValueType::SqliteStmt) => (h, Tag::SqliteStmt),
        (V::SqliteResult(h), ValueType::SqliteResult) => (h, Tag::SqliteResult),
        (V::Str(_), ValueType::Str)
        | (V::Int(_), ValueType::Int)
        | (V::Bool(_), ValueType::Bool)
        | (V::Float(_), ValueType::Float)
        | (V::Array(_), ValueType::IntArray) => return Ok(None),
        _ => return Err(RuntimeError::type_mismatch("SQLite", "argument")),
    }))
}

/// Extract the integer from an argument already checked against the intrinsic signature.
fn int(value: &V) -> i64 {
    let V::Int(i) = value else {
        unreachable!("validated integer")
    };
    *i
}

impl SqliteContext {
    /// Use a host request shared by this thread and any same-request pool attachments.
    pub fn for_request(request: DbRequest) -> Self {
        Self(Rc::new(RefCell::new(Resources::new(request))))
    }

    /// Capture the host ceiling for a new controlled SQLite request.
    pub fn with_grant(granted: u64) -> RuntimeResult<Self> {
        Ok(Self::for_request(DbHost::global().request(granted)?))
    }

    /// Obtain the immutable request identity without borrowing through backend work.
    fn request(&self) -> RuntimeResult<DbRequest> {
        Ok(self
            .0
            .try_borrow()
            .map_err(|_| Error::State)?
            .request
            .clone())
    }

    /// Reserve an output handle before the backend operation can have visible effects.
    fn output_handle(&self, tag: Tag, file: bool) -> RuntimeResult<(u64, V)> {
        let key = self
            .0
            .try_borrow_mut()
            .map_err(|_| Error::State)?
            .next_key()?;
        let handle = ComponentHandle::try_new(Slot {
            owner: Rc::downgrade(&self.0),
            tag,
            key,
            file: file && tag != Tag::SqliteResult,
        })?;
        let value = match tag {
            Tag::SqliteConn => V::SqliteConn(handle),
            Tag::SqliteTx => V::SqliteTx(handle),
            Tag::SqliteStmt => V::SqliteStmt(handle),
            Tag::SqliteResult => V::SqliteResult(handle),
            _ => unreachable!(),
        };
        Ok((key, value))
    }

    /// Common VM and C ABI path. Root and task interrupts retain their original channel.
    pub fn execute<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> Result<V, C> {
        self.execute_with_output(op, args, mask, root, cancel, checkpoint, || Ok(()), false)
    }

    #[allow(clippy::too_many_arguments)]
    /// Authorize and validate the invocation, then reserve its output before dispatching SQLite work.
    fn execute_with_output<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
        mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
        reserve: impl FnOnce() -> RuntimeResult<()>,
        pool_return: bool,
    ) -> Result<V, C> {
        let start = Instant::now();
        let params = op.parameters();
        if args.len() != params.len() {
            return Err(RuntimeError::type_mismatch("SQLite", "arguments").into());
        }
        let (mut key, mut file) = (0, false);
        for (value, &(_, ty)) in args.iter().zip(params) {
            if let Some((handle, tag)) = handle(value, ty)? {
                let (owner, id, origin) = handle
                    .with_payload(tag, |slot: &Slot| (slot.owner.clone(), slot.key, slot.file))?;
                if !owner.ptr_eq(&Rc::downgrade(&self.0)) {
                    return Err(RuntimeError::resource_closed().into());
                }
                key = id;
                file = origin;
            }
        }
        let request = self.request()?;
        let mut granted = request
            .authorize(mask, Capability::Database)
            .map_err(RuntimeError::from)?;
        if let (Op::Connect, V::Str(path)) = (op, args[0]) {
            file = path.with_str(|p| p != ":memory:")?;
        }
        if file {
            granted = request
                .authorize(mask, Capability::DatabaseAndFilesystem)
                .map_err(RuntimeError::from)?;
        }
        checkpoint().map_err(Failure::Interrupted)?;
        backend::check_control(root, cancel.as_ref())?;
        let cleanup = matches!(
            op,
            Op::Close | Op::TxClose | Op::StmtClose | Op::ResultClose
        );
        let timeout = match op {
            Op::Connect | Op::OpenMemory => Timeout::Connect,
            Op::Ping => Timeout::Ping,
            Op::Close | Op::TxClose | Op::StmtClose | Op::ResultClose => Timeout::Cleanup,
            _ => Timeout::Operation,
        };
        let ms = params
            .last()
            .filter(|p| p.0 == "ms")
            .map(|_| int(args[args.len() - 1]));
        let local = start + timeout.duration(ms, None).map_err(RuntimeError::from)?;
        let budget = Budget {
            deadline: root.map_or(local, |r| r.min(local)),
            root,
            cancel,
            lease: None,
        };
        budget.check()?;
        reserve()?;
        // Reserve handles before an operation can make a durable change. Keys are
        // never recycled, including after close or a failed publication.
        let tag = match op {
            Op::Connect | Op::OpenMemory => Some(Tag::SqliteConn),
            Op::Begin => Some(Tag::SqliteTx),
            Op::Prepare | Op::TxPrepare => Some(Tag::SqliteStmt),
            Op::Query | Op::Exec => Some(Tag::SqliteResult),
            _ => None,
        };
        let output = tag.map(|tag| self.output_handle(tag, file)).transpose()?;
        let output_key = output.as_ref().map_or(0, |(key, _)| *key);
        let result = self
            .0
            .try_borrow_mut()
            .map_err(|_| RuntimeError::from(Error::State))?
            .dispatch(op, args, key, output_key, &budget, granted, pool_return);
        if let Err(interrupted) = checkpoint() {
            if outcome_can_be_unknown(op) {
                self.0
                    .try_borrow_mut()
                    .map_err(|_| RuntimeError::from(Error::State))?
                    .evict_operation(op, key);
            }
            return Err(Failure::Interrupted(interrupted));
        }
        if let Err(mut control) = budget.check_control() {
            if outcome_can_be_unknown(op) {
                self.0
                    .try_borrow_mut()
                    .map_err(|_| RuntimeError::from(Error::State))?
                    .evict_operation(op, key);
            }
            match &result {
                Err(error) if error.code() == Error::OutcomeUnknown.code() => {
                    control.push_suppressed(error.clone());
                }
                Ok(_) if outcome_can_be_unknown(op) => {
                    control.push_suppressed(RuntimeError::from(Error::OutcomeUnknown));
                }
                _ => {}
            }
            return Err(control.into());
        }
        if !result.as_ref().is_err_and(|error| {
            error.code() == Error::OutcomeUnknown.code()
                || error.code() == Error::CloseTimeout.code()
        }) {
            if let Err(error) = budget.check() {
                if outcome_can_be_unknown(op) {
                    self.0
                        .try_borrow_mut()
                        .map_err(|_| RuntimeError::from(Error::State))?
                        .evict_operation(op, key);
                    let mut unknown =
                        RuntimeError::from(write_outcome(true, false, Error::Timeout));
                    unknown.push_suppressed(error);
                    return Err(unknown.into());
                }
                return Err(if cleanup && error.code() == Error::Timeout.code() {
                    Error::CloseTimeout.into()
                } else {
                    error.into()
                });
            }
        }
        let result = result?;
        Ok(output.map_or(result, |(_, output)| output))
    }
}

/// Writes and commits can have durable effects before a root control check observes cancellation.
fn outcome_can_be_unknown(op: Op) -> bool {
    matches!(op, Op::Exec | Op::Commit)
}
