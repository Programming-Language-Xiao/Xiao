//! 专用监视 token 和命名标共用路径语法，不扩展普通名字空间。
use crate::Name;
use xiao_source::{SourceFile, SourceSpan};

/// 只读函数状态引用；各路径段保留声明解析使用的名称 span。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MonitorReference {
    /// 是否以模块作用域锚点 `..` 开始。
    pub module_scope: bool,
    /// 注册的生成变量族。
    pub kind: crate::HookKind,
    /// 从模块/表到函数的路径段。
    pub path: Vec<Name>,
    /// 完整引用源码区间。
    pub span: SourceSpan,
}
impl MonitorReference {
    /// 解析精确无空白引用；反引号转义遵循现有名称规则。
    #[must_use]
    pub fn parse(source: &SourceFile, span: SourceSpan) -> Option<Self> {
        let text = source.slice(span);
        let descriptor = crate::LABEL_REGISTRY.iter().find(|entry| {
            text.strip_prefix(r"\#")
                .and_then(|rest| rest.strip_prefix(entry.variable))
                .is_some_and(|tail| tail.starts_with('('))
        })?;
        let prefix_len = descriptor.variable.len() + 3;
        let inner = text.get(prefix_len..)?.strip_suffix("())")?;
        let (module_scope, path) = parse_path(source, span.start() + prefix_len, inner)?;
        Some(Self {
            module_scope,
            kind: descriptor.kind,
            path,
            span,
        })
    }
}

/// 命名标只接受简单名称；与变量引用共享名称词法，禁止点路径和模块锚点。
pub(crate) fn simple_name(source: &SourceFile, offset: usize, text: &str) -> Option<Name> {
    let (module_scope, path) = parse_path(source, offset, text)?;
    (!module_scope && path.len() == 1).then(|| path[0])
}

/// 通用点分函数路径；仅最后一个段可以是反引号名称。
fn parse_path(source: &SourceFile, start_offset: usize, text: &str) -> Option<(bool, Vec<Name>)> {
    if text.chars().any(char::is_whitespace) {
        return None;
    }
    let module_scope = text.starts_with("..");
    let mut offset = if module_scope { 2 } else { 0 };
    let mut path = Vec::new();
    let bytes = text.as_bytes();
    while offset < bytes.len() {
        let start = offset;
        let backticked = bytes[offset] == b'`';
        if backticked {
            offset += 1;
            let content = offset;
            while offset < bytes.len() && bytes[offset] != b'`' {
                if bytes[offset] == b'\\' {
                    offset += 1;
                    if !matches!(bytes.get(offset), Some(b'`' | b'\\')) {
                        return None;
                    }
                }
                offset += 1;
            }
            if offset == content || bytes.get(offset) != Some(&b'`') {
                return None;
            }
            offset += 1;
        } else {
            if !(bytes[offset].is_ascii_alphabetic() || bytes[offset] == b'_') {
                return None;
            }
            offset += 1;
            while offset < bytes.len()
                && (bytes[offset].is_ascii_alphanumeric() || bytes[offset] == b'_')
            {
                offset += 1;
            }
            if crate::KeywordKind::from_word(&text[start..offset]).is_some() {
                return None;
            }
        }
        path.push(Name {
            generated: None,
            backticked,
            span: source
                .span(start_offset + start, start_offset + offset)
                .ok()?,
        });
        if offset == bytes.len() {
            break;
        }
        if backticked || bytes[offset] != b'.' {
            return None;
        }
        offset += 1;
        if offset == bytes.len() {
            return None;
        }
    }
    (!path.is_empty()).then_some((module_scope, path))
}
