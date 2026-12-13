//! 24：纯静态类型诊断过滤及最小语句归属。

use xiao_source::SourceFile;
use xiao_types::{TYPE_DIRECTIVE_CODE, TypeCheckResult, check};

/// 经真实 lexer/parser 进入类型检查器。
fn checked(text: &str) -> TypeCheckResult {
    let source = SourceFile::new(text.to_owned());
    let parsed = xiao_syntax::parse(&source);
    assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
    check(&source, &parsed.program.unwrap())
}

/// 只提取稳定错误身份。
fn codes(text: &str) -> Vec<String> {
    checked(text)
        .diagnostics
        .iter()
        .map(|d| d.code().to_owned())
        .collect()
}

const FUNCTION: &str = "def f(int x, int y) -> int\n    return x\n";

#[test]
/// 同一调用的两个纯类型错误全部过滤，两种指令均可命中。
fn suppresses_one_or_multiple_errors() {
    for call in ["f(1, \"bad\")", "f(\"bad\", \"bad\")"] {
        let baseline = checked(&format!("{FUNCTION}{call}\n"));
        assert!(baseline.has_errors());
        for directive in ["ignore-type", "expect-type-error"] {
            let result = checked(&format!("{FUNCTION}# @{directive}\n{call}\n"));
            assert!(!result.has_errors(), "{:?}", result.diagnostics);
        }
    }
}

#[test]
/// 不能跨过下一语句继续抑制。
fn does_not_cover_following_statements() {
    assert_eq!(
        codes(&format!(
            "{FUNCTION}# @ignore-type\nf(1, \"bad\")\nf(1, \"bad\")\n"
        )),
        ["X04-TYPE-002"]
    );
}

#[test]
/// 复合头指令不覆盖子语句；内层指令不能满足外层 expect。
fn nesting_is_owned_by_the_smallest_statement() {
    let source = format!("{FUNCTION}# @ignore-type\nif 1\n    f(1, \"bad\")\n");
    assert_eq!(codes(&source), ["X04-TYPE-002"]);
    let source = format!(
        "{FUNCTION}# @expect-type-error\nif true\n    # @expect-type-error\n    f(1, \"bad\")\n"
    );
    assert_eq!(codes(&source), [TYPE_DIRECTIVE_CODE]);
    let source = format!(
        "{FUNCTION}# @expect-type-error\nif 1\n    # @expect-type-error\n    f(1, \"bad\")\n"
    );
    assert!(codes(&source).is_empty());
}

#[test]
/// 未命中与无目标保留独立、不可抑制的稳定 error 和指令 span。
fn unused_expectation_and_orphan_directives_are_errors() {
    for text in [
        "# @expect-type-error\nprint(1)\n",
        "# @expect-type-error",
        "# @ignore-type",
        "# @expect-type-error\n\nprint(1)\n",
        "# @expect-type-error\n# normal\nprint(1)\n",
    ] {
        let result = checked(text);
        assert_eq!(result.diagnostics.len(), 1, "{text}");
        let d = &result.diagnostics[0];
        assert_eq!(d.code(), TYPE_DIRECTIVE_CODE);
        assert!(d.is_error());
        assert_eq!(d.span().unwrap().start(), 0);
        assert_eq!(d.span().unwrap().end(), text.lines().next().unwrap().len());
    }
    assert!(codes("# @ignore-type\nprint(1)\n").is_empty());
    assert_eq!(
        codes("# @ignore-type\n# @expect-type-error\nprint(1)\n"),
        [TYPE_DIRECTIVE_CODE, TYPE_DIRECTIVE_CODE]
    );
}

#[test]
/// X02/X03 不过滤，也不能满足 expect。
fn earlier_type_namespaces_are_protected() {
    for expression in ["missing", "1 + \"bad\"", "{[1]}"] {
        let baseline = codes(&format!("{expression}\n"));
        assert!(!baseline.is_empty());
        assert_eq!(codes(&format!("# @ignore-type\n{expression}\n")), baseline);
        let expected = codes(&format!("# @expect-type-error\n{expression}\n"));
        assert_eq!(&expected[..expected.len() - 1], &baseline);
        assert_eq!(expected.last().unwrap(), TYPE_DIRECTIVE_CODE);
    }
}

