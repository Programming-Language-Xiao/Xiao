//! 驱动器侧的只读模块索引与统一前端编译适配器。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use xiao_bytecode::{lower_program, verify_for_execution};
use xiao_modules::{ModuleName, ProjectModuleResult, analyze_project, analyze_project_parallel};
use xiao_vm::{CompiledModule, ModuleLoader, STANDARD_LIBRARY_NAMESPACE};

use crate::frontend::{FrontendCompiler, FrontendContext, FrontendRequest};
use crate::packages::PackageRegistry;

#[derive(Debug)]
/// 驱动器侧项目、包和官方标准库的统一按需模块加载器。
pub(crate) struct DriverModuleLoader<'a> {
    project: Option<ProjectModuleResult>,
    packages: Option<&'a PackageRegistry>,
    standard_library_root: PathBuf,
    standard_library: OnceLock<Option<ProjectModuleResult>>,
}

impl<'a> DriverModuleLoader<'a> {
    /// 创建带项目根、包注册表和标准库源码根的加载器。
    pub(crate) fn new(root: Option<&Path>, packages: Option<&'a PackageRegistry>) -> Self {
        Self {
            project: root.map(analyze_project),
            packages,
            standard_library_root: standard_library_root(),
            standard_library: OnceLock::new(),
        }
    }

    /// 按需读取已校验的官方标准库模块索引。
    fn standard_library(&self) -> Option<&ProjectModuleResult> {
        self.standard_library
            .get_or_init(|| {
                let project = standard_library_index(&self.standard_library_root);
                project.is_success().then_some(project)
            })
            .as_ref()
    }

    /// 将模块身份解析为源码路径、编译根和导出名称。
    pub(crate) fn descriptor(&self, identity: &str) -> Option<(PathBuf, PathBuf, Vec<String>)> {
        if let Some(name) = identity.strip_prefix("project:") {
            let project = self.project.as_ref()?;
            let record = project
                .modules
                .get(&ModuleName::new(name.split('.').map(str::to_owned)))?;
            return Some((
                record.path.clone(),
                project.project_root.clone(),
                record.symbols.keys().cloned().collect(),
            ));
        }
        if let Some(name) = identity.strip_prefix("stdlib.") {
            let standard_library = self.standard_library()?;
            let record = standard_library
                .modules
                .get(&ModuleName::new(name.split('.').map(str::to_owned)))?;
            return Some((
                record.path.clone(),
                standard_library.project_root.clone(),
                record.symbols.keys().cloned().collect(),
            ));
        }
        let name = identity.strip_prefix("package:")?;
        let module = self.packages?.modules.get(name)?;
        Some((
            module.source.clone(),
            module.project_root.clone(),
            module.exports.iter().cloned().collect(),
        ))
    }

    /// 判断项目、包或官方库命名空间是否存在。
    fn namespace_exists(&self, identity: &str) -> bool {
        if identity == STANDARD_LIBRARY_NAMESPACE {
            return self.standard_library().is_some();
        }
        if let Some(name) = identity.strip_prefix("stdlib.") {
            return self.standard_library().is_some_and(|project| {
                project
                    .namespaces
                    .contains_key(&ModuleName::new(name.split('.').map(str::to_owned)))
            });
        }
        if let Some(name) = identity.strip_prefix("project:") {
            return self.project.as_ref().is_some_and(|project| {
                name.is_empty()
                    || project
                        .namespaces
                        .contains_key(&ModuleName::new(name.split('.').map(str::to_owned)))
            });
        }
        identity.strip_prefix("package:").is_some_and(|name| {
            self.packages
                .is_some_and(|registry| registry.namespaces.members.contains_key(name))
        })
    }
}

/// 定位工具链随附的标准库源码根目录。
pub(crate) fn standard_library_root() -> PathBuf {
    xiao_standard_library::source_root()
}

/// VM和归档共用的可执行官方模块集合；文档registry的planned状态不替代执行接线。
/// 新增官方模块须在接线与验收齐备时同步登记；未登记源码不能被预载索引意外开放。
const EXECUTABLE_STANDARD_MODULES: &[&str] = &[
    "aead",
    "archive",
    "args",
    "base64",
    "cli",
    "cmath",
    "complex",
    "compression",
    "concurrent",
    "csv",
    #[cfg(any(
        feature = "db-sqlite",
        feature = "db-postgres",
        feature = "db-redis",
        feature = "db-mysql"
    ))]
    "db",
    #[cfg(feature = "db-sqlite")]
    "db.sqlite",
    #[cfg(feature = "db-postgres")]
    "db.postgres",
    #[cfg(feature = "db-redis")]
    "db.redis",
    "decimal",
    #[cfg(feature = "db-mysql")]
    "db.mysql",
    "csprng",
    "dict",
    "fmt",
    "env",
    "fractions",
    "fs",
    "hash",
    "hex",
    "hmac",
    "http",
    "json",
    "linalg",
    "log",
    "math",
    "os",
    "path",
    "random",
    "regex",
    "set",
    "statistics",
    "text",
    "time",
    "tls",
    "toml",
    "unicode",
    "url",
    "websocket",
    "yaml",
];

