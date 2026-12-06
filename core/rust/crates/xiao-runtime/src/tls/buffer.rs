//! 有界擦除队列和 TLS 记录分帧。

use std::collections::VecDeque;
use std::io::{self, Write};
use std::mem;

use zeroize::Zeroize;

use super::{Abort, QUEUE_BYTES};
use crate::crypto::{byte_value, reserve};
use crate::operation_control::{Control, Result};
use crate::{RuntimeResult, RuntimeValue};

/// TLS 记录头包含类型、传统版本与长度。
const HEADER_BYTES: usize = 5;
/// TLS 1.3 加密记录统一使用的外层内容类型。
const APPLICATION_DATA: u8 = 23;
/// 不含填充的记录头、内层类型和认证标签开销。
pub(super) const RECORD_OVERHEAD: usize = HEADER_BYTES + 1 + 16;
/// RFC 8446 的 TLSCiphertext 长度上界，含 AEAD 扩展和填充。
const CIPHERTEXT_PAYLOAD_MAX: usize = (1 << 14) + 256;
/// 一条入站记录的最大暂存空间，含记录头。
pub(super) const RECORD_BYTES: usize = HEADER_BYTES + CIPHERTEXT_PAYLOAD_MAX;

/// 从完整记录头读取含头长度。
fn record_len(header: &[u8]) -> usize {
    HEADER_BYTES + usize::from(u16::from_be_bytes([header[3], header[4]]))
}

/// 暂存一个未交给引擎的记录。跨 feed 的残片也留在这一块预分配内存。
#[derive(Default)]
pub(super) struct Record(Vec<u8>);

impl Record {
    /// 一次预分配最长合法记录所需空间。
    pub(super) fn allocate() -> RuntimeResult<Self> {
        Ok(Self(reserve(RECORD_BYTES, "无法分配 TLS 入站记录缓冲区")?))
    }

    /// 判断有无尚未处理的记录字节。
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// 借读现有记录，供引擎和边界检查使用。
    pub(super) fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// 只看固定头和长度，计算整片最多可生成的应用明文。
    pub(super) fn preview<C>(
        &self,
        input: &[RuntimeValue],
        control: &mut Control<'_, C>,
    ) -> Result<Preview, C> {
        let mut start = 0;
        let end = self.0.len() + input.len();
        let at = |index| -> RuntimeResult<u8> {
            match self.0.get(index) {
                Some(&byte) => Ok(byte),
                None => byte_value(&input[index - self.0.len()]),
            }
        };
        let mut preview = Preview {
            first_bytes: input.len(),
            plaintext: 0,
            complete: false,
        };
        while end - start >= HEADER_BYTES {
            let header = [at(start)?, 0, 0, at(start + 3)?, at(start + 4)?];
            let size = record_len(&header);
            if start == 0 {
                preview.first_bytes = size.min(end).saturating_sub(self.0.len());
            }
            if size > RECORD_BYTES || size > end - start {
                break;
            }
            if header[0] == APPLICATION_DATA {
                preview.plaintext += size.saturating_sub(RECORD_OVERHEAD);
            }
            preview.complete = true;
            start += size;
            control.node()?;
        }
        Ok(preview)
    }

    /// 接收至单条记录结束，保留调用片段的后续字节。
    pub(super) fn append(&mut self, input: &mut &[u8]) -> std::result::Result<bool, Abort> {
        self.append_until(input, HEADER_BYTES);
        if self.0.len() < HEADER_BYTES {
            return Ok(false);
        }
        let size = record_len(&self.0);
        if size > RECORD_BYTES {
            return Err(Abort::Protocol);
        }
        self.append_until(input, size);
        Ok(self.0.len() == size)
    }

    /// 只拷贝至指定边界，剩余字节留给后续记录。
    fn append_until(&mut self, input: &mut &[u8], size: usize) {
        let count = size.saturating_sub(self.0.len()).min(input.len());
        self.0.extend_from_slice(&input[..count]);
        *input = &input[count..];
    }

