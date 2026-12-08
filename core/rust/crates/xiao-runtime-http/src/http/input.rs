//! 在 HTTP 内核自己的预检与期限内借读发送参数。

use xiao_runtime::RuntimeValue;

/// 业务头在预检和编码时逐行借读。
#[derive(Clone, Copy)]
pub(crate) enum HeaderInput<'a> {
    Values(&'a [RuntimeValue]),
    #[cfg(test)]
    Pairs(&'a [(&'a str, &'a str)]),
}

/// 发送时借读整数数组，在线路编码前检查每个元素。
#[derive(Clone, Copy)]
pub(crate) enum BodyInput<'a> {
    Values(&'a [RuntimeValue]),
    #[cfg(test)]
    Bytes(&'a [u8]),
}

#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
/// 仅已接入的宿主需要线上的字段和字节转换。
mod host_inputs {
    use super::{BodyInput, HeaderInput, RuntimeValue};
    use std::borrow::Cow;
    use std::sync::{Arc, atomic::AtomicUsize};

    use xiao_runtime::RuntimeError;
    use xiao_runtime::component_support::values::{CHECKPOINT_NODES, Result};

    use super::super::budget::Budget;
    use super::super::limits::Memory;
    use super::super::{Error, allocate};

    impl HeaderInput<'_> {
        /// 读取逻辑字段或正文的长度。
        pub(in crate::http) fn len(self) -> usize {
            match self {
                Self::Values(rows) => rows.len(),
                #[cfg(test)]
                Self::Pairs(rows) => rows.len(),
            }
        }

        /// 嵌套数组元素在当前行的字段预检前检查。
        pub(in crate::http) fn field<T, C>(
            self,
            index: usize,
            use_field: impl FnOnce(&str, &str) -> Result<T, C>,
        ) -> Result<T, C> {
            match self {
                Self::Values(rows) => {
                    let RuntimeValue::Array(row) = &rows[index] else {
                        return Err(
                            RuntimeError::type_mismatch("[str]", rows[index].type_name()).into(),
                        );
                    };
                    row.with_elements(|values| {
                        let [name, value] = values else {
                            return Err(Error::InvalidInput.into());
                        };
                        let (RuntimeValue::Str(name), RuntimeValue::Str(value)) = (name, value)
                        else {
                            return Err(RuntimeError::type_mismatch("str", "HTTP 头字段").into());
                        };
                        name.with_str(|name| value.with_str(|value| use_field(name, value)))??
                    })?
                }
                #[cfg(test)]
                Self::Pairs(rows) => {
                    let (name, value) = rows[index];
                    use_field(name, value)
                }
            }
        }
    }

    impl<'a> BodyInput<'a> {
        /// 读取逻辑字段或正文的长度。
        pub(in crate::http) fn len(self) -> usize {
            match self {
                Self::Values(bytes) => bytes.len(),
                #[cfg(test)]
                Self::Bytes(bytes) => bytes.len(),
            }
        }

        /// 检查正文是否为空。
        pub(in crate::http) fn is_empty(self) -> bool {
            self.len() == 0
        }

        /// 按冻结字节范围检查数组值，逐段检查期限。
        pub(in crate::http) fn validate<C>(self, budget: &mut Budget<'_, C>) -> Result<(), C> {
            match self {
                Self::Values(values) => {
                    for chunk in values.chunks(CHECKPOINT_NODES) {
                        budget.check()?;
                        for value in chunk {
                            let RuntimeValue::Int(byte) = value else {
                                return Err(
                                    RuntimeError::type_mismatch("int", value.type_name()).into()
                                );
                            };
                            if u8::try_from(*byte).is_err() {
                                return Err(Error::InvalidInput.into());
                            }
                        }
                    }
                    Ok(())
                }
                #[cfg(test)]
                Self::Bytes(_) => Ok(()),
            }
        }

        /// 在额度内将已检查的整数数组转换成线上的字节。
        pub(in crate::http) fn prepare<C>(
            self,
            allocated: &Arc<AtomicUsize>,
            budget: &mut Budget<'_, C>,
        ) -> Result<(Cow<'a, [u8]>, Option<Memory>), C> {
            match self {
                Self::Values(values) => {
                    let memory = budget
                        .result(Memory::reserve(allocated, values.len()).map_err(Into::into))?;
                    let mut bytes = budget.result(allocate(values.len()).map_err(Into::into))?;
                    for chunk in values.chunks(CHECKPOINT_NODES) {
                        budget.check()?;
                        bytes.extend(chunk.iter().map(|value| match value {
                            RuntimeValue::Int(byte) => *byte as u8,
                            _ => unreachable!("正文已预检"),
                        }));
                    }
                    Ok((Cow::Owned(bytes), Some(memory)))
                }
                #[cfg(test)]
                Self::Bytes(bytes) => Ok((Cow::Borrowed(bytes), None)),
            }
        }
    }
}