/// 只核对实际请求的官方模块；项目/包名称不参与，未知或尚未接线模块明确拒绝。
pub(crate) fn require_executable_standard_module(identity: &str) -> Result<(), String> {
    if let Some(canonical) = xiao_standard_library::canonical_module_identity(identity)
        && canonical != STANDARD_LIBRARY_NAMESPACE
        && !canonical
            .strip_prefix("stdlib.")
            .is_some_and(|name| EXECUTABLE_STANDARD_MODULES.contains(&name))
    {
        return Err(format!("官方标准库模块 {canonical} 尚未接通执行入口"));
    }
    Ok(())
}

/// 为静态前端和 VM 保留官方导出及本次构建启用的可选组件。
pub(crate) fn standard_library_index(root: &Path) -> ProjectModuleResult {
    let mut project = analyze_project_parallel(root);
    if let Some(yaml) = project
        .modules
        .get_mut(&ModuleName::new(["yaml".to_owned()]))
    {
        yaml.symbols.retain(|name, _| name == "parse");
    }
    let db = ModuleName::new(["db".to_owned()]);
    for component in xiao_intrinsics::DATABASE_COMPONENTS {
        if !xiao_vm::database_component_enabled(component.name) {
            project.modules.remove(&db.child(component.name.to_owned()));
        }
    }
    if !project.modules.keys().any(|name| db.is_prefix_of(name)) {
        project.namespaces.remove(&db);
    }
    project
}

impl ModuleLoader for DriverModuleLoader<'_> {
    /// 判断身份是否指向文件模块或目录命名空间。
    fn contains(&self, identity: &str) -> bool {
        self.descriptor(identity).is_some() || self.namespace_exists(identity)
    }

    /// 首次引用时编译并验证指定模块；命名空间本身返回空结果。
    fn compile(&self, identity: &str) -> Result<Option<CompiledModule>, String> {
        require_executable_standard_module(identity)?;
        let Some((path, root, exports)) = self.descriptor(identity) else {
            return if self.namespace_exists(identity) {
                Ok(None)
            } else {
                Err(format!("模块 {identity} 不存在"))
            };
        };
        let mut context = FrontendContext::host();
        context.project_root = Some(root);
        context.package_registry = self.packages.cloned();
        context.module_exports = exports;
        let request = FrontendRequest::from_file(&path)
            .map_err(|error| error.to_string())?
            .with_context(context);
        let artifact = FrontendCompiler::new()
            .compile_module(&request, Some(identity))
            .map_err(|error| {
                error
                    .diagnostics
                    .iter()
                    .filter(|item| item.is_error())
                    .map(|item| format!("{}: {}", item.code(), item.message()))
                    .collect::<Vec<_>>()
                    .join("; ")
            })?;
        let program = lower_program(&artifact.ir);
        verify_for_execution(&artifact.ir, &program).map_err(|error| error.to_string())?;
        Ok(Some(CompiledModule {
            ir: artifact.ir,
            program,
            source_name: path.display().to_string(),
        }))
    }

    /// 返回包模块来源环境；项目模块和官方库没有包环境。
    fn environment(&self, identity: &str) -> Option<&str> {
        let name = identity.strip_prefix("package:")?;
        let root = name.split('.').next()?;
        self.packages?
            .modules
            .values()
            .find(|module| module.package == root)
            .and_then(|module| module.environment.to_str())
    }
}

