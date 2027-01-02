//! Native input validation and failure-atomic output replacement.
use super::*;
use xiao_intrinsics::{PostgresOperation as Op, ValueType as Ty, validate_capability_mask};
use xiao_runtime::{
    RuntimeTypeTag as Tag, RuntimeValue as V,
    component_support::native::{self, OutputBox, invalid_slot, status_from_error, write_value},
};
use xiao_runtime_abi::{XiaoAbiStatus, XiaoValue as X, XiaoValueTag as T};

/// Map intrinsic parameter types to the tags expected in PostgreSQL C ABI slots.
fn kind(ty: Ty) -> T {
    match ty {
        Ty::Bool => T::Bool,
        Ty::Int => T::Int,
        Ty::Float => T::Float,
        Ty::Str => T::Str,
        Ty::IntArray => T::Array,
        Ty::PostgresConn => T::PostgresConn,
        Ty::PostgresStmt => T::PostgresStmt,
        Ty::PostgresTx => T::PostgresTx,
        Ty::PostgresResult => T::PostgresResult,
        _ => unreachable!(),
    }
}

/// Validate borrowed inputs and dispatch through the current native request before publishing the output.
unsafe fn execute<const N: usize>(
    op: Op,
    inputs: [*const X; N],
    out: *mut X,
    mask: u64,
) -> std::result::Result<(), i32> {
    if inputs.iter().any(|v| v.is_null() || !v.is_aligned()) {
        return Err(invalid_slot(XiaoAbiStatus::Null.code()));
    }
    if validate_capability_mask(mask).is_err()
        || inputs
            .iter()
            .any(|v| v.addr().abs_diff(out.addr()) < size_of::<X>())
    {
        return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
    }
    let inputs = inputs.map(|p| unsafe { &*p });
    for (v, (_, ty)) in inputs.iter().zip(op.parameters()) {
        if !v.tag.is_known() {
            return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
        }
        if v.tag != kind(*ty) {
            return Err(status_from_error(&RuntimeError::type_mismatch(
                "PostgreSQL parameter",
                "ABI slot",
            )));
        }
    }
    unsafe { native::validate_output(out, true) }?;
    let mut args: [V; N] = std::array::from_fn(|_| V::None);
    for (a, v) in args.iter_mut().zip(inputs) {
        *a = unsafe {
            match v.tag {
                T::PostgresConn => V::PostgresConn(native::borrow_handle(v, Tag::PostgresConn)?),
                T::PostgresTx => V::PostgresTx(native::borrow_handle(v, Tag::PostgresTx)?),
                T::PostgresStmt => V::PostgresStmt(native::borrow_handle(v, Tag::PostgresStmt)?),
                T::PostgresResult => {
                    V::PostgresResult(native::borrow_handle(v, Tag::PostgresResult)?)
                }
                _ => native::borrow_value(v)?,
            }
        };
    }
    let run = native::Run::current();
    let granted = run.scoped_capabilities(mask);
    if matches!(op, Op::DbPostgresConnect) {
        xiao_runtime_db::authorize(granted, op.capability()).map_err(|e| status_from_error(&e))?;
    }
    let request = run
        .shared_request(|| {
            Ok(xiao_runtime_db::DbHost::global()
                .request(run.scoped_capabilities(xiao_intrinsics::KNOWN_CAPABILITY_MASK))?)
        })
        .map_err(|error| status_from_error(&error))?;
    let context = native::request_context(
        || PgContext::native_with_request((*request).clone()),
        |_| Ok(()),
    );
    let mut owned = None;
    let result = context
        .execute_with_output(
            op,
            &args.each_ref(),
            granted,
            || run.checkpoint(),
            || {
                owned = Some(OutputBox::try_new("PostgreSQL output")?);
                Ok(())
            },
            |cause| run.suppress_on_interruption(cause),
        )
        .map_err(|e| match e {
            Failure::Runtime(e) => status_from_error(&e),
            Failure::Interrupted(code) => code,
        })?;
    let owned = owned.expect("reserved before dispatch");
    let value = match result {
        V::None => X::none(),
        V::Bool(v) => X::bool(v),
        V::Int(v) => X::int(v),
        V::Float(v) => X::float(v),
        V::Str(h) => owned.publish(T::Str, h.into_strong_handle()),
        V::Array(h) => owned.publish(T::Array, h.into_strong_handle()),
        V::PostgresConn(h) => owned.publish(T::PostgresConn, h.into_strong_handle()),
        V::PostgresTx(h) => owned.publish(T::PostgresTx, h.into_strong_handle()),
        V::PostgresStmt(h) => owned.publish(T::PostgresStmt, h.into_strong_handle()),
        V::PostgresResult(h) => owned.publish(T::PostgresResult, h.into_strong_handle()),
        _ => unreachable!(),
    };
    unsafe { write_value(out, value) }
}

macro_rules! postgres_abi {
    ($($symbol:ident => $operation:ident($($arg:ident),*);)+) => {$(
        /// # Safety
        /// Borrowed inputs and distinct initialized output must be valid for this thread.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $symbol($($arg:*const super::X,)* out:*mut super::X, mask:u64)->i32 {
            super::native::guarded(||unsafe{super::execute(super::Op::$operation,[$($arg),*],out,mask)})
        }
    )+};
}
#[path = "exports.rs"]
/// Exported C symbols that delegate to the common PostgreSQL ABI dispatcher.
pub(crate) mod exports;
