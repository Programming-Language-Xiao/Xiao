//! 内存与可寻址文件共用的有界字节读写。

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::budget::{Buffer, CHUNK, Call, add, bound};
use super::{Error, Result, host};
use crate::RuntimeValue;
use host::io_error;

/// 输入来源统一支持有界的偏移读取。
pub(super) enum Source<'a> {
    Bytes(&'a [u8]),
    Values(&'a [RuntimeValue]),
    File(File),
}

/// 同一归档或源文件的一次读取，记录打开时观测到的长度。
pub(super) struct Input<'a> {
    source: Source<'a>,
    /// 声明范围读取的 EOF 边界。
    pub len: usize,
}

impl<'a> Input<'a> {
    /// 借读已经校验的紧凑字节。
    pub fn bytes(bytes: &'a [u8]) -> Self {
        Self {
            source: Source::Bytes(bytes),
            len: bytes.len(),
        }
    }

    /// 借读语言数组并在复制时检查字节值。
    pub fn values(values: &'a [RuntimeValue]) -> Self {
        Self {
            source: Source::Values(values),
            len: values.len(),
        }
    }

    /// 按句柄检查文件类型和到达额度前的对象大小。
    pub fn open<C>(path: &Path, max: usize, call: &mut Call<'_, '_, C>) -> Result<Self, C> {
        let file = call
            .host(|| host::open_input(path))?
            .map_err(|error| io_error("打开归档输入", error))?;
        let metadata = call
            .host(|| file.metadata())?
            .map_err(|error| io_error("读取归档输入信息", error))?;
        if !host::ordinary_file(&file, &metadata, call)? {
            return Err(Error::Unsupported.into());
        }
        let len = usize::try_from(metadata.len()).map_err(|_| Error::Limit("文件输入字节"))?;
        bound(len, max, "文件输入字节")?;
        Ok(Self {
            source: Source::File(file),
            len,
        })
    }

    /// 完成采样时再检查同一打开文件的长度。
    pub fn finish<C>(&self, call: &mut Call<'_, '_, C>) -> Result<(), C> {
        if let Source::File(file) = &self.source {
            let length = call
                .host(|| file.metadata())?
                .map_err(|error| io_error("检查归档输入长度", error))?
                .len();
            if length != self.len as u64 {
                return Err(io_error("归档输入长度变化", io::ErrorKind::InvalidData.into()).into());
            }
        }
        Ok(())
    }

    /// 有界地填满输出片，每次读取及字节转换都计入工作量。
    pub fn read<C>(
        &mut self,
        offset: usize,
        out: &mut [u8],
        call: &mut Call<'_, '_, C>,
    ) -> Result<(), C> {
        let end = offset
            .checked_add(out.len())
            .filter(|end| *end <= self.len)
            .ok_or(Error::Truncated)?;
        match &mut self.source {
            Source::File(file) => {
                if out.is_empty() {
                    return Ok(());
                }
                call.host(|| file.seek(SeekFrom::Start(offset as u64)))?
                    .map_err(|error| io_error("定位归档输入", error))?;
                for chunk in out.chunks_mut(CHUNK) {
                    let mut rest = chunk;
                    while !rest.is_empty() {
                        let count = call
                            .host(|| {
                                #[cfg(test)]
                                host::faults::check(host::faults::Step::Read)?;
                                file.read(rest)
                            })?
                            .map_err(|error| io_error("读取归档输入", error))?;
                        if count == 0 {
                            return Err(io_error(
                                "读取归档输入",
                                io::ErrorKind::UnexpectedEof.into(),
                            )
                            .into());
                        }
                        call.work(count)?;
                        rest = &mut rest[count..];
                    }
                }
            }
            Source::Bytes(bytes) => {
                for (destination, source) in
                    out.chunks_mut(CHUNK).zip(bytes[offset..end].chunks(CHUNK))
                {
                    call.work(source.len())?;
                    destination.copy_from_slice(source);
                }
            }
            Source::Values(values) => {
                call.work(out.len())?;
                for (slot, value) in out.iter_mut().zip(&values[offset..end]) {
                    *slot = byte(value)?;
                    call.node()?;
                }
            }
        }
        Ok(())
    }

