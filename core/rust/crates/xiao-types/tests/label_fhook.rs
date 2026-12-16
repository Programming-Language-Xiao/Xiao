//! 25-1A：声明身份、只读和受保护诊断。
use xiao_source::SourceFile;
use xiao_types::{TypeCheckResult, TypeChecker, check};

fn checked(text: &str) -> TypeCheckResult {
    let source = SourceFile::new(text.to_owned());
    let parsed = xiao_syntax::parse(&source);
    assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
    check(&source, &parsed.program.unwrap())
}
fn codes(text: &str) -> Vec<String> {
    checked(text)
        .diagnostics
        .iter()
        .map(|d| d.code().to_owned())
        .collect()
}
const F: &str = "# @fhook.moni()\ndef f() -> bool\n    return true\n";

#[test]
/// 正常布尔读取及前向引用都绑定声明。
fn boolean_and_forward_references() {
    for text in [
        format!("{F}bool b = \\#moni(f())\nif not \\#moni(f())\n    print(true)\n"),
        format!("bool b = \\#moni(f())\n{F}"),
        "# @fhook.moni()\ndef `处理`() -> bool\n    return true\nbool b = \\#moni(`处理`())\n"
            .to_owned(),
    ] {
        let result = checked(&text);
        assert!(!result.has_errors(), "{:?}", result.diagnostics);
        assert!(!result.monitor_references.is_empty());
    }
}
#[test]
/// 非函数目标、空白/表头/缩进与 EOF、重复标定位。
fn targets_and_duplicates() {
    for text in [
        "# @fhook.moni()\nprint(true)\n",
        "# @fhook.moni()\n",
        "# @fhook.moni()\n\ndef f() -> bool\n    return true\n",
        "# @fhook.moni()\n[T]\n    def f(self) -> bool\n        return true\n",
        "[T]\n# @fhook.moni()\n    def f(self) -> bool\n        return true\n",
    ] {
        assert!(
            codes(text).contains(&"X25-LABEL-FHOOK-001".to_owned()),
            "{text}"
        );
    }
    let text = format!("# @fhook.moni()\n{F}");
    let result = checked(&text);
    assert_eq!(
        result
            .diagnostics
            .iter()
            .filter(|d| d.code() == "X25-LABEL-FHOOK-002")
            .count(),
        1
    );
    assert_eq!(
        result.diagnostics[0].span().unwrap().start(),
        "# @fhook.moni()\n".len()
    );
    assert!(
        result.function_signatures()["ascii:f"]
            .hooks
            .contains(&xiao_syntax::HookKind::Moni)
    );
}
#[test]
/// 写入、复合写入、分组与选择器根均拒绝；其他 bool 读取不受影响。
fn read_only_targets() {
    for target in [
        r"\#moni(f())",
        r"(\#moni(f()))",
        r"\#moni(f())[0]",
        r"\#moni(f()).value",
    ] {
        for op in ["=", "+=", "-=", "*=", "/=", "//=", "%=", "**=", "&=", "^="] {
            let text = format!("{F}{target} {op} true\n");
            assert_eq!(codes(&text), ["X25-LABEL-FHOOK-004"], "{text}");
        }
    }
}
#[test]
/// 路径形式、私有表成员及未标记目标。
fn tables_and_resolution() {
    let table = "# @fhook.moni()\ndef outer() -> bool\n    return true\n[T]\n    # @fhook.moni()\n    def _f(self) -> bool\n        return \\#moni(_f()) and \\#moni(..outer())\n    # @fhook.moni()\n    def public(self) -> bool\n        return \\#moni(..T._f())\n";
    assert!(codes(table).is_empty(), "{:?}", codes(table));
    assert_eq!(
        codes(&format!("{table}bool b = \\#moni(T._f())\n")),
        ["X05-TYPE-003"]
    );
    assert!(codes(&format!("{table}bool b = \\#moni(T.public())\n")).is_empty());
    assert_eq!(
        codes(&format!("{F}bool b = \\#moni(..f())\n")),
        ["X25-LABEL-FHOOK-005"]
    );
    assert_eq!(
        codes("def f() -> bool\n    return true\nbool b = \\#moni(f())\n"),
        ["X25-LABEL-FHOOK-003"]
    );
    assert_eq!(
        codes(r"bool b = \#moni(missing())"),
        ["X25-LABEL-FHOOK-003"]
    );
}
#[test]
/// 24 指令不能抑制或命中标诊断，nochak 也不能删除声明错误。
fn protected_from_type_labels() {
    for prefix in ["# @ignore-type\n", "# @nochak\n"] {
        assert_eq!(
            codes(&format!("{prefix}bool b = \\#moni(missing())\n")),
            ["X25-LABEL-FHOOK-003"]
        );
    }
    assert_eq!(
        codes("# @expect-type-error\nbool b = \\#moni(missing())\n"),
        ["X25-LABEL-FHOOK-003", "X24-TYPE-DIRECTIVE-001"]
    );
}
#[test]
/// 已有导入接口、别名和 from 导入解析到带标的函数签名。
fn imported_interfaces() {
    use std::collections::BTreeMap;
    use xiao_syntax::ScalarType;
    use xiao_types::{FunctionSignature, Type};
    for import in [
        "import mod as m\nbool b = \\#moni(m.f())\n",
        "from mod import f as alias\nbool b = \\#moni(alias())\n",
    ] {
        let source = SourceFile::new(import.to_owned());
        let program = xiao_syntax::parse(&source).program.unwrap();
        let span = source.span(0, 0).unwrap();
        let signature =
            FunctionSignature::new("ascii:f", vec![], Type::Scalar(ScalarType::Bool), span)
                .with_hooks([xiao_syntax::HookKind::Moni].into_iter().collect());
        let interfaces = BTreeMap::from([(
            "mod".to_owned(),
            BTreeMap::from([("ascii:f".to_owned(), signature)]),
        )]);
        let result = TypeChecker::new(&source)
            .with_module_function_signatures(interfaces)
            .check_program(&program);
        assert!(!result.has_errors(), "{:?}", result.diagnostics);
    }
}

