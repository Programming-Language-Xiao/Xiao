//! 独立注释指令的结构化保留、最小语句遍历和物理邻接绑定。

use crate::{Program, Statement};
use xiao_source::{SourceFile, SourceSpan};

/// 类型检查注释指令种类。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LabelKind {
    /// 文件首个非空行的静态类型检查豁免。
    Nochak,
    /// 为函数声明生成只读监视变量。
    Hook(crate::HookKind, crate::LabelForm),
    /// 过滤目标节点拥有的纯静态类型错误。
    Ignore,
    /// 要求目标节点至少拥有一个可过滤错误。
    Expect,
}

/// 从 lexer 传到 AST 的指令及其绑定结果。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
    /// 指令种类。
    pub kind: LabelKind,
    /// 从井号到行尾的原始字节区间。
    pub span: SourceSpan,
    /// Tab 按四空格展开后的缩进。
    pub indentation: usize,
    /// 物理下一行同缩进的语句/声明区间，无目标时为空。
    pub target: Option<SourceSpan>,
}

/// 返回所有语句/声明的区间，不把表达式或分支头伪装成语句。
#[must_use]
pub fn statement_spans(statements: &[Statement]) -> Vec<SourceSpan> {
    let mut spans = Vec::new();
    collect(statements, &mut spans);
    spans
}

/// 递归枚举真实 AST 语句，包含所有复合节点的子语句。
fn collect(statements: &[Statement], spans: &mut Vec<SourceSpan>) {
    for statement in statements {
        spans.push(statement.span());
        match statement {
            Statement::Table { body, .. }
            | Statement::Function { body, .. }
            | Statement::For { body, .. }
            | Statement::While { body, .. } => collect(body, spans),
            Statement::If {
                body,
                elif_branches,
                else_body,
                ..
            } => {
                collect(body, spans);
                for branch in elif_branches {
                    collect(&branch.body, spans);
                }
                if let Some(body) = else_body {
                    collect(body, spans);
                }
            }
            Statement::Try {
                body,
                catches,
                finally_body,
                ..
            } => {
                collect(body, spans);
                for catch in catches {
                    collect(&catch.body, spans);
                }
                if let Some(body) = finally_body {
                    collect(body, spans);
                }
            }
            _ => {}
        }
    }
}

/// 用 AST 起点位置绑定词法器已识别的指令，不搜索源码指令文本。
pub(crate) fn bind(source: &SourceFile, program: &mut Program) {
    let spans = statement_spans(&program.statements);
    let labels = program.type_directives.clone();
    for directive in &mut program.type_directives {
        if directive.kind == LabelKind::Nochak {
            directive.target = Some(program.span);
            continue;
        }
        if let LabelKind::Hook(_, crate::LabelForm::Named(name)) = directive.kind {
            let candidates = scope_functions(
                source,
                &program.statements,
                directive.span,
                directive.indentation,
            );
            let mut matches = candidates.iter().filter(|(candidate, _)| {
                name_identity(*candidate, source) == name_identity(name, source)
            });
            directive.target = matches.next().map(|(_, span)| *span);
            if matches.next().is_some() {
                directive.target = None;
            }
            continue;
        }
        let mut line = source
            .position_at(directive.span.start())
            .expect("标位置")
            .line;
        while let Some(next) = labels.iter().find(|label| {
            label.kind != LabelKind::Nochak
                && label.indentation == directive.indentation
                && source.position_at(label.span.start()).expect("标位置").line == line + 1
        }) {
            line = source.position_at(next.span.start()).expect("标位置").line;
        }
        directive.target = spans.iter().copied().find(|span| {
            let position = source.position_at(span.start()).expect("语句位置");
            position.line == line + 1
                && indentation_at(source, *span) == Some(directive.indentation)
        });
        if matches!(directive.kind, LabelKind::Hook(..)) {
            let candidates = scope_functions(
                source,
                &program.statements,
                directive.span,
                directive.indentation,
            );
            directive.target = directive
                .target
                .filter(|target| candidates.iter().filter(|(_, span)| span == target).count() == 1);
        }
    }
}

/// 同一模块/表域的直接函数声明，函数体和控制流块不是合法标声明域。
fn scope_functions(
    source: &SourceFile,
    statements: &[Statement],
    label: SourceSpan,
    indentation: usize,
) -> Vec<(crate::Name, SourceSpan)> {
    let scope = if indentation == 0 {
        statements
    } else {
        let Some(Statement::Table { body, .. }) = statements
            .iter()
            .rfind(|statement| statement.span().start() < label.start())
        else {
            return Vec::new();
        };
        if body
            .first()
            .and_then(|statement| indentation_at(source, statement.span()))
            != Some(indentation)
        {
            return Vec::new();
        }
        body
    };
    scope
        .iter()
        .filter_map(|statement| match statement {
            Statement::Function { name, span, .. } => Some((*name, *span)),
            _ => None,
        })
        .collect()
}

/// 逻辑缩进与 lexer 一致，Tab 展开为四空格。
fn indentation_at(source: &SourceFile, span: SourceSpan) -> Option<usize> {
    let position = source.position_at(span.start()).ok()?;
    let start = source.line_start(position.line)?;
    let prefix = &source.text()[start..span.start()];
    prefix
        .bytes()
        .all(|byte| matches!(byte, b' ' | b'\t'))
        .then(|| {
            prefix
                .bytes()
                .map(|byte| if byte == b'\t' { 4 } else { 1 })
                .sum()
        })
}

/// 解码后的名称身份；普通和反引号名字空间沿用现有规则。
#[must_use]
pub fn name_identity(name: crate::Name, source: &SourceFile) -> String {
    let text = name.unquoted_text(source);
    let mut decoded = String::new();
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if name.backticked && ch == '\\' {
            if let Some(escaped) = chars.next() {
                decoded.push(escaped);
            }
        } else {
            decoded.push(ch);
        }
    }
    format!(
        "{}:{decoded}",
        if name.backticked { "backtick" } else { "ascii" }
    )
}

/// 24 批公开名称的兼容入口。
pub type TypeDirectiveKind = LabelKind;
/// 24 批公开名称的兼容入口。
pub type TypeDirective = Label;