#[cfg(test)]
/// 标准库固定命名空间加载及删除边界回归。
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{DriverModuleLoader, require_executable_standard_module};
    use xiao_vm::ModuleLoader;

    /// 避免并行用例创建相同临时标准库目录。
    static ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    /// 为标准库加载器负例创建安全隔离的临时源码根。
    struct EmptyStandardLibrary(PathBuf);

    impl EmptyStandardLibrary {
        /// 创建一个空的标准库源码根。
        fn new() -> Self {
            let sequence = ROOT_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "xiao-20c-empty-stdlib-{}-{sequence}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("创建空标准库目录");
            Self(path)
        }
    }

    impl Drop for EmptyStandardLibrary {
        /// 仅清理本测试创建、且仍位于系统临时目录下的源码根。
        fn drop(&mut self) {
            if let (Ok(path), Ok(temp)) =
                (self.0.canonicalize(), std::env::temp_dir().canonicalize())
                && path.starts_with(temp)
                && path.file_name().is_some_and(|name| {
                    name.to_string_lossy().starts_with("xiao-20c-empty-stdlib-")
                })
            {
                let _ = fs::remove_dir_all(path);
            }
        }
    }

    /// 拒绝被移除的标准库模块，锁定专用加载器的实际绑定边界。
    #[test]
    fn removed_standard_library_module_is_not_loadable() {
        let root = EmptyStandardLibrary::new();
        let loader = DriverModuleLoader {
            project: None,
            packages: None,
            standard_library_root: root.0.clone(),
            standard_library: OnceLock::new(),
        };

        assert!(!loader.contains("stdlib.text"));
        assert!(loader.compile("stdlib.text").is_err());
    }

    #[test]
    /// 已接线模块开放双导入，未登记源码不能因索引存在而自动执行。
    fn executable_standard_module_registration_is_explicit() {
        for prefix in ["std", "stdlib"] {
            for module in ["cmath", "json", "toml", "yaml"] {
                assert!(require_executable_standard_module(&format!("{prefix}.{module}")).is_ok());
            }
            for module in ["future_data", "cmath.unknown", "missing"] {
                let identity = format!("{prefix}.{module}");
                assert_eq!(
                    require_executable_standard_module(&identity).unwrap_err(),
                    format!("官方标准库模块 stdlib.{module} 尚未接通执行入口")
                );
            }
        }
        assert!(require_executable_standard_module("project:cmath").is_ok());
    }

    #[cfg(not(feature = "db-redis"))]
    #[test]
    fn redis_is_disabled_in_the_default_driver() {
        let loader = DriverModuleLoader::new(None, None);
        for identity in ["std.db.redis", "stdlib.db.redis"] {
            assert!(matches!(loader.compile(identity), Err(error)
                if error.contains("stdlib.db.redis")));
        }
        assert_eq!(
            xiao_intrinsics::DEFAULT_CAPABILITY_MASK & xiao_intrinsics::CAPABILITY_DATABASE,
            0
        );
    }

    #[test]
    /// 从真实cmath源码逐项删除导出；VM不能借用预载接口或另一函数补足缺失实现。
    fn cmath_source_removal_is_observed_by_the_actual_vm_loader() {
        let original =
            fs::read_to_string(super::standard_library_root().join("cmath.xiao")).unwrap();
        let functions = [
            "sqrt", "floor", "ceil", "round", "trunc", "abs", "min", "max", "pow", "sin", "cos",
            "tan", "exp", "ln", "log10",
        ];
        for name in functions {
            let root = EmptyStandardLibrary::new();
            let start = original.find(&format!("def {name}(")).unwrap();
            let end = original[start + 1..]
                .find("\ndef ")
                .map_or(original.len(), |n| start + 1 + n);
            let modified = format!("{}{}", &original[..start], &original[end..]);
            fs::write(root.0.join("cmath.xiao"), modified).unwrap();
            fs::write(
                root.0.join("future_data.xiao"),
                "def fake() -> int\n    return 1\n",
            )
            .unwrap();
            let loader = DriverModuleLoader {
                project: None,
                packages: None,
                standard_library_root: root.0.clone(),
                standard_library: OnceLock::new(),
            };
            assert!(loader.contains("stdlib.future_data"));
            assert!(
                loader
                    .compile("stdlib.future_data")
                    .unwrap_err()
                    .contains("尚未接通执行入口")
            );
            for prefix in ["std", "stdlib"] {
                for (selected, success) in [
                    (name, false),
                    (if name == "abs" { "sqrt" } else { "abs" }, true),
                ] {
                    let argument = if selected == "sqrt" { "4.0" } else { "-3.0" };
                    let source = if success {
                        format!(
                            "from {prefix}.cmath import {selected}\nprint({selected}({argument}))\n"
                        )
                    } else {
                        format!("from {prefix}.cmath import {selected}\nprint(7)\n")
                    };
                    let request = crate::FrontendRequest::from_text(source);
                    let artifact = crate::FrontendCompiler::new().compile(&request).unwrap();
                    let program = xiao_bytecode::lower_program(&artifact.ir);
                    let outcome = xiao_vm::run_request(
                        &xiao_vm::RunRequest::new(&artifact.ir, &program)
                            .with_module_loader(&loader),
                    );
                    assert_eq!(
                        outcome.result.is_success(),
                        success,
                        "removed={name} selected={selected}: {outcome:?}"
                    );
                    if success {
                        let output: String = outcome
                            .events
                            .iter()
                            .filter_map(|event| match event {
                                xiao_vm::VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
                                _ => None,
                            })
                            .collect();
                        assert_eq!(output, if selected == "sqrt" { "2\n" } else { "3\n" });
                    } else {
                        let report = outcome.report.as_ref().unwrap();
                        assert_eq!(report.code, "X06-RUNTIME-012");
                        assert!(
                            report.message.contains(selected) && report.message.contains("导出"),
                            "{report:?}"
                        );
                        assert!(!outcome.events.iter().any(|event| matches!(
                            event,
                            xiao_vm::VmEvent::IntrinsicOutput { .. }
                        )));
                    }
                }
            }
        }
        println!(
            "B4-4-VM-REMOVAL removed=15 paths=2 retained=passed unknown_source=rejected result=passed"
        );
    }
}
