//! 借读 C ABI 入口的标签和拥有槽结构校验。

use super::*;

/// 只校验载荷结构和句柄种类，不解析lint/lfloat文本或读写挂起错误。
pub(super) unsafe fn validate_structure(value: &XiaoValue, owned: bool) -> Result<(), i32> {
    unsafe { validate_structure_checked(value, owned, false) }
}

/// B6 调用还检查借读字符串、数组和独立输出的拥有线程。
pub(super) unsafe fn validate_structure_checked(
    value: &XiaoValue,
    owned: bool,
    require_owner: bool,
) -> Result<(), i32> {
    let invalid = XiaoAbiStatus::InvalidHandle.code();
    let expected = match value.tag {
        XiaoValueTag::None
        | XiaoValueTag::Int
        | XiaoValueTag::Sint
        | XiaoValueTag::Float
        | XiaoValueTag::Sfloat => return Ok(()),
        XiaoValueTag::Bool => {
            return if unsafe { value.payload.bool_value } <= 1 {
                Ok(())
            } else {
                Err(XiaoAbiStatus::InvalidArgument.code())
            };
        }
        XiaoValueTag::Str | XiaoValueTag::Lint | XiaoValueTag::Lfloat => RuntimeTypeTag::String,
        XiaoValueTag::Table => RuntimeTypeTag::Table,
        XiaoValueTag::Array => RuntimeTypeTag::Array,
        XiaoValueTag::Tuple => RuntimeTypeTag::Tuple,
        XiaoValueTag::DictTable => RuntimeTypeTag::DictTable,
        XiaoValueTag::DictColumn => RuntimeTypeTag::DictColumn,
        XiaoValueTag::Set => RuntimeTypeTag::Set,
        XiaoValueTag::JsonValue => RuntimeTypeTag::JsonValue,
        XiaoValueTag::Decimal => RuntimeTypeTag::Decimal,
        XiaoValueTag::Fraction => RuntimeTypeTag::Fraction,
        XiaoValueTag::RandomState => RuntimeTypeTag::RandomState,
        XiaoValueTag::RegexProgram => RuntimeTypeTag::RegexProgram,
        XiaoValueTag::Secret => RuntimeTypeTag::Secret,
        XiaoValueTag::AeadKey => RuntimeTypeTag::AeadKey,
        XiaoValueTag::TlsSession => RuntimeTypeTag::TlsSession,
        XiaoValueTag::HttpClient => RuntimeTypeTag::HttpClient,
        XiaoValueTag::HttpResponse => RuntimeTypeTag::HttpResponse,
        XiaoValueTag::RedisConnection => RuntimeTypeTag::RedisConnection,
        XiaoValueTag::RedisResult => RuntimeTypeTag::RedisResult,
        XiaoValueTag::HttpServer => RuntimeTypeTag::HttpServer,
        XiaoValueTag::HttpRequest => RuntimeTypeTag::HttpRequest,
        XiaoValueTag::SqliteConn => RuntimeTypeTag::SqliteConn,
        XiaoValueTag::SqliteStmt => RuntimeTypeTag::SqliteStmt,
        XiaoValueTag::SqliteTx => RuntimeTypeTag::SqliteTx,
        XiaoValueTag::SqliteResult => RuntimeTypeTag::SqliteResult,
        XiaoValueTag::PostgresConn => RuntimeTypeTag::PostgresConn,
        XiaoValueTag::PostgresTx => RuntimeTypeTag::PostgresTx,
        XiaoValueTag::PostgresStmt => RuntimeTypeTag::PostgresStmt,
        XiaoValueTag::PostgresResult => RuntimeTypeTag::PostgresResult,
        XiaoValueTag::MysqlConn => RuntimeTypeTag::MysqlConn,
        XiaoValueTag::MysqlStmt => RuntimeTypeTag::MysqlStmt,
        XiaoValueTag::MysqlTx => RuntimeTypeTag::MysqlTx,
        XiaoValueTag::MysqlResult => RuntimeTypeTag::MysqlResult,
        XiaoValueTag::ExternalResource => EXTERNAL_RESOURCE_RUNTIME_TAG,
        XiaoValueTag::Error => {
            let boxed = unsafe { error_ref(value.payload.handle) }.map_err(|_| invalid)?;
            return if boxed.inners.borrow().is_empty() {
                Err(invalid)
            } else {
                Ok(())
            };
        }
        XiaoValueTag::TableDropView => {
            if owned {
                return Err(XiaoAbiStatus::InvalidArgument.code());
            }
            let boxed = unsafe { weak_ref(value.payload.weak_handle) }.map_err(|_| invalid)?;
            return if boxed
                .inners
                .borrow()
                .last()
                .is_some_and(|h| h.type_tag() == RuntimeTypeTag::Table)
            {
                Ok(())
            } else {
                Err(invalid)
            };
        }
        XiaoValueTag::Concurrency => {
            let kind = abi_concurrency::handle_kind(unsafe { value.payload.handle }.cast());
            return if kind == 0 { Err(invalid) } else { Ok(()) };
        }
        _ => return Err(XiaoAbiStatus::InvalidArgument.code()),
    };
    let boxed =
        unsafe { strong_ref_checked(value.payload.handle, require_owner) }.map_err(|status| {
            if (require_owner || value.tag.is_thread_local_data())
                && status == XiaoAbiStatus::RuntimeError.code()
            {
                status
            } else {
                invalid
            }
        })?;
    if boxed
        .inners
        .borrow()
        .last()
        .is_some_and(|h| h.type_tag() == expected)
    {
        Ok(())
    } else {
        Err(invalid)
    }
}
