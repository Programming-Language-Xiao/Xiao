//! 25-1A：精确标链、专用引用 token 和 AST 路径。
use xiao_source::SourceFile;
use xiao_syntax::{Expression, LabelKind, Lexer, Statement, TokenKind, parse};

#[test]
/// 标链允许混排、同目标；所有其他物理行都切断。
fn label_chains_and_breaks() {
    for newline in ["\n", "\r\n"] {
        let source = SourceFile::new(format!(
            "# @ignore-type{newline}# @fhook.moni(){newline}# @expect-type-error{newline}def f() -> bool{newline}    return true{newline}"
        ));
        let parsed = parse(&source);
        assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
        let program = parsed.program.unwrap();
        assert_eq!(program.type_directives.len(), 3);
        assert_eq!(
            program.type_directives[1].kind,
            LabelKind::Hook(
                xiao_syntax::HookKind::Moni,
                xiao_syntax::LabelForm::Adjacent
            )
        );
        assert!(
            program
                .type_directives
                .iter()
                .all(|label| label.target == Some(program.statements[0].span()))
        );
    }
    for gap in [
        "\n",
        "# plain\n",
        "### docs ###\n",
        "# @unknown\n",
        "# @nochak\n",
    ] {
        let source = SourceFile::new(format!(
            "# @fhook.moni()\n{gap}def f() -> bool\n    return true\n"
        ));
        assert!(
            parse(&source).program.unwrap().type_directives[0]
                .target
                .is_none()
        );
    }
    for spelling in [
        "@FHOOK.moni()",
        "@unknown.moni",
        "@unknown.moni() why",
        "@unknown.moni( )",
    ] {
        let source = SourceFile::new(format!("# {spelling}\nprint(1)\n"));
        assert!(Lexer::new(&source).tokenize().type_directives.is_empty());
    }
}

#[test]
/// 监视路径是单个专用 token，AST 叶节点可结构化读取路径。
fn monitor_paths() {
    for path in [
        "foo",
        "table.foo",
        "mod.table.foo",
        "..foo",
        "..table.foo",
        "`处理`",
        "..table.`处理`",
    ] {
        let source = SourceFile::new(format!(r"\#moni({path}())"));
        let lexical = Lexer::new(&source).tokenize();
        assert!(
            lexical.diagnostics.is_empty(),
            "{path}: {:?}",
            lexical.diagnostics
        );
        assert_eq!(lexical.tokens[0].kind(), TokenKind::MonitorReference);
        let parsed = parse(&source);
        assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
        let program = parsed.program.unwrap();
        let Statement::Expression {
            expression: Expression::Name(name),
            ..
        } = &program.statements[0]
        else {
            panic!("monitor leaf")
        };
        let reference = name.monitor_reference(&source).unwrap();
        assert_eq!(reference.module_scope, path.starts_with(".."));
        assert!(!reference.path.is_empty());
    }
    for text in [
        r"\#moni(foo()))",
        r"\#bad()",
        r"\#moni(foo)",
        r"\#moni(foo(1))",
        r"\#moni(foo ())",
        r"\#moni(...foo())",
        r"\#moni(a..foo())",
        r"\#moni(`table`.foo())",
        r"\#moni(1foo())",
        r"\#moni(foo()",
        r"\#moni(`bad\q`())",
    ] {
        let source = SourceFile::new(text.to_owned());
        let parsed = parse(&source);
        assert!(
            parsed
                .diagnostics
                .iter()
                .any(|d| d.code() == "X25-LABEL-FHOOK-005"),
            "{text}: {:?}",
            parsed.diagnostics
        );
        assert!(
            !parsed
                .diagnostics
                .iter()
                .any(|d| d.code() == "X25-LABEL-FHOOK-003")
        );
    }
}

#[test]
/// 无标 token 保持原有类别、原始 span 和注释规则。
fn ordinary_tokens_unchanged() {
    let source = SourceFile::new("x = true # comment\n### docs ###\n".to_owned());
    let result = Lexer::new(&source).tokenize();
    assert!(result.type_directives.is_empty());
    assert_eq!(
        result.tokens.iter().map(|t| t.kind()).collect::<Vec<_>>(),
        [
            TokenKind::Identifier,
            TokenKind::Equal,
            TokenKind::Boolean,
            TokenKind::Newline,
            TokenKind::DocComment,
            TokenKind::Newline,
            TokenKind::Eof
        ]
    );
    assert_eq!(source.slice(result.tokens[0].span()), "x");
}

