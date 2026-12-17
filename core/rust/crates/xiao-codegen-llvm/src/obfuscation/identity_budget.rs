//! Bounded identity reads, sharing the build deadline instead of unbounded scans.
use super::failure;
use crate::Result;
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path, time::Instant};

/// OBF-007 stage name for identity resource limits.
const RESOURCE_STAGE: &str = "identity-resource-budget";
/// Chunk size for bounded streaming file hashing.
const BLOCK_BYTES: usize = 64 * 1024;
/// Maximum filesystem probes for one identity budget.
const MAX_LOOKUPS: usize = 65_536;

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
    lookups: usize,
}
impl Budget {
    /// 建立共享截止时间、节点数与字节上限的预算。
    pub fn new(deadline: Instant, max_nodes: usize, max_bytes: u64) -> Self {
        Self {
            deadline,
            nodes: 0,
            bytes: 0,
            max_nodes,
            max_bytes,
            lookups: 0,
        }
    }

    /// 建立链接输入/脚本图共享的默认预算（4096 节点/512MiB）。
    pub fn link_inputs(deadline: Instant) -> Self {
        Self::new(deadline, 4096, 512 * 1024 * 1024)
    }

    /// Reject exhausted count/byte limits or an expired build deadline.
    pub fn check(&self) -> Result<()> {
        if Instant::now() >= self.deadline
            || self.nodes > self.max_nodes
            || self.bytes > self.max_bytes
        {
            return Err(failure(7, RESOURCE_STAGE));
        }
        Ok(())
    }
    /// Charge a visited node/entry before enumerating or reading its contents.
    pub fn node(&mut self) -> Result<()> {
        self.nodes = self
            .nodes
            .checked_add(1)
            .ok_or_else(|| failure(7, RESOURCE_STAGE))?;
        self.check()
    }

    /// Bound filesystem probes even when a referenced name cannot be found.
    pub fn lookup(&mut self) -> Result<()> {
        self.check()?;
        if self.lookups >= MAX_LOOKUPS {
            return Err(failure(7, RESOURCE_STAGE));
        }
        self.lookups += 1;
        Ok(())
    }

    /// Bind native validation and parsing to the same bytes used for SHA-256.
    pub fn read(&mut self, path: &Path, text_hint: bool) -> Result<(Vec<u8>, String)> {
        let mut bytes = Vec::new();
        let mut native = false;
        let digest = self.hash_file(path, |chunk| {
            if bytes.is_empty() {
                native = !text_hint && super::link_text::native_magic(chunk);
            }
            if !native && bytes.len() + chunk.len() > super::link_text::TEXT_BYTES {
                return Err(failure(7, "link-text-size"));
            }
            bytes.extend_from_slice(chunk);
            Ok(())
        })?;
        Ok((bytes, digest))
    }

    /// Hash inventory files without accumulating file content in memory.
    pub fn digest(&mut self, path: &Path) -> Result<String> {
        self.hash_file(path, |_| Ok(()))
    }

