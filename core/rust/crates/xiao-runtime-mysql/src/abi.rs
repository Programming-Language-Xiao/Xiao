//! Borrowed C slots, guarded unwind and atomic publication.
use crate::{DbHost, MysqlContext};
use xiao_intrinsics::{
    KNOWN_CAPABILITY_MASK, MysqlOperation as Op, ValueType as Ty, validate_capability_mask,
};
use xiao_runtime::{
    RuntimeError, RuntimeTypeTag as Tag, RuntimeValue as V,
    component_support::{
        native::{
            self, OutputBox, guarded, invalid_slot, status_from_error, validate_output, write_value,
        },
        values::ExecutionFailure,
    },
};
use xiao_runtime_abi::{XiaoAbiStatus, XiaoValue, XiaoValueTag as X};

/// Translate intrinsic parameter types to MySQL ABI value tags.
fn expected(ty: Ty) -> X {
    match ty {
        Ty::Int => X::Int,
        Ty::Bool => X::Bool,
        Ty::Float => X::Float,
        Ty::Str => X::Str,
        Ty::IntArray => X::Array,
        Ty::MysqlConn => X::MysqlConn,
        Ty::MysqlTx => X::MysqlTx,
        Ty::MysqlStmt => X::MysqlStmt,
        Ty::MysqlResult => X::MysqlResult,
        _ => unreachable!(),
    }
}

/// Borrow the component handle or scalar represented by a validated input slot.
unsafe fn borrow(input: &XiaoValue) -> Result<V, i32> {
    unsafe {
        match input.tag {
            X::MysqlConn => native::borrow_handle(input, Tag::MysqlConn).map(V::MysqlConn),
            X::MysqlTx => native::borrow_handle(input, Tag::MysqlTx).map(V::MysqlTx),
            X::MysqlStmt => native::borrow_handle(input, Tag::MysqlStmt).map(V::MysqlStmt),
            X::MysqlResult => native::borrow_handle(input, Tag::MysqlResult).map(V::MysqlResult),
            _ => native::borrow_value(input),
        }
    }
}

/// Validate ABI slots and dispatch the intrinsic within the current host capability scope.
unsafe fn execute<const N: usize>(
    op: Op,
    inputs: [*const XiaoValue; N],
    out: *mut XiaoValue,
    requested: u64,
) -> i32 {
    guarded(|| {
        if inputs.iter().any(|p| p.is_null() || !p.is_aligned()) {
            return Err(invalid_slot(XiaoAbiStatus::Null.code()));
        }
        if validate_capability_mask(requested).is_err()
            || inputs
                .iter()
                .any(|p| p.addr().abs_diff(out.addr()) < size_of::<XiaoValue>())
        {
            return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
        }
        unsafe { validate_output(out, true) }?;
        let inputs = inputs.map(|p| unsafe { &*p });
        for (v, (_, ty)) in inputs.iter().zip(op.parameters()) {
            if !v.tag.is_known() {
                return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
            }
            if v.tag != expected(*ty) {
                return Err(status_from_error(&RuntimeError::type_mismatch(
                    "MySQL argument",
                    "ABI slot",
                )));
            }
        }
        let mut args = std::array::from_fn::<_, N, _>(|_| V::None);
        for (arg, input) in args.iter_mut().zip(inputs) {
            *arg = unsafe { borrow(input) }?;
        }
        let run = native::Run::current();
        let request = run
            .shared_request(|| {
                Ok(DbHost::global().request(run.scoped_capabilities(KNOWN_CAPABILITY_MASK))?)
            })
            .map_err(|error| status_from_error(&error))?;
        let context =
            native::request_context(|| MysqlContext::for_request((*request).clone()), |_| Ok(()));
        let (owned, value) = context
            .execute_with_output(
                op,
                &args.each_ref(),
                run.scoped_capabilities(requested),
                run.deadline(),
                || run.checkpoint(),
                || OutputBox::try_new("MySQL result allocation"),
            )
            .map_err(|e| match e {
                ExecutionFailure::Runtime(error) => status_from_error(&error),
                ExecutionFailure::Interrupted(status) => status,
                ExecutionFailure::InterruptedWithCleanup(status, diagnostic) => {
                    run.suppress_on_interruption(diagnostic);
                    status
                }
                ExecutionFailure::Fatal(_) => {
                    unreachable!("MySQL operations return classified failures")
                }
            })?;
        let value = match value {
            V::None => XiaoValue::none(),
            V::Int(i) => XiaoValue::int(i),
            V::Bool(b) => XiaoValue::bool(b),
            V::Float(f) => XiaoValue::float(f),
            V::Str(s) => owned.publish(X::Str, s.into_strong_handle()),
            V::Array(a) => owned.publish(X::Array, a.into_strong_handle()),
            V::MysqlConn(h) => owned.publish(X::MysqlConn, h.into_strong_handle()),
            V::MysqlTx(h) => owned.publish(X::MysqlTx, h.into_strong_handle()),
            V::MysqlStmt(h) => owned.publish(X::MysqlStmt, h.into_strong_handle()),
            V::MysqlResult(h) => owned.publish(X::MysqlResult, h.into_strong_handle()),
            _ => unreachable!(),
        };
        unsafe { write_value(out, value) }
    })
}

