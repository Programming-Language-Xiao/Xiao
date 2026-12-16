//! 原生函数标的声明身份与原子操作模板；不增加 Runtime ABI。
use xiao_ir::IrSpan;
/// 模块、声明区间和族组成唯一内部符号，避免别名或同名方法冲突。
pub(crate) fn symbol(module: &str, function: IrSpan, kind: &str) -> String {
    format!(
        "@xiao.hook.{}",
        crate::text::stable_hash(
            format!("{module}:{}:{}:{kind}", function.start, function.end).as_bytes()
        )
    )
}
/// 全局零初始化先于任何模块代码，不能用 unnamed_addr 合并声明。
pub(crate) fn global(module: &str, function: IrSpan, kind: &str) -> String {
    format!(
        "{} = internal global i64 0, align 8",
        symbol(module, function, kind)
    )
}
/// relaxed checked-CAS 不提交回绕值，failure 复用调用方既有数值错误路径。
pub(crate) fn update(symbol: &str, kind: &str, prefix: &str, failure: &str) -> Vec<String> {
    let descriptor = xiao_syntax::LABEL_REGISTRY
        .iter()
        .find(|entry| entry.variable == kind)
        .expect("validated hook");
    match descriptor.update {
        xiao_syntax::HookUpdate::SetTrue => vec![format!(
            "  store atomic i64 1, ptr {symbol} monotonic, align 8"
        )],
        xiao_syntax::HookUpdate::FetchAddOne => vec![
            format!("  br label %{prefix}.loop"),
            format!("{prefix}.loop:"),
            format!("  %{prefix}.old = load atomic i64, ptr {symbol} monotonic, align 8"),
            format!("  %{prefix}.full = icmp eq i64 %{prefix}.old, 9223372036854775807"),
            format!("  br i1 %{prefix}.full, label %{failure}, label %{prefix}.try"),
            format!("{prefix}.try:"),
            format!("  %{prefix}.next = add nsw i64 %{prefix}.old, 1"),
            format!(
                "  %{prefix}.pair = cmpxchg ptr {symbol}, i64 %{prefix}.old, i64 %{prefix}.next monotonic monotonic, align 8"
            ),
            format!("  %{prefix}.ok = extractvalue {{ i64, i1 }} %{prefix}.pair, 1"),
            format!("  br i1 %{prefix}.ok, label %{prefix}.done, label %{prefix}.loop"),
            format!("{prefix}.done:"),
        ],
    }
}
