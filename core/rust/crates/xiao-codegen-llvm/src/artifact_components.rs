//! 链接后的 Runtime 符号与组件映射。

use std::collections::BTreeSet;

/// 将一个 Runtime 符号登记到它所属的组件集合。
pub(super) fn add_components_for_symbol(symbol: &str, components: &mut BTreeSet<String>) {
    for component in ["json", "toml"] {
        if symbol
            .strip_prefix("xiao_runtime_")
            .and_then(|suffix| suffix.split_once('_'))
            .is_some_and(|(prefix, _)| prefix == component)
        {
            components.insert(component.to_owned());
        }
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