#[test]
/// 模块锚点忽略本表字段/参数遮蔽；普通本地变量不得冒充函数声明。
fn module_anchor_and_shadowing() {
    let text = format!(
        "{F}[T]\n    f = false\n    def read(self, bool f) -> bool\n        return \\#moni(..f())\n"
    );
    assert!(codes(&text).is_empty(), "{:?}", codes(&text));
    let text = format!("{F}def other(bool f) -> bool\n    return \\#moni(f())\n");
    assert_eq!(codes(&text), ["X25-LABEL-FHOOK-003"]);
}

#[test]
/// 同链失效仅一个 001；24 无目标仍逐个结算，nochak 不吞 fhook。
fn broken_mixed_chains() {
    let result = checked("# @fhook.moni()\n# @ignore-type\n# @fhook.moni()\n\nprint(true)\n");
    assert_eq!(
        result
            .diagnostics
            .iter()
            .filter(|d| d.code() == "X25-LABEL-FHOOK-001")
            .count(),
        1
    );
    assert_eq!(
        result
            .diagnostics
            .iter()
            .filter(|d| d.code() == "X24-TYPE-DIRECTIVE-001")
            .count(),
        1
    );
    assert_eq!(
        codes("# @nochak\n# @fhook.moni()\n"),
        ["X25-LABEL-FHOOK-001"]
    );
}

#[test]
/// freq 与 moni 可共存，命名标可在声明前后；对应生成变量类型来自描述。
fn named_forms_and_freq_types() {
    let text = "# @fhook.freq(f())\n# @fhook.moni()\ndef f() -> bool\n    return true\nint count = \\#freq(f()) + 1\nbool entered = \\#moni(f())\n";
    let result = checked(text);
    assert!(!result.has_errors(), "{:?}", result.diagnostics);
    assert_eq!(result.function_signatures()["ascii:f"].hooks.len(), 2);
    assert_eq!(result.monitor_references.len(), 2);
    assert!(
        codes("def f() -> bool\n    return true\n# @fhook.freq(f())\nint n = \\#freq(f())\n")
            .is_empty()
    );
    assert_eq!(
        codes("# @fhook.freq()\ndef f() -> bool\n    return true\nbool b = \\#freq(f())\n"),
        ["X02-TYPE-006"]
    );
    assert_eq!(
        codes("# @fhook.freq()\ndef f() -> bool\n    return true\nbool b = \\#moni(f())\n"),
        ["X25-LABEL-FHOOK-003"]
    );
}
#[test]
/// 同族邻接/命名重复定位第二标，不同族不冲突。
fn mixed_form_duplicates_and_scope_failures() {
    for family in ["moni", "freq"] {
        let text =
            format!("# @fhook.{family}()\n# @fhook.{family}(f())\ndef f() -> int\n    return 1\n");
        let result = checked(&text);
        assert_eq!(result.diagnostics.len(), 1);
        assert_eq!(result.diagnostics[0].code(), "X25-LABEL-FHOOK-002");
        assert_eq!(
            result.diagnostics[0].span().unwrap().start(),
            text.find("\n#").unwrap() + 1
        );
        for text in [
            format!("# @fhook.{family}(missing())\ndef f() -> int\n    return 1\n"),
            format!("def f() -> int\n    # @fhook.{family}(f())\n    return 1\n"),
            format!(
                "def f() -> int\n    return 1\n[T]\n    # @fhook.{family}(f())\n    def method(self) -> int\n        return 1\n"
            ),
        ] {
            assert_eq!(codes(&text), ["X25-LABEL-FHOOK-001"], "{text}");
        }
    }
}
#[test]
/// 两族写上下文、不可过滤类别及私有表可见性规则相同。
fn freq_readonly_private_and_protected() {
    let f = F.replace("moni", "freq");
    for target in [
        r"\#freq(f())",
        r"(\#freq(f()))",
        r"\#freq(f())[0]",
        r"\#freq(f()).field",
    ] {
        for op in ["=", "+=", "-=", "*=", "/=", "//=", "%=", "**=", "&=", "^="] {
            assert_eq!(
                codes(&format!("{f}{target} {op} 1\n")),
                ["X25-LABEL-FHOOK-004"]
            );
        }
    }
    let text = "[T]\n    # @fhook.freq(_f())\n    def _f(self) -> int\n        return \\#freq(_f())\nint n = \\#freq(T._f())\n";
    assert_eq!(codes(text), ["X05-TYPE-003"]);
    assert_eq!(
        codes("# @nochak\n# @expect-type-error\nint n = \\#freq(missing())\n"),
        ["X25-LABEL-FHOOK-003"]
    );
    assert_eq!(
        codes("# @expect-type-error\nint n = \\#freq(missing())\n"),
        ["X25-LABEL-FHOOK-003", "X24-TYPE-DIRECTIVE-001"]
    );
}