macro_rules! mysql_abi {
    ($($symbol:ident => $op:ident($($arg:ident),*);)*)=>{$(
        /// Run a declared, private MySQL operation.
        /// # Safety
        /// Inputs must be readable, aligned live slots. Output must be distinct and initialized.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $symbol($($arg:*const XiaoValue,)*out:*mut XiaoValue,mask:u64)->i32 {
            unsafe { execute(Op::$op,[$($arg),*],out,mask) }
        }
    )*};
}

mysql_abi! {
    xiao_runtime_mysql_connect => MysqlConnect(profile,ms);
    xiao_runtime_mysql_close => MysqlClose(conn);
    xiao_runtime_mysql_ping => MysqlPing(conn,ms);
    xiao_runtime_mysql_begin => MysqlBegin(conn,ms);
    xiao_runtime_mysql_commit => MysqlCommit(tx,ms);
    xiao_runtime_mysql_rollback => MysqlRollback(tx,ms);
    xiao_runtime_mysql_transaction_close => MysqlTransactionClose(tx);
    xiao_runtime_mysql_prepare => MysqlPrepare(conn,sql,ms);
    xiao_runtime_mysql_tx_prepare => MysqlTxPrepare(tx,sql,ms);
    xiao_runtime_mysql_statement_close => MysqlStatementClose(stmt);
    xiao_runtime_mysql_exec => MysqlExec(stmt,ms);
    xiao_runtime_mysql_query => MysqlQuery(stmt,ms);
    xiao_runtime_mysql_param_count => MysqlParamCount(stmt);
    xiao_runtime_mysql_bind_null => MysqlBindNull(stmt,index);
    xiao_runtime_mysql_bind_int => MysqlBindInt(stmt,index,value);
    xiao_runtime_mysql_bind_float => MysqlBindFloat(stmt,index,value);
    xiao_runtime_mysql_bind_bool => MysqlBindBool(stmt,index,value);
    xiao_runtime_mysql_bind_text => MysqlBindText(stmt,index,value);
    xiao_runtime_mysql_bind_bytes => MysqlBindBytes(stmt,index,value);
    xiao_runtime_mysql_clear => MysqlClear(stmt);
    xiao_runtime_mysql_result_close => MysqlResultClose(result);
    xiao_runtime_mysql_row_count => MysqlRowCount(result);
    xiao_runtime_mysql_column_count => MysqlColumnCount(result);
    xiao_runtime_mysql_column_name => MysqlColumnName(result,col);
    xiao_runtime_mysql_column_kind => MysqlColumnKind(result,col);
    xiao_runtime_mysql_is_null => MysqlIsNull(result,row,col);
    xiao_runtime_mysql_get_int => MysqlGetInt(result,row,col);
    xiao_runtime_mysql_get_float => MysqlGetFloat(result,row,col);
    xiao_runtime_mysql_get_bool => MysqlGetBool(result,row,col);
    xiao_runtime_mysql_get_text => MysqlGetText(result,row,col);
    xiao_runtime_mysql_get_bytes => MysqlGetBytes(result,row,col);
    xiao_runtime_mysql_rows_affected => MysqlRowsAffected(result);
    xiao_runtime_mysql_insert_id => MysqlInsertId(result);
    xiao_runtime_mysql_warning_count => MysqlWarningCount(result);
}
