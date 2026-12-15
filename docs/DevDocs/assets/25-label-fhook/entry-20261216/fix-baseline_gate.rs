use std::{fs,path::PathBuf};
use xiao_driver::{FrontendCompiler,FrontendRequest};
use xiao_codegen_llvm::{BuildRequest,CodegenOptions,NativeBuild,TargetDescription,Toolchain};
#[test]
fn baseline_project_module_o1_gate() {
 let root=std::env::temp_dir().join(format!("xiao-baseline-module-{}",std::process::id()));fs::create_dir_all(&root).unwrap();
 fs::write(root.join("dep.xiao"),"x = 1\n").unwrap();let input=root.join("main.xiao");fs::write(&input,"def f() -> int\n    return 1\nprint(f())\n").unwrap();
 let mut request=FrontendRequest::from_file(&input).unwrap();request.context.project_root=Some(root.clone());let artifact=FrontendCompiler::new().compile(&request).unwrap();
 let target=TargetDescription::host();let toolchain=Toolchain::new(std::env::var_os("XIAO_CLANG").unwrap()).with_llvm_as(std::env::var_os("XIAO_LLVM_AS").unwrap()).with_llc(std::env::var_os("XIAO_LLC").unwrap()).with_runtime_library(std::env::var_os("XIAO_RUNTIME_LIBRARY").unwrap()).probe_native_static_libraries(std::env::var_os("RUSTC").unwrap_or_else(||"rustc".into()),&target).unwrap();
 let mut options=CodegenOptions::for_target(target.clone());options.optimization_level=1;
 let result=NativeBuild::new().build(&BuildRequest::new(artifact.ir,target,toolchain,root.join("app")).with_options(options));
 println!("baseline NativeBuild O1: {result:?}");assert!(matches!(result, Err(xiao_codegen_llvm::CodegenError::ArtifactVerification{message,..}) if message.contains("weak")));
}