    fn hash_file(
        &mut self,
        path: &Path,
        mut consume: impl FnMut(&[u8]) -> Result<()>,
    ) -> Result<String> {
        self.check()?;
        let metadata = std::fs::metadata(path).map_err(|_| failure(3, "identity-input-read"))?;
        self.check()?;
        if !metadata.is_file() {
            return Err(failure(3, "identity-special-file"));
        }
        if metadata.len() > self.max_bytes - self.bytes {
            return Err(failure(7, RESOURCE_STAGE));
        }
        let mut file = File::open(path).map_err(|_| failure(3, "identity-input-read"))?;
        self.check()?;
        let opened = file
            .metadata()
            .map_err(|_| failure(3, "identity-input-read"))?;
        self.check()?;
        if !opened.is_file() {
            return Err(failure(3, "identity-special-file"));
        }
        if opened.len() > self.max_bytes - self.bytes {
            return Err(failure(7, RESOURCE_STAGE));
        }
        let mut hash = Sha256::new();
        let mut block = [0; BLOCK_BYTES];
        loop {
            self.check()?;
            let remaining = (self.max_bytes - self.bytes).min(BLOCK_BYTES as u64) as usize;
            if remaining == 0 {
                // Probe one byte at the quota boundary so pseudo-files or growth
                // after the metadata snapshot cannot yield a truncated hash.
                let mut probe = [0u8; 1];
                let read = file
                    .read(&mut probe)
                    .map_err(|_| failure(3, "identity-input-read"))?;
                if read == 0 {
                    break;
                }
                return Err(failure(7, RESOURCE_STAGE));
            }
            let n = file
                .read(&mut block[..remaining])
                .map_err(|_| failure(3, "identity-input-read"))?;
            self.bytes += n as u64;
            self.check()?;
            if n == 0 {
                break;
            }
            consume(&block[..n])?;
            hash.update(&block[..n]);
        }
        self.check()?;
        Ok(format!("{:x}", hash.finalize()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_limits_and_expired_deadline_fail_closed() {
        let mut b = Budget::new(Instant::now() + std::time::Duration::from_secs(1), 1, 2);
        b.node().unwrap();
        assert!(b.node().is_err());
        b.nodes = 0;
        b.deadline = Instant::now();
        assert!(b.check().is_err());
        let p = std::env::temp_dir().join(format!("xiao-budget-read-{}", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        b.deadline = Instant::now() + std::time::Duration::from_secs(1);
        assert!(b.read(&p, false).is_err());
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn exact_byte_limit_hashes_all_chunks_and_rejects_the_next_file_before_read() {
        let stage = super::super::Staging::new(&std::env::temp_dir().join("budget.exe")).unwrap();
        let bytes = vec![42; BLOCK_BYTES + 1];
        let path = stage.0.join("input");
        std::fs::write(&path, &bytes).unwrap();
        let mut budget = Budget::new(
            Instant::now() + std::time::Duration::from_secs(30),
            2,
            bytes.len() as u64,
        );
        assert_eq!(budget.digest(&path).unwrap(), super::super::digest(&bytes));
        assert!(matches!(
            budget.digest(&path),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: RESOURCE_STAGE
            })
        ));
        assert_eq!(budget.bytes, bytes.len() as u64);
        std::fs::write(path, b"").unwrap();
        assert_eq!(
            budget.digest(&stage.0.join("input")).unwrap(),
            super::super::digest(b"")
        );
    }

    /// Verify the quota boundary probes EOF instead of trusting metadata length.
    #[test]
    fn quota_boundary_probes_eof_for_zero_length_metadata_files() {
        #[cfg(target_os = "linux")]
        {
            let path = Path::new("/proc/self/cmdline");
            let mut budget = Budget::new(Instant::now() + std::time::Duration::from_secs(5), 2, 1);
            assert!(matches!(
                budget.digest(path),
                Err(crate::CodegenError::Obfuscation {
                    code: "X11-CLI-OBF-007",
                    stage: RESOURCE_STAGE
                })
            ));
        }
        #[cfg(not(target_os = "linux"))]
        {
            let mut budget = Budget::new(Instant::now() + std::time::Duration::from_secs(5), 2, 1);
            let p = std::env::temp_dir().join(format!("xiao-budget-eof-{}", std::process::id()));
            std::fs::write(&p, b"a").unwrap();
            assert_eq!(budget.digest(&p).unwrap().len(), 64);
            std::fs::remove_file(p).unwrap();
        }
    }

    #[test]
    fn lookup_budget_rejects_an_extra_probe() {
        let mut budget = Budget::link_inputs(Instant::now() + std::time::Duration::from_secs(30));
        budget.lookups = MAX_LOOKUPS - 1;
        budget.lookup().unwrap();
        assert!(matches!(
            budget.lookup(),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: RESOURCE_STAGE
            })
        ));
    }
}