#[test]
/// 两族共用描述、双形态识别及命名标透明邻接。
fn registered_forms_and_transparent_named_labels() {
    for entry in xiao_syntax::LABEL_REGISTRY {
        let text = format!(
            "# @{}()\n# @{}(later())\n# @ignore-type\ndef first() -> int\n    return 1\ndef later() -> int\n    return 2\n",
            entry.name, entry.name
        );
        let source = SourceFile::new(text);
        let parsed = parse(&source);
        assert!(parsed.is_success(), "{:?}", parsed.diagnostics);
        let program = parsed.program.unwrap();
        assert_eq!(
            program.type_directives[0].target,
            Some(program.statements[0].span())
        );
        assert_eq!(
            program.type_directives[1].target,
            Some(program.statements[1].span())
        );
        assert_eq!(
            program.type_directives[2].target,
            Some(program.statements[0].span())
        );
        assert!(entry.read_only && entry.adjacent && entry.named);
        for bad in [
            format!("# @{}", entry.name),
            format!("# @{}(a.b())", entry.name),
            format!("# @{}(f(1))", entry.name),
            format!("# @{}( )", entry.name),
            format!("# @{}() tail", entry.name),
        ] {
            let source = SourceFile::new(bad);
            assert_eq!(
                Lexer::new(&source).tokenize().diagnostics[0].code(),
                "X25-LABEL-FHOOK-005"
            );
        }
        for spelling in [
            format!("#@{}()", entry.name),
            format!("#  @{}()", entry.name),
            format!("#\t@{}()", entry.name),
            format!("# @{}X()", entry.name),
            format!("# @{}()", entry.name.to_uppercase()),
        ] {
            let source = SourceFile::new(spelling);
            let lexed = Lexer::new(&source).tokenize();
            assert!(lexed.type_directives.is_empty());
            assert!(lexed.diagnostics.is_empty());
        }
        for path in [
            "foo",
            "table.foo",
            "mod.foo",
            "mod.table.foo",
            "..foo",
            "..table.foo",
            "..mod.foo",
            "`处理`",
            "..table.`处理`",
        ] {
            let source = SourceFile::new(format!(r"\#{}({path}())", entry.variable));
            let lexed = Lexer::new(&source).tokenize();
            assert!(
                lexed.diagnostics.is_empty(),
                "{path}: {:?}",
                lexed.diagnostics
            );
            let reference =
                xiao_syntax::MonitorReference::parse(&source, lexed.tokens[0].span()).unwrap();
            assert_eq!(reference.kind, entry.kind);
        }
    }
}

#[test]
/// 命名标在表尾/EOF 仍属表域，函数体缩进不能借用父域。
fn named_scope_and_table_tail() {
    let text = "# @fhook.freq(top())\ndef top() -> int\n    return 1\n[T]\n    def method(self) -> int\n        return 1\n    # @fhook.freq(method())";
    let source = SourceFile::new(text.to_owned());
    let parsed = parse(&source);
    assert!(parsed.is_success(), "{:?}", parsed.diagnostics);
    let program = parsed.program.unwrap();
    assert!(
        program
            .type_directives
            .iter()
            .all(|label| label.target.is_some())
    );
    for text in [
        "def f() -> int\n    # @fhook.freq(f())\n    return 1\n",
        "# @fhook.freq(T.f())\n[T]\n    def f(self) -> int\n        return 1\n",
    ] {
        let source = SourceFile::new(text.to_owned());
        let parsed = parse(&source);
        if !parsed.has_errors() {
            assert!(parsed.program.unwrap().type_directives[0].target.is_none());
        } else {
            assert_eq!(parsed.diagnostics[0].code(), "X25-LABEL-FHOOK-005");
        }
    }
}

#[test]
/// 名称绑定槽同样不能重置只读监视/计数变量。
fn binding_positions_are_read_only() {
    for variable in ["moni", "freq"] {
        for text in [
            format!("bool \\#{variable}(f()) = true\n"),
            format!("const \\#{variable}(f()) = 1\n"),
            format!("for \\#{variable}(f()) in [1]\n    print(1)\n"),
            format!("def f(\\#{variable}(f())) -> int\n    return 1\n"),
        ] {
            let source = SourceFile::new(text.clone());
            let parsed = parse(&source);
            assert!(
                parsed
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code() == "X25-LABEL-FHOOK-004"),
                "{text}: {:?}",
                parsed.diagnostics
            );
        }
    }
}

#[test]
/// 引用的空白、括号和实参错误对两族统一 005。
fn both_families_invalid_references() {
    for family in ["moni", "freq"] {
        for path in [
            "foo",
            "foo(1)",
            "foo( )",
            "foo() ",
            "foo ()",
            "...foo()",
            "a..foo()",
            "`a`.f()",
            "`bad\\q`()",
            "`bad name`()",
        ] {
            let source = SourceFile::new(format!(r"\#{family}({path})"));
            let parsed = parse(&source);
            assert!(
                parsed
                    .diagnostics
                    .iter()
                    .any(|d| d.code() == "X25-LABEL-FHOOK-005"),
                "{family} {path}: {:?}",
                parsed.diagnostics
            );
            assert!(
                !parsed
                    .diagnostics
                    .iter()
                    .any(|d| d.code() == "X25-LABEL-FHOOK-003")
            );
        }
    }
}
