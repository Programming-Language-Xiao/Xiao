//! 通用标描述表；前端和后续执行层共用同一语义来源。
use crate::{Name, ScalarType};

/// 已注册的函数标身份。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum HookKind {
    /// 函数是否曾进入。
    Moni,
    /// 函数进入次数。
    Freq,
}
/// 原子入口更新操作；执行实现属于 25-1B。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookUpdate {
    /// 将布尔状态设为真。
    SetTrue,
    /// 将整数计数加一，溢出遵循 int 语义。
    FetchAddOne,
}
/// 标可绑定的目标和作用域。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LabelTarget {
    /// 当前模块顶层函数或当前表的方法。
    ScopeFunction,
}
/// 更新发生的时机。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookTiming {
    /// 参数绑定后、第一条函数体语句前。
    BodyEntry,
}
/// 一个注册标的完整静态契约。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LabelDescriptor {
    /// 稳定标身份。
    pub kind: HookKind,
    /// 点分标名。
    pub name: &'static str,
    /// 允许空括号邻接形态。
    pub adjacent: bool,
    /// 允许简单函数名加空括号的命名形态。
    pub named: bool,
    /// 目标和作用域要求。
    pub target: LabelTarget,
    /// 生成变量族名。
    pub variable: &'static str,
    /// 生成变量的标量类型。
    pub ty: ScalarType,
    /// false/0 的统一零值初始表示。
    pub initial: i64,
    /// 用户不能写入。
    pub read_only: bool,
    /// 跟随函数声明可见性。
    pub declaration_visibility: bool,
    /// 入口更新时机。
    pub timing: HookTiming,
    /// relaxed 原子更新操作。
    pub update: HookUpdate,
    /// 语言诊断族。
    pub diagnostic_family: &'static str,
}
/// 当前已注册标；新增族共享参数解析、绑定及引用逻辑。
pub const LABEL_REGISTRY: &[LabelDescriptor] = &[
    LabelDescriptor {
        kind: HookKind::Moni,
        name: "fhook.moni",
        adjacent: true,
        named: true,
        target: LabelTarget::ScopeFunction,
        variable: "moni",
        ty: ScalarType::Bool,
        initial: 0,
        read_only: true,
        declaration_visibility: true,
        timing: HookTiming::BodyEntry,
        update: HookUpdate::SetTrue,
        diagnostic_family: "X25-LABEL-FHOOK",
    },
    LabelDescriptor {
        kind: HookKind::Freq,
        name: "fhook.freq",
        adjacent: true,
        named: true,
        target: LabelTarget::ScopeFunction,
        variable: "freq",
        ty: ScalarType::Int,
        initial: 0,
        read_only: true,
        declaration_visibility: true,
        timing: HookTiming::BodyEntry,
        update: HookUpdate::FetchAddOne,
        diagnostic_family: "X25-LABEL-FHOOK",
    },
];
impl HookKind {
    /// 获取唯一注册描述。
    #[must_use]
    pub fn descriptor(self) -> &'static LabelDescriptor {
        LABEL_REGISTRY
            .iter()
            .find(|entry| entry.kind == self)
            .expect("已注册标")
    }
}
/// 标绑定的两种参数形态。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LabelForm {
    /// 空括号，沿相邻标链绑定。
    Adjacent,
    /// 简单函数名，当前作用域内绑定。
    Named(Name),
}
