//! Bounded identity reads, sharing the build deadline instead of unbounded scans.
use super::failure;
use crate::Result;
use std::{io::Read, path::Path, time::Instant};

/// Cumulative count/read limits for one inventory or complete link-input identity.
pub(super) struct Budget {
    /// Shared build deadline; checked between entries and every read chunk.
    pub deadline: Instant,
    /// Entries or recursive nodes already visited.
    pub nodes: usize,
    /// Cumulative bytes read from actual inputs.
    pub bytes: u64,
    /// Maximum admitted entries or nodes.
    pub max_nodes: usize,
    /// Maximum cumulative actual input bytes.
    pub max_bytes: u64,
}
impl Budget {
    /// Reject exhausted count/byte limits or an expired build deadline.
    pub fn check(&self) -> Result<()> {
        if Instant::now() >= self.deadline
            || self.nodes > self.max_nodes
            || self.bytes > self.max_bytes
        {
            return Err(failure(7, "identity-resource-budget"));
        }
        Ok(())
    }
    /// Charge a visited node/entry before enumerating or reading its contents.
    pub fn node(&mut self) -> Result<()> {
        self.nodes = self
            .nodes
            .checked_add(1)
            .ok_or_else(|| failure(7, "identity-resource-budget"))?;
        self.check()
    }
    /// Read a regular file with chunk-level deadline and byte accounting.
    pub fn read(&mut self, path: &Path) -> Result<Vec<u8>> {
        self.check()?;
        if !std::fs::metadata(path)
            .map_err(|_| failure(3, "identity-input-read"))?
            .is_file()
        {
            return Err(failure(3, "identity-special-file"));
        }
        let mut file = std::fs::File::open(path).map_err(|_| failure(3, "identity-input-read"))?;
        let mut result = Vec::new();
        let mut native = false;
        let mut block = [0u8; 65536];
        loop {
            self.check()?;
            let n = file
                .read(&mut block)
                .map_err(|_| failure(3, "identity-input-read"))?;
            if n == 0 {
                break;
            }
            self.bytes = self
                .bytes
                .checked_add(n as u64)
                .ok_or_else(|| failure(7, "identity-resource-budget"))?;
            self.check()?;
            if result.is_empty() {
                native = path.extension().is_none_or(|e| e != "tbd")
                    && super::link_text::native_magic(&block[..n]);
            }
            if !native && result.len() + n > super::link_text::TEXT_BYTES {
                return Err(failure(7, "link-text-size"));
            }
            result.extend_from_slice(&block[..n]);
        }
        Ok(result)
    }
    /// Hash inventory files without holding the cumulative inventory in memory.
    pub fn digest(&mut self, path: &Path) -> Result<String> {
        use sha2::{Digest, Sha256};
        self.check()?;
        if !std::fs::metadata(path)
            .map_err(|_| failure(3, "identity-input-read"))?
            .is_file()
        {
            return Err(failure(3, "identity-special-file"));
        }
        let mut file = std::fs::File::open(path).map_err(|_| failure(3, "identity-input-read"))?;
        let mut hash = Sha256::new();
        let mut block = [0; 65536];
        loop {
            self.check()?;
            let n = file
                .read(&mut block)
                .map_err(|_| failure(3, "identity-input-read"))?;
            if n == 0 {
                break;
            }
            self.bytes = self
                .bytes
                .checked_add(n as u64)
                .ok_or_else(|| failure(7, "identity-resource-budget"))?;
            self.check()?;
            hash.update(&block[..n]);
        }
        Ok(format!("{:x}", hash.finalize()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_limits_and_expired_deadline_fail_closed() {
        let mut b = Budget {
            deadline: Instant::now() + std::time::Duration::from_secs(1),
            nodes: 0,
            bytes: 0,
            max_nodes: 1,
            max_bytes: 2,
        };
        b.node().unwrap();
        assert!(b.node().is_err());
        b.nodes = 0;
        b.deadline = Instant::now();
        assert!(b.check().is_err());
        let p = std::env::temp_dir().join(format!("xiao-budget-read-{}", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        b.deadline = Instant::now() + std::time::Duration::from_secs(1);
        assert!(b.read(&p).is_err());
        std::fs::remove_file(p).unwrap();
    }
}
