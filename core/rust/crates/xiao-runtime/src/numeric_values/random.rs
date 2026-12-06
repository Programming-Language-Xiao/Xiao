//! B5 显式状态的非加密伪随机数。

use std::fmt::Write;

use super::{Result, lint_text, store, text_buffer, unary};
use crate::operation_control::{CheckpointResult, Control};
use crate::{RuntimeError, RuntimeTypeTag, RuntimeValue, StrongHandle};

/// 当前冻结的非加密算法标识。
const ALGORITHM: &str = "splitmix64-v1";
/// 每次推进的无符号回绕增量。
const INCREMENT: u64 = 0x9e37_79b9_7f4a_7c15;
/// 种子域上界的规范 lint 文本。
const MAX_SEED: &str = "18446744073709551615";

/// 返回拥有的冻结算法标识。
pub fn algorithm<C>(mut checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<String, C> {
    let mut control = Control::begin(&mut checkpoint)?;
    let mut result = text_buffer(ALGORITHM.len())?;
    result.push_str(ALGORITHM);
    control.finish(result)
}

/// 原样采用 0 到 2^64-1 的种子。相同种子重放相同序列。
pub fn seed<C>(
    value: &RuntimeValue,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<RandomState, C> {
    let text = lint_text(value)?;
    let mut control = Control::begin(&mut checkpoint)?;
    let range_error = || RuntimeError::invalid_value("种子必须在 0 到 2^64-1 之间");
    if text.starts_with('-')
        || text.len() > MAX_SEED.len()
        || (text.len() == MAX_SEED.len() && text > MAX_SEED)
        || !text.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(range_error().into());
    }
    let value = text.parse::<u64>().map_err(|_| range_error())?;
    let result = RandomState(store(value, RuntimeTypeTag::RandomState, 0)?);
    control.finish(result)
}

/// Runtime 线程拥有的不可变 64 位随机状态。克隆持有独立的强引用。
///
/// ```compile_fail,E0277
/// use xiao_runtime::numeric_values::random::RandomState;
/// fn require_send<T: Send>() {}
/// require_send::<RandomState>();
/// ```
///
/// ```compile_fail,E0277
/// use xiao_runtime::numeric_values::random::RandomState;
/// fn require_sync<T: Sync>() {}
/// require_sync::<RandomState>();
/// ```
#[derive(Clone, Debug)]
pub struct RandomState(StrongHandle);

impl RandomState {
    /// 恢复经 ABI 核对类型的拥有句柄。
    pub(crate) fn from_strong_handle(handle: StrongHandle) -> Self {
        Self(handle)
    }

    /// 把拥有引用交给 ABI 值槽。
    pub(crate) fn into_strong_handle(self) -> StrongHandle {
        self.0
    }

    /// 比较 Runtime 对象身份。
    pub(crate) fn same_object(&self, other: &Self) -> bool {
        self.0.same_object(&other.0)
    }

    /// 返回推进一步的新状态。当前状态可继续读取或重放。
    pub fn next<C>(&self, checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<Self, C> {
        unary(
            &self.0,
            RuntimeTypeTag::RandomState,
            checkpoint,
            |state: &u64, _| {
                Ok(Self(store(
                    state.wrapping_add(INCREMENT),
                    RuntimeTypeTag::RandomState,
                    0,
                )?))
            },
        )
    }

    /// 混合当前状态并精确返回无符号 lint。首次抽样应先推进。
    pub fn uint64<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<RuntimeValue, C> {
        unary(
            &self.0,
            RuntimeTypeTag::RandomState,
            checkpoint,
            |state: &u64, _| {
                let mut result = text_buffer(MAX_SEED.len())?;
                write!(&mut result, "{}", mix(*state)).expect("已为 u64 的十进制输出预留缓冲区");
                Ok(RuntimeValue::Lint(result))
            },
        )
    }

    /// 读取混合结果的高 53 位，精确缩放到 [0, 1)。
    pub fn unit_float<C>(&self, checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<f64, C> {
        unary(
            &self.0,
            RuntimeTypeTag::RandomState,
            checkpoint,
            |state: &u64, _| {
                Ok(((mix(*state) >> 11) as f64) * f64::from_bits(0x3ca0_0000_0000_0000))
            },
        )
    }
}

/// SplitMix64 的混合置换。异或移位可逆，两次乘数均为奇数。
fn mix(state: u64) -> u64 {
    let word = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    word ^ (word >> 31)
}

/// 冻结随机向量、种子值域和强句柄回归。
#[cfg(test)]
#[path = "random_tests.rs"]
mod tests;