    /// 擦除已初始化字节，保留分配供后续记录使用。
    pub(super) fn clear(&mut self) {
        self.0.as_mut_slice().zeroize();
        #[cfg(test)]
        super::tests::observe_wipe(&self.0);
        self.0.clear();
    }
}

/// 记录首界和整片可能占用的明文空间。
pub(super) struct Preview {
    pub(super) first_bytes: usize,
    pub(super) plaintext: usize,
    pub(super) complete: bool,
}

impl Drop for Record {
    /// 擦除关闭、失败或销毁时仍在缓冲的残片。
    fn drop(&mut self) {
        self.clear();
    }
}

/// 每个方向预分配固定容量，消费或丢弃前擦除已初始化槽。
#[derive(Default)]
pub(super) struct Queue(VecDeque<u8>);

impl Queue {
    /// 一次预分配队列容量，避免搬移已入队的数据。
    pub(super) fn allocate() -> RuntimeResult<Self> {
        Ok(Self(VecDeque::from(reserve(
            QUEUE_BYTES,
            "无法分配 TLS 队列",
        )?)))
    }

    /// 返回当前尚未交付的字节数。
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    /// 返回在队列限额内可接纳的字节数。
    pub(super) fn room(&self) -> usize {
        QUEUE_BYTES - self.len()
    }

    /// 整片入队，超限时保持原队列。
    pub(super) fn append(&mut self, data: &[u8]) -> std::result::Result<(), Abort> {
        if data.len() > self.room() {
            return Err(Abort::Limit);
        }
        self.0.extend(data);
        Ok(())
    }

    /// 准备可擦除的结果槽，提交前保留原队首。
    pub(super) fn stage<C>(
        &self,
        count: usize,
        control: &mut Control<'_, C>,
    ) -> Result<PendingOutput, C> {
        let mut result = PendingOutput(reserve(count, "无法分配 TLS 结果槽")?);
        for &byte in self.0.iter().take(count) {
            result.0.push(RuntimeValue::Int(i64::from(byte)));
            control.node()?;
        }
        Ok(result)
    }

    /// 擦除并移出队首，处理环形缓冲的两个连续区间。
    pub(super) fn consume(&mut self, count: usize) {
        let (first, second) = self.0.as_mut_slices();
        let boundary = count.min(first.len());
        first[..boundary].zeroize();
        second[..count - boundary].zeroize();
        #[cfg(test)]
        {
            super::tests::observe_wipe(&first[..boundary]);
            super::tests::observe_wipe(&second[..count - boundary]);
        }
        self.0.drain(..count);
    }

    /// 以指定方向的剩余额度限制本次引擎输出。
    pub(super) fn writer(&mut self, limit: usize) -> QueueWriter<'_> {
        QueueWriter { queue: self, limit }
    }
}

impl Drop for Queue {
    /// 擦除未交付数据后释放队列。
    fn drop(&mut self) {
        self.consume(self.len());
    }
}

/// rustls 的写端只接到受容量和剩余额度约束的内存队列。
pub(super) struct QueueWriter<'a> {
    queue: &'a mut Queue,
    limit: usize,
}

impl Write for QueueWriter<'_> {
    /// 按剩余额度接纳完整记录并扣减本次可写预算。
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit || self.queue.append(bytes).is_err() {
            return Err(io::ErrorKind::WriteZero.into());
        }
        self.limit -= bytes.len();
        Ok(bytes.len())
    }

    /// 写入即时完成，冲刷操作无需等待。
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// 中断前已填的结果槽由 Runtime 擦除，交付后由调用方持有。
pub(super) struct PendingOutput(Vec<RuntimeValue>);

impl PendingOutput {
    /// 通过最终检查点后移交结果缓冲的所有权。
    pub(super) fn release(mut self) -> Vec<RuntimeValue> {
        mem::take(&mut self.0)
    }
}

impl Drop for PendingOutput {
    /// 在释放未发布结果前擦除已经转换的整数槽。
    fn drop(&mut self) {
        for value in &mut self.0 {
            if let RuntimeValue::Int(byte) = value {
                byte.zeroize();
            }
        }
        #[cfg(test)]
        super::tests::observe_output_wipe(&self.0);
    }
}
