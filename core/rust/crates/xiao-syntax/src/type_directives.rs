//! 独立注释指令的结构化保留、最小语句遍历和物理邻接绑定。

use crate::{Program, Statement};
use xiao_source::{SourceFile, SourceSpan};

/// 类型检查注释指令种类。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeDirectiveKind {
    /// 文件首个非空行的静态类型检查豁免。
    Nochak,
    /// 过滤目标节点拥有的纯静态类型错误。
    Ignore,
    /// 要求目标节点至少拥有一个可过滤错误。
    Expect,
}

/// 从 lexer 传到 AST 的指令及其绑定结果。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeDirective {
    /// 指令种类。
    pub kind: TypeDirectiveKind,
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
    for directive in &mut program.type_directives {
        if directive.kind == TypeDirectiveKind::Nochak {
            directive.target = Some(program.span);
            continue;
        }
        let line = source
            .position_at(directive.span.start())
            .expect("指令位置")
            .line;
        directive.target = spans.iter().copied().find(|span| {
            let position = source.position_at(span.start()).expect("语句位置");
            if position.line != line + 1 {
                return false;
            }
            let start = source.line_start(position.line).expect("语句行首");
            let prefix = &source.text()[start..span.start()];
            prefix.bytes().all(|byte| matches!(byte, b' ' | b'\t'))
                && prefix
                    .bytes()
                    .map(|byte| if byte == b'\t' { 4 } else { 1 })
                    .sum::<usize>()
                    == directive.indentation
        });
    }
}