    /// 在固定栈空间内读取一个记录字段或头部。
    pub fn fixed<const N: usize, C>(
        &mut self,
        offset: usize,
        call: &mut Call<'_, '_, C>,
    ) -> Result<[u8; N], C> {
        let mut bytes = [0; N];
        self.read(offset, &mut bytes, call)?;
        Ok(bytes)
    }
}

/// 将单个整数槽转换为合法的归档字节。
pub(super) fn byte(value: &RuntimeValue) -> crate::RuntimeResult<u8> {
    match value {
        RuntimeValue::Int(value) => u8::try_from(*value).map_err(|_| Error::InvalidArgument.into()),
        value => Err(crate::RuntimeError::type_mismatch("int", value.type_name())),
    }
}

/// 按调用模式选择字节缓冲或同目录暂存文件。
enum Sink<'a, 'm> {
    Memory(Buffer<'m, u8>),
    File(&'a mut File),
}

/// 在发布前接收受限、可回填的归档或提取结果。
pub(super) struct Output<'a, 'm> {
    sink: Sink<'a, 'm>,
    /// 已经追加的内容长度，回填保持该长度。
    pub len: usize,
    limit: usize,
}

impl<'a, 'm> Output<'a, 'm> {
    /// 在调用预算内收集内存结果。
    pub fn memory(memory: &'m super::budget::Memory, limit: usize) -> Self {
        Self {
            sink: Sink::Memory(Buffer::new(memory)),
            len: 0,
            limit,
        }
    }

    /// 把结果直接写进当前独占的暂存句柄。
    pub fn file(file: &'a mut File, limit: usize) -> Self {
        Self {
            sink: Sink::File(file),
            len: 0,
            limit,
        }
    }

    /// 先检查写入终点，再分块追加并累计工作量。
    pub fn append<C>(&mut self, bytes: &[u8], call: &mut Call<'_, 'm, C>) -> Result<(), C> {
        let end = add(self.len, bytes.len(), self.limit, "归档或提取输出字节")?;
        for chunk in bytes.chunks(CHUNK) {
            call.work(chunk.len())?;
            match &mut self.sink {
                Sink::Memory(buffer) => buffer.extend(chunk, self.limit)?,
                Sink::File(file) => write(file, chunk, call)?,
            }
        }
        self.len = end;
        Ok(())
    }

    /// 到达上限后只留一字节固定 scratch 探测空间。
    pub fn probe_room(&self) -> usize {
        (self.limit - self.len + 1).min(CHUNK)
    }

    /// 在已写范围内回填 ZIP 本地头并恢复追加偏移。
    pub fn patch<C>(
        &mut self,
        offset: usize,
        bytes: &[u8],
        call: &mut Call<'_, 'm, C>,
    ) -> Result<(), C> {
        let end = offset
            .checked_add(bytes.len())
            .filter(|end| *end <= self.len)
            .ok_or(Error::InvalidData)?;
        call.work(bytes.len())?;
        match &mut self.sink {
            Sink::Memory(buffer) => buffer[offset..end].copy_from_slice(bytes),
            Sink::File(file) => {
                call.host(|| file.seek(SeekFrom::Start(offset as u64)))?
                    .map_err(|error| io_error("定位归档输出", error))?;
                write(file, bytes, call)?;
                call.host(|| file.seek(SeekFrom::Start(self.len as u64)))?
                    .map_err(|error| io_error("恢复归档输出位置", error))?;
            }
        }
        Ok(())
    }

    /// 内存操作转出字节缓冲及其额度凭据。
    pub fn into_bytes(self) -> Buffer<'m, u8> {
        match self.sink {
            Sink::Memory(bytes) => bytes,
            Sink::File(_) => unreachable!("归档内存输出"),
        }
    }
}

/// 逐次检查宿主写入，直到整个有界片段写完。
fn write<C>(file: &mut File, mut bytes: &[u8], call: &mut Call<'_, '_, C>) -> Result<(), C> {
    while !bytes.is_empty() {
        let count = call
            .host(|| {
                #[cfg(test)]
                host::faults::check(host::faults::Step::Write)?;
                file.write(bytes)
            })?
            .map_err(|error| io_error("写入归档暂存", error))?;
        if count == 0 {
            return Err(io_error("写入归档暂存", io::ErrorKind::WriteZero.into()).into());
        }
        bytes = &bytes[count..];
    }
    Ok(())
}
