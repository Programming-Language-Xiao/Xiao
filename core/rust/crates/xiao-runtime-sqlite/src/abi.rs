//! Borrow inputs and reserve an independent result before visiting the backend.

use super::{ComponentHandle, DbHost, Failure, Op, RuntimeError, SqliteContext, Tag, V, ValueType};
use xiao_runtime::component_support::native::{self, OutputBox, invalid_slot, status_from_error};
use xiao_runtime_abi::{XiaoAbiStatus, XiaoValue, XiaoValueTag as T};

/// Translate intrinsic parameter types to the tags expected in input slots.
fn tag(ty: ValueType) -> T {
    match ty {
        ValueType::Int => T::Int,
        ValueType::Float => T::Float,
        ValueType::Bool => T::Bool,
        ValueType::Str => T::Str,
        ValueType::IntArray => T::Array,
        ValueType::SqliteConn => T::SqliteConn,
        ValueType::SqliteTx => T::SqliteTx,
        ValueType::SqliteStmt => T::SqliteStmt,
        ValueType::SqliteResult => T::SqliteResult,
        _ => unreachable!("SQLite input type"),
    }
}

/// Borrow a typed SQLite handle or delegate scalar and array borrowing to the runtime.
unsafe fn borrow(input: &XiaoValue) -> Result<V, i32> {
    let (kind, wrap): (_, fn(ComponentHandle) -> V) = match input.tag {
        T::SqliteConn => (Tag::SqliteConn, V::SqliteConn),
        T::SqliteTx => (Tag::SqliteTx, V::SqliteTx),
        T::SqliteStmt => (Tag::SqliteStmt, V::SqliteStmt),
        T::SqliteResult => (Tag::SqliteResult, V::SqliteResult),
        _ => return unsafe { native::borrow_value(input) },
    };
    unsafe { native::borrow_handle(input, kind) }.map(wrap)
}

/// Validate disjoint ABI slots, execute in the current request and publish the result on success.
unsafe fn call<const N: usize>(
    op: Op,
    inputs: [*const XiaoValue; N],
    out: *mut XiaoValue,
    mask: u64,
) -> i32 {
    native::guarded(|| {
        if inputs.iter().any(|p| p.is_null() || !p.is_aligned()) {
            return Err(invalid_slot(XiaoAbiStatus::Null.code()));
        }
        if N != op.parameters().len()
            || xiao_intrinsics::validate_capability_mask(mask).is_err()
            || inputs
                .iter()
                .any(|p| p.addr().abs_diff(out.addr()) < size_of::<XiaoValue>())
        {
            return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
        }
        let inputs = inputs.map(|p| unsafe { &*p });
        for (input, &(_, expected)) in inputs.iter().zip(op.parameters()) {
            if !input.tag.is_known() {
                return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
            }
            if input.tag != tag(expected) {
                return Err(status_from_error(&RuntimeError::type_mismatch(
                    "SQLite", "ABI slot",
                )));
            }
        }
        unsafe { native::validate_output(out, true) }?;
        let mut args = std::array::from_fn::<_, N, _>(|_| V::None);
        for (arg, input) in args.iter_mut().zip(inputs) {
            *arg = unsafe { borrow(input) }?;
        }
        let run = native::Run::current();
        let granted = run.scoped_capabilities(mask);
        let request = run
            .shared_request(|| {
                Ok(DbHost::global()
                    .request(run.scoped_capabilities(xiao_intrinsics::KNOWN_CAPABILITY_MASK))?)
            })
            .map_err(|error| status_from_error(&error))?;
        let context = native::request_context(
            || SqliteContext::for_request((*request).clone()),
            |_| Ok(()),
        );
        let mut owned = None;
        let result = context
            .execute_with_output(
                op,
                &args.each_ref(),
                granted,
                run.deadline(),
                native::current_cancellation(),
                || run.checkpoint(),
                || {
                    if matches!(
                        op,
                        Op::Connect
                            | Op::OpenMemory
                            | Op::Prepare
                            | Op::TxPrepare
                            | Op::Begin
                            | Op::Query
                            | Op::Exec
                            | Op::ColumnName
                            | Op::Kind
                            | Op::FetchText
                            | Op::FetchBytes
                    ) {
                        owned = Some(OutputBox::try_new("SQLite result slot")?);
                    }
                    Ok(())
                },
                false,
            )
            .map_err(|e| match e {
                Failure::Runtime(e) => status_from_error(&e),
                Failure::Interrupted(status) => status,
            })?;
        let (tag, handle) = match result {
            V::None => return unsafe { native::write_value(out, XiaoValue::none()) },
            V::Int(i) => return unsafe { native::write_value(out, XiaoValue::int(i)) },
            V::Float(f) => return unsafe { native::write_value(out, XiaoValue::float(f)) },
            V::Bool(b) => return unsafe { native::write_value(out, XiaoValue::bool(b)) },
            V::Str(s) => (T::Str, s.into_strong_handle()),
            V::Array(a) => (T::Array, a.into_strong_handle()),
            V::SqliteConn(h) => (T::SqliteConn, h.into_strong_handle()),
            V::SqliteStmt(h) => (T::SqliteStmt, h.into_strong_handle()),
            V::SqliteTx(h) => (T::SqliteTx, h.into_strong_handle()),
            V::SqliteResult(h) => (T::SqliteResult, h.into_strong_handle()),
            _ => unreachable!("SQLite output type"),
        };
        unsafe { native::write_value(out, owned.expect("reserved result").publish(tag, handle)) }
    })
}

macro_rules! define {
    ($($symbol:ident => $op:ident($($arg:ident),+);)+) => {$(
        /// # Safety
        /// Inputs must be live borrowed values; out must own a distinct initialized slot.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $symbol($($arg: *const XiaoValue,)+ out: *mut XiaoValue, capabilities: u64) -> i32 {
            unsafe { call(Op::$op, [$($arg),+], out, capabilities) }
        }
    )+};
}
xiao_runtime_abi::sqlite_entries!(define);