#[test]
/// 延迟函数推断诊断归属于函数声明，而不是最后检查的语句。
fn delayed_function_inference_has_declaration_ownership() {
    let source = "# @expect-type-error\ndef f(x) -> int\n    return 1\nprint(1)\n";
    assert!(codes(source).is_empty());
    let source = "# @ignore-type\ndef f(int x) -> int\n    return \"bad\"\n";
    assert_eq!(codes(source), ["X04-TYPE-003"]);
    let source = "def f(int x) -> int\n    # @expect-type-error\n    return \"bad\"\n";
    assert!(codes(source).is_empty());
}

#[test]
/// 多行调用仍是一条语句，诊断只按 AST 归属过滤。
fn multiline_target_and_crlf_spans() {
    let source = format!("{FUNCTION}# @expect-type-error\nf(\n    1,\n    \"bad\"\n)\n")
        .replace('\n', "\r\n");
    assert!(codes(&source).is_empty());
}

#[test]
/// X04 编号中的控制流结构约束也不是纯类型命中。
fn control_structure_errors_are_protected() {
    for (statement, code) in [
        ("break", "X04-TYPE-007"),
        ("continue", "X04-TYPE-007"),
        ("return 1", "X04-TYPE-003"),
    ] {
        assert_eq!(
            codes(&format!("# @expect-type-error\n{statement}\n")),
            [code, TYPE_DIRECTIVE_CODE]
        );
    }
}

#[test]
/// 嵌套函数预登记不能把重复声明错误记到外层函数。
fn nested_registration_owns_its_diagnostics() {
    let source = "# @expect-type-error\ndef outer() -> int\n    def inner() -> int\n        return 1\n    def inner() -> int\n        return 2\n    return 1\n";
    assert_eq!(codes(source), ["X04-TYPE-001", TYPE_DIRECTIVE_CODE]);
    let source = "def outer() -> int\n    def inner() -> int\n        return 1\n    # @expect-type-error\n    def inner() -> int\n        return 2\n    return 1\n";
    assert!(codes(source).is_empty());
}

#[test]
/// 文件指令过滤三组静态类别，但缺省与非顶部拼写保持原行为。
fn nochak_filters_static_types_in_the_whole_file() {
    for body in [
        "missing\n",
        "1 + \"bad\"\n",
        "{[1]}\n",
        "int value = \"bad\"\n",
        "if 1\n    print(1)\n",
        "def f(x) -> int\n    return 1\n",
    ] {
        let baseline = codes(body);
        assert!(!baseline.is_empty(), "{body}");
        assert!(codes(&format!("# @nochak\n{body}")).is_empty(), "{body}");
        for prefix in ["# normal\n", "### docs ###\n", "print(1)\n"] {
            assert_eq!(codes(&format!("{prefix}# @nochak\n{body}")), baseline);
        }
    }
}

#[test]
/// 文件指令覆盖逐行指令，包括未命中、被间隔打断和 EOF 无目标指令。
fn nochak_disables_line_directive_settlement() {
    for body in [
        "# @expect-type-error\nprint(1)\n",
        "# @ignore-type",
        "# @expect-type-error",
        "# @expect-type-error\n\nprint(1)\n",
        "# @ignore-type\n# @expect-type-error\nmissing\n",
    ] {
        assert!(codes(&format!("# @nochak\n{body}")).is_empty(), "{body}");
    }
    for (body, code) in [
        ("break\n", "X04-TYPE-007"),
        ("return 1\n", "X04-TYPE-003"),
        ("raise 1\n", "X07-TYPE-001"),
    ] {
        assert_eq!(
            codes(&format!("# @nochak\n# @expect-type-error\n{body}")),
            [code]
        );
    }
}

#[test]
/// AST 文件范围之外的追加声明不能继承文件指令，也不能忽略其逐行断言。
fn nochak_scope_does_not_extend_to_linked_sources() {
    let original = "# @nochak\nmissing\n";
    let source = SourceFile::new(format!(
        "{original}# @expect-type-error\nprint(1)\nother_missing\n"
    ));
    let mut parsed = xiao_syntax::parse(&source).program.unwrap();
    parsed.type_directives[0].target = source.span(0, original.len()).ok();
    let result = check(&source, &parsed);
    let codes = result
        .diagnostics
        .iter()
        .map(|d| d.code())
        .collect::<Vec<_>>();
    assert_eq!(codes, ["X02-TYPE-001", TYPE_DIRECTIVE_CODE]);
}
