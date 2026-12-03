//! 按冻结顺序接纳 AST、翻译 HIR 并编译两份 Thompson NFA。

use std::mem;

use regex_automata::{
    MatchKind,
    nfa::thompson::{NFA, State, pikevm::PikeVM},
};
use regex_syntax::{
    ast::{
        AssertionKind, Ast, ClassSet, ClassSetItem, ErrorKind, Flag, Flags, FlagsItemKind,
        GroupKind, RepetitionKind, RepetitionRange, parse::ParserBuilder,
    },
    hir::{Hir, HirKind, Look, translate::Translator},
};

use super::{MAX_GROUPS, Program, Result, check_limit, limit_error};
use crate::operation_control::Control;
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult};

/// 模式 UTF-8 字节限额。
pub(super) const MAX_PATTERN: usize = 4_096;
/// AST 解析深度限额。
pub(super) const MAX_NESTING: u32 = 32;
/// 计数量词显式端点的上界。
pub(super) const MAX_REPEAT: u32 = 1_024;
/// 每份 NFA 的编译和持有字节限额。
pub(super) const MAX_NFA_BYTES: usize = 262_144;
/// 每份 NFA 的状态限额。
pub(super) const MAX_NFA_STATES: usize = 2_048;

/// 从同一份已接纳模式分别编译查找与整串匹配。
pub(super) fn compile<C>(source: &str, control: &mut Control<'_, C>) -> Result<Program, C> {
    check_limit(source.len(), MAX_PATTERN, "模式字节")?;
    let ast = control.host(|| {
        ParserBuilder::new()
            .octal(false)
            .nest_limit(MAX_NESTING)
            .build()
            .parse(source)
            .map_err(|error| match error.kind() {
                ErrorKind::UnsupportedBackreference | ErrorKind::UnsupportedLookAround => {
                    unsupported()
                }
                ErrorKind::NestLimitExceeded(_) => limit_error("解析深度"),
                _ => invalid(),
            })
    })??;

    let mut groups = 0;
    admit(&ast, false, &mut groups, control)?;
    let hir = control
        .host(|| Translator::new().translate(source, &ast))?
        .map_err(|_| invalid())?;
    let search = build(&hir, control)?;
    let anchored =
        control.host(|| Hir::concat(vec![Hir::look(Look::Start), hir, Hir::look(Look::End)]))?;
    let full = build(&anchored, control)?;
    Ok(Program {
        search,
        full,
        groups,
    })
}

/// 依左至右的前序检查冻结方言与组数、量词端点。
fn admit<C>(
    ast: &Ast,
    in_repeat: bool,
    groups: &mut usize,
    control: &mut Control<'_, C>,
) -> Result<(), C> {
    control.node()?;
    match ast {
        Ast::Flags(set) => check_flags(&set.flags)?,
        Ast::Group(group) => {
            match &group.kind {
                GroupKind::CaptureIndex(index) => {
                    *groups = *index as usize;
                    check_limit(*groups, MAX_GROUPS, "捕获组数")?;
                }
                GroupKind::CaptureName { .. } => return Err(unsupported().into()),
                GroupKind::NonCapturing(flags) => check_flags(flags)?,
            }
            admit(&group.ast, in_repeat, groups, control)?;
        }
        Ast::Repetition(rep) => {
            if in_repeat {
                return Err(unsupported().into());
            }
            let endpoint = match &rep.op.kind {
                RepetitionKind::Range(
                    RepetitionRange::Exactly(max)
                    | RepetitionRange::AtLeast(max)
                    | RepetitionRange::Bounded(_, max),
                ) => *max,
                _ => 0,
            };
            check_limit(endpoint as usize, MAX_REPEAT as usize, "量词端点")?;
            admit(&rep.ast, true, groups, control)?;
        }
        Ast::Concat(concat) => {
            for child in &concat.asts {
                admit(child, in_repeat, groups, control)?;
            }
        }
        Ast::Alternation(alt) => {
            for child in &alt.asts {
                admit(child, in_repeat, groups, control)?;
            }
        }
        Ast::ClassBracketed(class) => match &class.kind {
            ClassSet::Item(item) => admit_class(item, control)?,
            ClassSet::BinaryOp(_) => return Err(unsupported().into()),
        },
        Ast::Assertion(assertion)
            if !matches!(
                assertion.kind,
                AssertionKind::StartLine
                    | AssertionKind::EndLine
                    | AssertionKind::StartText
                    | AssertionKind::EndText
                    | AssertionKind::WordBoundary
                    | AssertionKind::NotWordBoundary
            ) =>
        {
            return Err(unsupported().into());
        }
        _ => {}
    }
    Ok(())
}

