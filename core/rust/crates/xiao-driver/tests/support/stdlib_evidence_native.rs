//! LLVM execution for draft stdlib evidence, with an explicit release Runtime.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use xiao_codegen_llvm::{CodegenOptions, TargetDescription, Toolchain};
use xiao_driver::{FrontendNativeDriver, FrontendRequest, NativeBuildRequest};

pub(super) struct NativeEvidence {
    target: TargetDescription,
    tools: Toolchain,
    root: PathBuf,
}

impl NativeEvidence {
    pub(super) fn new() -> Self {
        let required = |key| std::env::var_os(key).expect(key);
        let target = TargetDescription::host();
        assert_eq!(std::env::var("XIAO_TARGET_TRIPLE").unwrap(), target.triple);
        let tools = Toolchain::new(required("XIAO_CLANG"))
            .with_llvm_as(required("XIAO_LLVM_AS"))
            .with_llc(required("XIAO_LLC"))
            .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
            .probe_native_static_libraries("rustc", &target)
            .unwrap()
            .probe_versions()
            .unwrap();
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "xiao-27-stdlib-{}-{}",
            std::process::id(),
            stamp.as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        Self {
            target,
            tools,
            root,
        }
    }

    pub(super) fn build(&self, name: &str, source: &str, level: u8, capabilities: u64) -> PathBuf {
        let task = self.root.join(format!("{name}-o{level}"));
        fs::create_dir(&task).unwrap();
        let executable = task.join(format!("program{}", std::env::consts::EXE_SUFFIX));
        let request = NativeBuildRequest::new(
            FrontendRequest::from_text(source),
            self.target.clone(),
            self.tools.clone(),
            &executable,
        )
        .with_codegen_options(
            CodegenOptions::for_target(self.target.clone())
                .with_capabilities(capabilities)
                .unwrap()
                .with_optimization_level(level)
                .unwrap(),
        );
        FrontendNativeDriver::new()
            .build(&request)
            .unwrap_or_else(|error| panic!("{name} O{level}: {error:?}"));
        executable
    }

    pub(super) fn check(executable: &Path, expected: &[u8]) {
        let output = Command::new(executable)
            .current_dir(executable.parent().unwrap())
            .env_clear()
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{executable:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{executable:?}: {output:?}");
        assert_eq!(output.stdout, expected, "{executable:?}");
    }
}

impl Drop for NativeEvidence {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
