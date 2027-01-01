//! RFC 6455 §5–8。先校验方向、最短长度与累计长度，再读入载荷。

use super::{Budget, Error, Socket, Wait, protocol, random};
use xiao_runtime::component_support::values::{CHECKPOINT_BYTES, Failure, Result};

/// 单个数据帧的载荷上限。
const FRAME: usize = 64 * 1024;
/// 重组后单条文本或二进制消息的载荷上限。
pub(super) const MESSAGE: usize = 128 * 1024;
/// Ping、Pong 和 Close 的载荷上限。
pub(super) const CONTROL: usize = 125;
/// 每条消息包含的首帧和续帧总数上限。
const FRAGMENTS: usize = 1024;

impl Socket {
    /// 按帧上限拆分消息，每帧使用新的客户端掩码。
    pub(super) fn send<C>(
        &mut self,
        opcode: u8,
        payload: &[u8],
        mask: u64,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        let mut rest = payload;
        let mut op = opcode;
        loop {
            let (part, tail) = rest.split_at(rest.len().min(FRAME));
            let key = random::<4, _>(mask, budget)?;
            let mut head = [0; 14];
            head[0] = op | if tail.is_empty() { 0x80 } else { 0 };
            let offset = match part.len() {
                n @ 0..=125 => {
                    head[1] = 0x80 | n as u8;
                    2
                }
                n @ 126..=65535 => {
                    head[1] = 0xfe;
                    head[2..4].copy_from_slice(&(n as u16).to_be_bytes());
                    4
                }
                n => {
                    head[1] = 0xff;
                    head[2..10].copy_from_slice(&(n as u64).to_be_bytes());
                    10
                }
            };
            head[offset..offset + 4].copy_from_slice(&key);
            self.stream.write(&head[..offset + 4], &[], wait, budget)?;
            let mut masked = [0; CHECKPOINT_BYTES];
            for (chunk, bytes) in part.chunks(CHECKPOINT_BYTES).enumerate() {
                for (i, &byte) in bytes.iter().enumerate() {
                    masked[i] = byte ^ key[(chunk * CHECKPOINT_BYTES + i) % 4];
                }
                self.stream
                    .write(&masked[..bytes.len()], &[], wait, budget)?;
            }
            if tail.is_empty() {
                return Ok(());
            }
            rest = tail;
            op = 0;
        }
    }

    /// 先消费 Upgrade 之后预读的字节，再按同一预算完成读取。
    fn exact<C>(
        &mut self,
        mut out: &mut [u8],
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        let n = (self.pending.len() - self.pos).min(out.len());
        out[..n].copy_from_slice(&self.pending[self.pos..self.pos + n]);
        self.pos += n;
        out = &mut out[n..];
        while !out.is_empty() {
            let size = out.len().min(protocol::IO_STEP);
            let n = self.stream.read(&mut out[..size], wait, budget)?;
            if n == 0 {
                return Err(Error::Io.into());
            }
            out = &mut out[n..];
        }
        Ok(())
    }

    /// 读取线上长度，交给调用方校验最短编码及限额。
    fn length<C>(&mut self, size: u8, wait: &Wait, budget: &mut Budget<'_, C>) -> Result<u64, C> {
        let mut bytes = [0; 8];
        match size {
            126 => self.exact(&mut bytes[6..], wait, budget)?,
            127 => self.exact(&mut bytes, wait, budget)?,
            _ => return Ok(size.into()),
        }
        Ok(u64::from_be_bytes(bytes))
    }

    /// 返回 [opcode, payload...]；控制帧不会覆盖正在组装的数据消息。
    pub(super) fn receive<'a, C>(
        &'a mut self,
        control: &'a mut [u8; CONTROL + 1],
        closing: bool,
        mask: u64,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<&'a [u8], C> {
        // RFC 6455 §7.1.7：已升级时尽力通知一次；不等待回包，不掩盖控制中断。
        let reject = |socket: &mut Self, code: u16, budget: &mut Budget<'_, C>| {
            if !closing
                && let Err(Failure::Interrupted(reason)) =
                    socket.send(8, &code.to_be_bytes(), mask, wait, budget)
            {
                return Err(Failure::Interrupted(reason));
            }
            Err(if code == 1009 {
                Error::Limit
            } else {
                Error::Protocol
            }
            .into())
        };
        loop {
            budget.check()?;
            let mut header = [0; 2];
            self.exact(&mut header, wait, budget)?;
            let [first, size] = header;
            let fin = first & 0x80 != 0;
            let op = first & 15;
            if first & 0x70 != 0 || size & 0x80 != 0 || !matches!(op, 0..=2 | 8..=10) {
                return reject(self, 1002, budget);
            }
            if op >= 8 {
                if !fin || usize::from(size) > CONTROL || (op == 8 && size == 1) {
                    return reject(self, 1002, budget);
                }
                let end = 1 + usize::from(size);
                control[0] = op;
                self.exact(&mut control[1..end], wait, budget)?;
                let payload = &control[1..end];
                if op == 8 {
                    if let Err(code) = validate_close(payload) {
                        return reject(self, code, budget);
                    }
                    if !closing {
                        self.send(8, payload, mask, wait, budget)?;
                    }
                    return Ok(&control[..end]);
                }
                if op == 9 {
                    self.send(10, payload, mask, wait, budget)?;
                }
                if !closing {
                    return Ok(&control[..end]);
                }
                continue;
            }
            if (op == 0) == (self.fragments == 0) {
                return reject(self, 1002, budget);
            }
            if op != 0 {
                self.message.clear();
                self.message.push(op);
            }
            let n = self.length(size, wait, budget)?;
            if (size == 126 && n < 126) || (size == 127 && !(65536..=i64::MAX as u64).contains(&n))
            {
                return reject(self, 1002, budget);
            }
            self.fragments += 1;
            if n > FRAME as u64
                || self.fragments > FRAGMENTS
                || self.message.len() + n as usize > MESSAGE + 1
            {
                return reject(self, 1009, budget);
            }
            let mut message = std::mem::take(&mut self.message);
            let start = message.len();
            message.resize(start + n as usize, 0);
            self.exact(&mut message[start..], wait, budget)?;
            self.message = message;
            if fin {
                if self.message[0] == 1 && std::str::from_utf8(&self.message[1..]).is_err() {
                    return reject(self, 1007, budget);
                }
                self.fragments = 0;
                if !closing {
                    return Ok(&self.message);
                }
            }
        }
    }
}

/// 校验服务端关闭码及 UTF-8 原因，返回应通知对端的失败状态码。
fn validate_close(bytes: &[u8]) -> std::result::Result<(), u16> {
    if bytes.is_empty() {
        return Ok(());
    }
    let code = u16::from_be_bytes([bytes[0], bytes[1]]);
    // 1010 只允许客户端在需要扩展时发送。
    if !matches!(code, 1000..=1003 | 1007..=1009 | 1011..=1014 | 3000..=4999) {
        return Err(1002);
    }
    if std::str::from_utf8(&bytes[2..]).is_err() {
        return Err(1007);
    }
    Ok(())
}