#[test]
/// 歧义的命名标与引用不选择映射中碰巧留下的第一声明。
fn ambiguous_declarations() {
    let text = "# @fhook.freq(f())\ndef f() -> int\n    return 1\ndef f() -> int\n    return 2\nint n = \\#freq(f())\n";
    let result = codes(text);
    assert!(result.contains(&"X25-LABEL-FHOOK-001".to_owned()));
    assert!(result.contains(&"X25-LABEL-FHOOK-003".to_owned()));
}
#[test]
/// 合法反引号转义按解码身份绑定，并保留真实声明 span。
fn backtick_identity() {
    let text = "# @fhook.freq(`处\\`理`())\ndef `处\\`理`() -> int\n    return 1\nint n = \\#freq(`处\\`理`())\n";
    let result = checked(text);
    assert!(!result.has_errors(), "{:?}", result.diagnostics);
    let target = result.monitor_references.values().next().unwrap().1;
    assert_eq!(target.start(), text.find("def ").unwrap());
}

#[test]
/// 已有语法允许直接表体用多个缩进单位，标比较逻辑宽度。
fn nondefault_table_indentation() {
    let text = "[T]\n        # @fhook.freq(f())\n        # @fhook.moni()\n        def f(self) -> int\n            return \\#freq(f())\nint n = \\#freq(T.f())\n";
    assert!(codes(text).is_empty(), "{:?}", codes(text));
}
#[test]
/// 两族共享已有模块/别名/子命名空间接口，表内通过模块锚点访问。
fn both_families_module_paths() {
    use std::collections::BTreeMap;
    use xiao_syntax::ScalarType;
    use xiao_types::{FunctionSignature, Type};
    for kind in [xiao_syntax::HookKind::Moni, xiao_syntax::HookKind::Freq] {
        let variable = kind.descriptor().variable;
        for text in [
            format!("import mod\nx = \\#{variable}(mod.f())\n"),
            format!("import mod as m\nx = \\#{variable}(m.f())\n"),
            format!(
                "import mod as m\n[T]\n    def read(self) -> {}\n        return \\#{variable}(..m.f())\n",
                kind.descriptor().ty.as_str()
            ),
            format!("from mod import f as a\nx = \\#{variable}(a())\n"),
        ] {
            let source = SourceFile::new(text);
            let parsed = xiao_syntax::parse(&source);
            assert!(parsed.is_success(), "{:?}", parsed.diagnostics);
            let signature = FunctionSignature::new(
                "ascii:f",
                vec![],
                Type::Scalar(ScalarType::Int),
                source.span(0, 0).unwrap(),
            )
            .with_hooks([kind].into_iter().collect());
            let interfaces = BTreeMap::from([(
                "mod".to_owned(),
                BTreeMap::from([("ascii:f".to_owned(), signature)]),
            )]);
            let result = TypeChecker::new(&source)
                .with_module_function_signatures(interfaces)
                .check_program(&parsed.program.unwrap());
            assert!(!result.has_errors(), "{:?}", result.diagnostics);
            assert_eq!(
                result
                    .monitor_references
                    .values()
                    .next()
                    .unwrap()
                    .0
                    .as_deref(),
                Some("mod")
            );
        }
    }
}
