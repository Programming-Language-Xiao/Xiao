//! Static SQLite component for the Xiao VM and native runtime.
#![cfg(feature = "db-sqlite")]

mod abi;
mod backend;
mod path;
mod resources;
#[cfg(test)]
mod tests;

use std::any::Any;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use xiao_intrinsics::{Capability, SqliteOperation as Op, ValueType};
use xiao_runtime::component_support::{ComponentHandle, ObjectPayload, values::Result};
use xiao_runtime::{
    ObjectLayout, RuntimeCancellation, RuntimeError, RuntimeResult, RuntimeTypeTag as Tag,
    RuntimeValue as V,
};
use xiao_runtime_db::{Error, authorize};

use backend::Budget;
use resources::Resources;
pub use xiao_runtime::component_support::values::Failure;

/// The registry, not a value slot, owns the connections. Dropping the request
/// destroys them even when an external ABI caller retains a stale handle.
#[derive(Clone, Default)]
pub struct SqliteContext(Rc<RefCell<Resources>>);

struct Slot {
    owner: Weak<RefCell<Resources>>,
    tag: Tag,
    key: u64,
    file: bool,
}

impl ObjectPayload for Slot {
    fn type_tag(&self) -> Tag {
        self.tag
    }
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.tag)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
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

fn int(value: &V) -> i64 {
    let V::Int(i) = value else {
        unreachable!("validated integer")
    };
    *i
}

fn text(value: &V, limit: usize) -> RuntimeResult<String> {
    let V::Str(s) = value else {
        unreachable!("validated string")
    };
    s.with_str(|s| {
        if s.len() > limit {
            Err(Error::Limit.into())
        } else {
            Ok(s.to_owned())
        }
    })?
}

impl SqliteContext {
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
        self.execute_with_output(op, args, mask, root, cancel, checkpoint, || Ok(()))
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_with_output<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
        mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
        reserve: impl FnOnce() -> RuntimeResult<()>,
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
        authorize(mask, Capability::Database)?;
        if let (Op::Connect, V::Str(path)) = (op, args[0]) {
            file = path.with_str(|p| p != ":memory:")?;
        }
        if file {
            authorize(mask, Capability::Filesystem)?;
        }
        checkpoint().map_err(Failure::Interrupted)?;
        let max = match op {
            Op::Connect | Op::OpenMemory => 10_000,
            Op::Close | Op::TxClose | Op::StmtClose => 2_000,
            _ => 30_000,
        };
        let ms = if params.last().is_some_and(|p| p.0 == "ms") {
            int(args[args.len() - 1])
        } else {
            max
        };
        if !(1..=max).contains(&ms) {
            return Err(RuntimeError::from(Error::Invalid).into());
        }
        let local = start + Duration::from_millis(ms as u64);
        let budget = Budget {
            deadline: root.map_or(local, |r| r.min(local)),
            cancel,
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
        let mut output_key = 0;
        let output = if let Some(tag) = tag {
            output_key = self
                .0
                .try_borrow_mut()
                .map_err(|_| RuntimeError::from(Error::State))?
                .next_key()?;
            let h = ComponentHandle::try_new(Slot {
                owner: Rc::downgrade(&self.0),
                tag,
                key: output_key,
                file: file && tag != Tag::SqliteResult,
            })?;
            Some(match tag {
                Tag::SqliteConn => V::SqliteConn(h),
                Tag::SqliteTx => V::SqliteTx(h),
                Tag::SqliteStmt => V::SqliteStmt(h),
                Tag::SqliteResult => V::SqliteResult(h),
                _ => unreachable!(),
            })
        } else {
            None
        };
        let result = self
            .0
            .try_borrow_mut()
            .map_err(|_| RuntimeError::from(Error::State))?
            .dispatch(op, args, key, output_key, &budget);
        checkpoint().map_err(Failure::Interrupted)?;
        budget.check()?;
        let result = result?;
        Ok(output.unwrap_or(result))
    }
}
