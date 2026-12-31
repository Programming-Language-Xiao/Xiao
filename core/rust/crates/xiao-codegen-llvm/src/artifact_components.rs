//! 链接后的 Runtime 符号与组件映射。

use std::collections::BTreeSet;

/// 返回值槽符号的链接组件，保留旧选择器种子的独立身份。
pub(crate) fn value_slot_component(symbol: &str) -> Option<&str> {
    let (component, _) = symbol.strip_prefix("xiao_runtime_")?.split_once('_')?;
    if matches!(component, "hash" | "hmac" | "csprng" | "aead" | "tls") {
        return crypto_operation(symbol).map(|_| "crypto");
    }
    if component == "archive" {
        return archive_capability(symbol).map(|_| "archive");
    }
    if component == "http" {
        return http_operation(symbol).map(|_| "http");
    }
    if matches!(component, "db" | "redis" | "mysql") {
        return xiao_intrinsics::DATABASE_COMPONENTS
            .iter()
            .find(|component| {
                symbol.starts_with(component.symbol_prefix) && database_capability(symbol).is_some()
            })
            .map(|component| component.name);
    }
    (matches!(
        component,
        "json"
            | "toml"
            | "decimal"
            | "fractions"
            | "statistics"
            | "random"
            | "regex"
            | "compression"
            | "fmt"
    ) && symbol != "xiao_runtime_random_seed")
        .then_some(component)
}

/// 返回已登记的归档 ABI 符号要求的能力。
pub(crate) fn archive_capability(symbol: &str) -> Option<xiao_intrinsics::Capability> {
    xiao_intrinsics::declarations()
        .iter()
        .find_map(|declaration| match declaration.abi_binding {
            xiao_intrinsics::AbiBinding::Data(operation)
                if operation.module() == "stdlib.archive" && operation.symbol() == symbol =>
            {
                Some(operation.capability())
            }
            _ => None,
        })
}

/// Only declared database symbols belong to the static components.
pub(crate) fn database_capability(symbol: &str) -> Option<xiao_intrinsics::Capability> {
    use xiao_intrinsics::VmBinding;
    xiao_intrinsics::declarations()
        .iter()
        .find_map(|declaration| {
            let registered = match declaration.vm_binding {
                VmBinding::Sqlite(op) => op.symbol(),
                VmBinding::Redis(op) => op.symbol(),
                VmBinding::Postgres(op) => op.symbol(),
                VmBinding::Mysql(op) => op.symbol(),
                _ => return None,
            };
            (registered == symbol).then_some(declaration.capability)
        })
}

/// 仅把生成声明中的 HTTP C 符号归入 HTTP 组件。
pub(crate) fn http_operation(symbol: &str) -> Option<xiao_intrinsics::HttpOperation> {
    xiao_intrinsics::declarations()
        .iter()
        .find_map(|declaration| match declaration.vm_binding {
            xiao_intrinsics::VmBinding::Http(operation) if operation.symbol() == symbol => {
                Some(operation)
            }
            _ => None,
        })
}

/// 仅把冻结声明绑定的实际 C 符号归入密码组件。
pub(crate) fn crypto_operation(symbol: &str) -> Option<xiao_intrinsics::CryptoOperation> {
    xiao_intrinsics::declarations()
        .iter()
        .find_map(|declaration| match declaration.abi_binding {
            xiao_intrinsics::AbiBinding::Crypto(operation) if operation.symbol() == symbol => {
                Some(operation)
            }
            _ => None,
        })
}

/// 将一个 Runtime 符号登记到它所属的组件集合。
pub(super) fn add_components_for_symbol(symbol: &str, components: &mut BTreeSet<String>) {
    if let Some(component) = value_slot_component(symbol) {
        components.insert(component.to_owned());
    }
    if matches!(
        symbol,
        "xiao_runtime_env_run_native" | "xiao_runtime_env_run_injected"
    ) || xiao_intrinsics::declarations()
        .iter()
        .any(|declaration| declaration.abi_binding.env_symbol() == Some(symbol))
    {
        components.insert("env".to_owned());
    }
    if xiao_intrinsics::declarations()
        .iter()
        .any(|declaration| declaration.abi_binding.fs_symbol() == Some(symbol))
    {
        components.insert("fs".to_owned());
    }
    if xiao_intrinsics::AbiBinding::LogWrite.log_symbol() == Some(symbol) {
        components.insert("log".to_owned());
    }
    if matches!(
        symbol,
        "xiao_runtime_args_program_name"
            | "xiao_runtime_args_argv"
            | "xiao_runtime_args_run_native"
    ) {
        components.insert("args".to_owned());
    }
    if xiao_intrinsics::declarations()
        .iter()
        .any(|declaration| declaration.abi_binding.time_symbol() == Some(symbol))
    {
        components.insert("time".to_owned());
    }
    if symbol.starts_with("xiao_runtime_value_")
        || symbol.starts_with("xiao_runtime_string_")
        || symbol.starts_with("xiao_runtime_error_")
        || symbol.starts_with("xiao_runtime_cmath_")
        || symbol == "xiao_runtime_lfloat_divide"
        || symbol.starts_with("xiao_runtime_abi_")
        || symbol.starts_with("xiao_runtime_language_context_")
        || symbol.starts_with("xiao_runtime_fatal_")
        || symbol == "xiao_runtime_dynamic_check"
        || symbol == "xiao_runtime_random_seed"
        || symbol == "xiao_runtime_write_i64"
        || symbol.starts_with("xiao_runtime_print_values")
        || symbol.starts_with("xiao_runtime_input")
        || symbol.starts_with("xiao_runtime_resource_")
        || symbol.starts_with("xiao_runtime_process_")
    {
        components.insert("value".to_owned());
    }
    if symbol.starts_with("xiao_runtime_concurrency_") {
        components.insert("concurrency".to_owned());
    }
    if symbol == "xiao_runtime_release"
        || symbol == "xiao_runtime_retain"
        || symbol.starts_with("xiao_runtime_release_trace_")
        || symbol == "xiao_runtime_value_copy"
        || symbol == "xiao_runtime_value_release"
        || symbol == "xiao_runtime_value_release_strong"
        || symbol == "xiao_runtime_value_release_any"
        || symbol == "xiao_runtime_value_release_weak"
    {
        components.insert("rc".to_owned());
    }
    if symbol.starts_with("xiao_runtime_weak_")
        || symbol == "xiao_runtime_weak"
        || symbol == "xiao_runtime_value_weak"
        || symbol == "xiao_runtime_value_release_weak"
    {
        components.insert("weak".to_owned());
    }
    if symbol.starts_with("xiao_runtime_array_")
        || symbol.starts_with("xiao_runtime_tuple_")
        || symbol.starts_with("xiao_runtime_dict_")
        || symbol.starts_with("xiao_runtime_set_")
        || symbol.starts_with("xiao_runtime_value_array_")
        || symbol.starts_with("xiao_runtime_value_tuple_")
        || symbol.starts_with("xiao_runtime_value_dict_")
        || symbol.starts_with("xiao_runtime_value_set_")
        || symbol == "xiao_runtime_value_select"
    {
        components.insert("containers".to_owned());
    }
    if symbol.starts_with("xiao_runtime_table_")
        || symbol.starts_with("xiao_runtime_value_table_")
        || symbol == "xiao_runtime_dynamic_member_get"
    {
        components.insert("tables".to_owned());
    }
}
