//! 24：指令必须来自 lexer，并绑定物理下一行的真实 AST 语句。

use xiao_source::SourceFile;
use xiao_syntax::{Lexer, TypeDirectiveKind, parse};

/// 解析无语法错误的夹具。
fn program(text: &str) -> xiao_syntax::Program {
    let parsed = parse(&SourceFile::new(text.to_owned()));
    assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
    parsed.program.unwrap()
}

#[test]
/// 词法保留不改变原有 Token 流，CRLF span 不包含换行。
fn lexer_preserves_directives_without_changing_tokens() {
    for newline in ["\n", "\r\n"] {
        let text = format!("# @ignore-type{newline}print(1){newline}");
        let source = SourceFile::new(text.clone());
        let lexical = Lexer::new(&source).tokenize();
        let plain = SourceFile::new(format!("# normal{newline}print(1){newline}"));
        let plain = Lexer::new(&plain).tokenize();
        assert_eq!(
            lexical.tokens.iter().map(|t| t.kind()).collect::<Vec<_>>(),
            plain.tokens.iter().map(|t| t.kind()).collect::<Vec<_>>()
        );
        assert_eq!(lexical.type_directives.len(), 1);
        assert_eq!(
            source.slice(lexical.type_directives[0].span),
            "# @ignore-type"
        );
        let program = program(&text);
        assert_eq!(
            program.type_directives[0].target,
            Some(program.statements[0].span())
        );
    }
}

#[test]
/// 字符串、文档、普通注释、行尾和括号内同名文本都不生效。
fn only_exact_standalone_comments_are_directives() {
    for text in [
        "print(\"# @ignore-type\")\n",
        "### # @expect-type-error ###\nprint(1)\n",
        "# mention @ignore-type\nprint(1)\n",
        "# @ignore-type because\nprint(1)\n",
        "# @IGNORE-TYPE\nprint(1)\n",
        "print(1) # @expect-type-error\n",
        "print(\n# @expect-type-error\n1)\n",
    ] {
        assert!(program(text).type_directives.is_empty(), "{text}");
    }
}

#[test]
/// 空行、普通注释和文档注释都阻断绑定。
fn gaps_and_eof_do_not_find_a_later_target() {
    for gap in ["\n", "# normal\n", "### docs ###\n"] {
        let program = program(&format!("# @expect-type-error\n{gap}print(1)\n"));
        assert_eq!(program.type_directives[0].target, None);
    }
    for text in ["# @ignore-type", "# @expect-type-error\n"] {
        assert_eq!(program(text).type_directives[0].target, None);
    }
}

#[test]
/// 连续标共同绑定目标；缩进使用 Tab 展开宽度而不是字节数。
fn duplicates_and_indentation_have_minimal_scope() {
    let parsed = program("# @ignore-type\n# @expect-type-error\nprint(1)\n");
    assert_eq!(
        parsed.type_directives[0].target,
        Some(parsed.statements[0].span())
    );
    assert_eq!(parsed.type_directives[1].kind, TypeDirectiveKind::Expect);
    assert_eq!(
        parsed.type_directives[1].target,
        Some(parsed.statements[0].span())
    );
    let parsed = program("if true\n\t# @ignore-type\n    print(1)\n");
    assert!(parsed.type_directives[0].target.is_some());
    let parsed = program("if true\n# @ignore-type\n    print(1)\n");
    assert!(parsed.type_directives[0].target.is_none());
}

#[test]
/// 解析失败不让恢复树触发 expect 结算。
fn parse_failure_disables_directive_settlement() {
    let parsed = parse(&SourceFile::new(
        "# @expect-type-error\nprint(\n".to_owned(),
    ));
    assert!(parsed.has_errors());
    assert!(parsed.program.unwrap().type_directives.is_empty());
}

#[test]
/// 文件指令只接受首个非空行；普通注释和代码也会关闭顶部窗口。
fn nochak_requires_the_first_nonempty_line() {
    for prefix in ["", "\n", " \t\r\n\t\n"] {
        let text = format!("{prefix} \t# \t@nochak\t \r\nprint(1)\r\n");
        let parsed = program(&text);
        assert_eq!(parsed.type_directives.len(), 1);
        assert_eq!(parsed.type_directives[0].kind, TypeDirectiveKind::Nochak);
        assert_eq!(parsed.type_directives[0].target, Some(parsed.span));
    }
    for text in [
        "# normal\n# @nochak\nprint(1)\n",
        "### docs ###\n# @nochak\nprint(1)\n",
        "print(1)\n# @nochak\n",
        "# @ignore-type\n# @nochak\nprint(1)\n",
        "# @nochak reason\nprint(1)\n",
        "# @NOCHAK\nprint(1)\n",
        "print(\"# @nochak\")\n",
        "print(\n# @nochak\n1)\n",
    ] {
        assert!(
            !program(text)
                .type_directives
                .iter()
                .any(|d| d.kind == TypeDirectiveKind::Nochak),
            "{text}"
        );
    }
    let parsed = program("# @nochak\n# @nochak\n");
    assert_eq!(parsed.type_directives.len(), 1);
}

#[test]
/// BOM 沿用原词法拒绝行为，不能被文件指令抑制。
fn nochak_does_not_enable_bom_or_parser_recovery() {
    for text in ["\u{feff}# @nochak\nprint(1)\n", "# @nochak\nprint(\n"] {
        let parsed = parse(&SourceFile::new(text.to_owned()));
        assert!(parsed.has_errors());
        assert!(parsed.program.unwrap().type_directives.is_empty());
    }
}
