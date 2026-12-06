//! 生产 VM 性能采样使用的预编译标准库视图。

use std::collections::BTreeMap;
use xiao_vm::{CompiledModule, ExecutableModule, ModuleLoader};

/// 为 VM 采样预编译的标准库模块集合。
#[derive(Debug)]
pub struct VmModules(BTreeMap<&'static str, ExecutableModule>);

impl VmModules {
    /// 在计时前编译本负载请求的标准库模块。
    pub fn prepare(names: impl IntoIterator<Item = &'static str>) -> Self {
        let loader = xiao_driver::standard_library_module_loader();
        Self(
            names
                .into_iter()
                .map(|name| (name, loader.load(name).unwrap().unwrap()))
                .collect(),
        )
    }
}

impl ModuleLoader for VmModules {
    /// 判断模块是否为标准库或已预编译模块。
    fn contains(&self, identity: &str) -> bool {
        identity == "stdlib" || self.0.contains_key(identity)
    }

    /// 拒绝动态编译；采样只使用预编译模块。
    fn compile(&self, identity: &str) -> Result<Option<CompiledModule>, String> {
        Err(format!("样例使用已编译的模块 {identity}"))
    }

    /// 返回预编译模块的克隆。
    fn load(&self, identity: &str) -> Result<Option<ExecutableModule>, String> {
        Ok(self.0.get(identity).map(|module| ExecutableModule {
            program: module.program.clone(),
            source_name: module.source_name.clone(),
            instance_tables: module.instance_tables.clone(),
        }))
    }

    /// 采样负载没有模块级环境扩展。
    fn environment(&self, _: &str) -> Option<&str> {
        None
    }
}