/// 检查单一方括号内的字面项、范围与字符类，拒绝嵌套方括号。
fn admit_class<C>(item: &ClassSetItem, control: &mut Control<'_, C>) -> Result<(), C> {
    control.node()?;
    match item {
        ClassSetItem::Bracketed(_) => return Err(unsupported().into()),
        ClassSetItem::Union(union) => {
            for child in &union.items {
                admit_class(child, control)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// 接纳全局与作用域的 i、m、s 及清除形式。
fn check_flags(flags: &Flags) -> RuntimeResult<()> {
    if flags.items.iter().any(|item| {
        !matches!(
            item.kind,
            FlagsItemKind::Negation
                | FlagsItemKind::Flag(
                    Flag::CaseInsensitive | Flag::MultiLine | Flag::DotMatchesNewLine
                )
        )
    }) {
        return Err(unsupported());
    }
    Ok(())
}

/// 先配置宿主编译预算，再核对成品并绑定 leftmost-first PikeVM。
fn build<C>(hir: &Hir, control: &mut Control<'_, C>) -> Result<PikeVM, C> {
    let mut nfa = compile_nfa(hir, control)?;
    if has_duplicate_empty_edges(&nfa, control)? {
        let mut compact = control.host(|| hir.clone())?;
        compact_empty_branches(&mut compact, control)?;
        let optimized = compile_nfa(&compact, control)?;
        debug_assert_eq!(optimized.states().len(), nfa.states().len());
        nfa = optimized;
    }
    let engine = control.host(|| {
        PikeVM::builder()
            .configure(PikeVM::config().match_kind(MatchKind::LeftmostFirst))
            .build_from_nfa(nfa)
            .map_err(|_| invalid())
    })??;
    Ok(engine)
}

/// 编译并校验原始或等价化简后的 NFA。
fn compile_nfa<C>(hir: &Hir, control: &mut Control<'_, C>) -> Result<NFA, C> {
    let nfa = control.host(|| {
        NFA::compiler()
            .configure(NFA::config().nfa_size_limit(Some(MAX_NFA_BYTES)))
            .build_from_hir(hir)
            .map_err(|error| {
                if error.size_limit().is_some() {
                    limit_error("NFA 编译字节")
                } else {
                    invalid()
                }
            })
    })??;
    check_limit(nfa.memory_usage(), MAX_NFA_BYTES, "NFA 字节")?;
    check_limit(nfa.states().len(), MAX_NFA_STATES, "NFA 状态数")?;
    Ok(nfa)
}

/// PikeVM 每次闭包都会遍历同一后继的重复边，即使该状态已经访问过。
fn has_duplicate_empty_edges<C>(nfa: &NFA, control: &mut Control<'_, C>) -> Result<bool, C> {
    for state in nfa.states() {
        control.node()?;
        if let State::Union { alternates } = state {
            for edges in alternates.windows(3) {
                control.node()?;
                if edges[0] == edges[1] && edges[1] == edges[2] {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// 同一分支节点的裸空分支都直达同一后继。保留最早两个以维持分支状态和优先级。
fn compact_empty_branches<C>(hir: &mut Hir, control: &mut Control<'_, C>) -> Result<(), C> {
    control.node()?;
    if hir.kind().subs().is_empty() {
        return Ok(());
    }
    let kind = mem::replace(hir, Hir::empty()).into_kind();
    *hir = match kind {
        HirKind::Alternation(mut branches) => {
            let mut empty = 0;
            let mut kept = 0;
            for index in 0..branches.len() {
                compact_empty_branches(&mut branches[index], control)?;
                if matches!(branches[index].kind(), HirKind::Empty) {
                    empty += 1;
                    if empty > 2 {
                        continue;
                    }
                }
                branches.swap(kept, index);
                kept += 1;
            }
            branches.truncate(kept);
            Hir::alternation(branches)
        }
        HirKind::Concat(mut children) => {
            for child in &mut children {
                compact_empty_branches(child, control)?;
            }
            Hir::concat(children)
        }
        HirKind::Capture(mut capture) => {
            compact_empty_branches(&mut capture.sub, control)?;
            Hir::capture(capture)
        }
        HirKind::Repetition(mut repeat) => {
            compact_empty_branches(&mut repeat.sub, control)?;
            Hir::repetition(repeat)
        }
        _ => unreachable!("只有组合 HIR 含子节点"),
    };
    Ok(())
}

/// 构造 AST 解析与 HIR 翻译的语法错误。
fn invalid() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "REGEX_INVALID_PATTERN",
        "runtime.regex_invalid_pattern",
        "正则模式无效",
    )
}

/// 构造冻结方言中的语法拒绝。
fn unsupported() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "REGEX_UNSUPPORTED_SYNTAX",
        "runtime.regex_unsupported_syntax",
        "正则模式使用了暂未支持的语法",
    )
}
