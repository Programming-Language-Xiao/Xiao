//! Xiao P0/P1/C2-A 解析器与可恢复诊断。
//!
//! 解析器消费词法器提供的稳定 Token 流，构造 AST 并尽可能从错误中恢复；它不做
//! 类型推断、容器边界检查或执行。与词法器分离后，语法策略可以独立演进；
//! C2-A 仅增加集合/字典花括号消歧和集合字面量结构，不创建运行时集合。

/// 05-A 导入语句解析扩展；模块名与文件名不同，因此保留显式路径。
#[path = "parser/imports.rs"]
mod import_parser;
/// P0/P1 语句、表头、函数和控制流解析。
mod statements;

use xiao_diagnostics::Diagnostic;
use xiao_source::{SourceFile, SourceSpan};

use crate::ast::{
    AssignmentOperator, BinaryOperator, CallArgument, CallArgumentKind, DeclaredType, DictEntry,
    DictKey, EntryMode, Expression, FunctionTypeAnnotation, LiteralKind, Name, Program,
    ResourceKind, ScalarType, SetTypeAnnotation, Statement, TypeTerm, UnaryOperator,
};
use crate::diagnostics::*;
use crate::lexer::Lexer;
use crate::selectors::{IndexPath, PathSegment, RandomMode, Selector, SelectorItem};
use crate::token::{KeywordKind, Token, TokenKind};

/// 词法和 P1 语法解析的统一结果。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseResult {
    /// 错误恢复后得到的程序；对可恢复错误尽量返回部分根节点。
    pub program: Option<Program>,
    /// 按阶段顺序收集的词法和语法诊断。
    pub diagnostics: Vec<ParseDiagnostic>,
}

impl ParseResult {
    /// 判断结果中是否包含错误级别诊断。
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }

    /// 判断结果是否无错误且包含程序根节点。
    #[must_use]
    pub fn is_success(&self) -> bool {
        self.program.is_some() && !self.has_errors()
    }
}

/// P1 解析诊断沿用统一结构化诊断类型。
pub type ParseDiagnostic = Diagnostic;

/// 从已经验证的源码建立 P1 解析器。
///
/// 构造时会完整运行一次 L2 词法器；词法诊断会保留在最终
/// [`ParseResult::diagnostics`] 中，解析阶段不会重复报告同一个 `Invalid`
/// Token 的词法错误。
pub struct Parser<'source> {
    source: &'source SourceFile,
    tokens: Vec<Token>,
    diagnostics: Vec<ParseDiagnostic>,
    cursor: usize,
    /// 当前处于括号、方括号或步长花括号的层数；其中的换行是软换行。
    soft_newline_depth: usize,
    /// 当前处于字典列值列表的层数；用于把前缀 `>` 识别为闭分隔符。
    angle_depth: usize,
    /// 当前正在解析的缩进块层数；用于决定顶层条件链是否需要消费
    /// 其最后一个延迟产生的 `Dedent`。
    block_context_depth: usize,
    type_directives: Vec<crate::TypeDirective>,
}

impl<'source> Parser<'source> {
    /// 创建位于源码开头的 P1 解析器。
    #[must_use]
    pub fn new(source: &'source SourceFile) -> Self {
        let lexical = Lexer::new(source).tokenize();
        Self {
            source,
            tokens: lexical.tokens,
            diagnostics: lexical.diagnostics,
            cursor: 0,
            soft_newline_depth: 0,
            angle_depth: 0,
            block_context_depth: 0,
            type_directives: lexical.type_directives,
        }
    }

    /// 解析整个源码并返回可恢复的 AST 与诊断。
    #[must_use]
    pub fn parse(mut self) -> ParseResult {
        let mut statements = Vec::new();
        let mut orphan_doc_comments = Vec::new();
        let mut pending_docs = Vec::new();
        let mut entry_mode = EntryMode::Script;

        while !self.at(TokenKind::Eof) {
            match self.current().kind() {
                TokenKind::Newline => {
                    self.bump();
                }
                TokenKind::DocComment => {
                    pending_docs.push(self.bump().span());
                }
                TokenKind::LeftBracket if self.starts_main_header() => {
                    let header_docs = std::mem::take(&mut pending_docs);
                    if !header_docs.is_empty() {
                        // `[main]` 是程序元数据，不绑定文档注释；保留为孤立文档，
                        // 避免在 AST 中伪造一个可执行表节点。
                        orphan_doc_comments.extend(header_docs);
                    }
                    let header_span = self.parse_main_header();
                    if let Some(header_span) = header_span {
                        if entry_mode.is_project() {
                            self.push_error(
                                INVALID_ENTRY_CODE,
                                "x04.parse.duplicate_main",
                                header_span,
                                "程序只能声明一个 [main] 入口".to_string(),
                            );
                        } else {
                            entry_mode = EntryMode::Project { span: header_span };
                        }
                    }
                }
                TokenKind::LeftBracket if self.starts_table_header() => {
                    let docs = std::mem::take(&mut pending_docs);
                    if let Some(statement) = self.parse_table_statement(docs) {
                        statements.push(statement);
                    }
                }
                TokenKind::Indent => {
                    orphan_doc_comments.append(&mut pending_docs);
                    let token = self.bump();
                    self.push_error(
                        UNSUPPORTED_BLOCK_CODE,
                        "x01.parse.unsupported_block",
                        token.span(),
                        "P0 尚不支持缩进代码块".to_string(),
                    );
                    self.skip_indented_region(&mut orphan_doc_comments);
                }
                TokenKind::Dedent => {
                    let token = self.bump();
                    if self.block_context_depth != 0 {
                        orphan_doc_comments.append(&mut pending_docs);
                        self.push_error(
                            UNSUPPORTED_BLOCK_CODE,
                            "x01.parse.unsupported_block",
                            token.span(),
                            "P0 不支持独立的反缩进 Token".to_string(),
                        );
                    }
                    // 复合语句可能在嵌套块一次收尾时留下多个合法的
                    // 顶层 Dedent；它们只是词法结构，不再重复报错。
                }
                _ => {
                    let docs = std::mem::take(&mut pending_docs);
                    if let Some(statement) = self.parse_statement(docs.clone()) {
                        statements.push(statement);
                    } else {
                        orphan_doc_comments.extend(docs);
                    }
                }
            }
        }
        orphan_doc_comments.append(&mut pending_docs);

        let span = self
            .source
            .span(0, self.source.len_bytes())
            .expect("源码整体区间必须有效");
        let mut program = Program {
            statements,
            orphan_doc_comments,
            span,
            entry_mode,
            type_directives: Vec::new(),
        };
        if !self.diagnostics.iter().any(Diagnostic::is_error) {
            program.type_directives = self.type_directives;
            crate::type_directives::bind(self.source, &mut program);
        }
        crate::day1::expand(self.source, &mut program.statements, &mut self.diagnostics);
        ParseResult {
            program: Some(program),
            diagnostics: self.diagnostics,
        }
    }

    /// 返回当前 Token；词法器始终保证序列末尾存在 `Eof`。
    fn current(&self) -> Token {
        self.tokens
            .get(self.cursor)
            .copied()
            .or_else(|| self.tokens.last().copied())
            .expect("词法结果至少包含 EOF Token")
    }

    /// 消费当前 Token；EOF 不会推进游标。
    fn bump(&mut self) -> Token {
        let token = self.current();
        if token.kind() != TokenKind::Eof && self.cursor < self.tokens.len() {
            self.cursor += 1;
        }
        token
    }

    /// 判断当前 Token 类别。
    fn at(&self, kind: TokenKind) -> bool {
        self.current().kind() == kind
    }

    /// 返回最近消费 Token 的结束偏移，用于带箭头函数头的源码区间。
    fn previous_span_end(&self) -> usize {
        self.tokens
            .get(self.cursor.saturating_sub(1))
            .map_or(self.current().span().start(), |token| token.span().end())
    }

    /// 判断当前位置是否明确进入 P2 标量/集合/常量声明语法。
    ///
    /// 标量关键字后只有紧跟名称时才视为声明；`int(value)` 等构造式调用
    /// 继续交给 P1 表达式解析。`set<...>` 只在声明起点识别，`set()` 仍
    /// 是普通调用表达式。
    fn starts_declaration(&self) -> bool {
        if self.at(TokenKind::Keyword(KeywordKind::Const)) {
            return true;
        }
        (is_type_keyword_token(self.current().kind())
            && self.lookahead_kind(1) != Some(TokenKind::LeftParen))
            || self.starts_set_type()
            || self.starts_concurrency_declaration()
            || (self.opaque_value_type().is_some()
                && self
                    .lookahead_kind(1)
                    .is_some_and(is_declaration_name_token))
    }

    /// 解析 `type name [= expression]` 或 `const [type] name = expression`。
    fn parse_declaration_statement(&mut self, leading_docs: Vec<SourceSpan>) -> Option<Statement> {
        let start = self.current().span().start();
        let is_const = self.at(TokenKind::Keyword(KeywordKind::Const));
        if is_const {
            self.bump();
        }

        let declared_type = self.parse_declared_type();

        if is_const && matches!(declared_type, Some(DeclaredType::Set(_))) {
            self.push_error(
                UNSUPPORTED_CONST_SET_TYPE_CODE,
                "x03.parse.const_set_type_not_supported",
                self.current().span(),
                "C2-B 尚未开放 const 集合类型声明".to_string(),
            );
            self.synchronize_to_boundary();
            return None;
        }

        if !is_declaration_name_token(self.current().kind()) {
            let span = self.current().span();
            self.push_error(
                INVALID_DECLARATION_TARGET_CODE,
                "x02.parse.invalid_declaration_target",
                span,
                "类型或 const 后必须是名称".to_string(),
            );
            self.synchronize_to_boundary();
            return None;
        }
        let target = self.parse_name();
        if target.monitor_reference(self.source).is_some() {
            self.push_error(
                FHOOK_READ_ONLY_CODE,
                "x25.label.fhook.read_only",
                target.span,
                "标生成变量不能声明或重置".to_owned(),
            );
        }
        let constraint_path = if self.at(TokenKind::LeftBracket) {
            self.parse_declaration_path()
        } else {
            None
        };

        if matches!(declared_type, Some(DeclaredType::Set(_))) && constraint_path.is_some() {
            self.push_error(
                UNSUPPORTED_SET_TYPE_PATH_CODE,
                "x03.parse.set_type_path_not_supported",
                constraint_path
                    .as_ref()
                    .map_or(target.span, IndexPath::span),
                "C2-B 的集合类型注解只能用于变量根声明".to_string(),
            );
            self.synchronize_to_boundary();
            return None;
        }

        if is_const && constraint_path.is_some() {
            self.push_error(
                UNSUPPORTED_CONST_PATH_CODE,
                "x03.parse.const_path_not_supported",
                constraint_path
                    .as_ref()
                    .map_or(target.span, IndexPath::span),
                "C0 尚未开放 const 的容器路径锁定语义".to_string(),
            );
            self.synchronize_to_boundary();
            return None;
        }

        if !is_const && is_statement_boundary(self.current().kind()) {
            let span = self.source_span(start, target.span.end());
            self.consume_newline();
            return Some(Statement::Declaration {
                target,
                declared_type: declared_type.expect("普通声明必须有显式类型注解"),
                constraint_path,
                value: None,
                leading_docs,
                span,
            });
        }

        if !self.at(TokenKind::Equal) {
            let span = self.current().span();
            let code = if is_const {
                MISSING_CONST_VALUE_CODE
            } else {
                INVALID_DECLARATION_CODE
            };
            let message_id = if is_const {
                "x02.parse.missing_const_value"
            } else {
                "x02.parse.invalid_declaration"
            };
            let message = if is_const {
                "const 声明必须包含初始化表达式"
            } else {
                "类型声明后只能跟初始化赋值或语句结束"
            };
            self.push_error(code, message_id, span, message.to_string());
            self.synchronize_to_boundary();
            return None;
        }
        self.bump();

        if is_statement_boundary(self.current().kind()) {
            let code = if is_const {
                MISSING_CONST_VALUE_CODE
            } else {
                INVALID_DECLARATION_CODE
            };
            let message_id = if is_const {
                "x02.parse.missing_const_value"
            } else {
                "x02.parse.invalid_declaration"
            };
            self.push_error(
                code,
                message_id,
                self.current().span(),
                "声明初始化表达式不能为空".to_string(),
            );
            self.synchronize_to_boundary();
            return None;
        }

        let value_diagnostics = self.diagnostics.len();
        let value = match self.parse_expression() {
            Some(value) => value,
            None => {
                if self.diagnostics.len() == value_diagnostics {
                    self.push_error(
                        INVALID_DECLARATION_CODE,
                        "x02.parse.invalid_declaration_value",
                        self.current().span(),
                        "声明初始化表达式无效".to_string(),
                    );
                }
                self.synchronize_to_boundary();
                return None;
            }
        };

        if !is_statement_boundary(self.current().kind()) {
            self.push_error(
                INVALID_DECLARATION_CODE,
                "x02.parse.invalid_declaration_tail",
                self.current().span(),
                "声明表达式后存在未预期内容".to_string(),
            );
            self.synchronize_to_boundary();
            return None;
        }
        let span = self.source_span(start, value.span().end());
        self.consume_newline();
        if is_const {
            Some(Statement::ConstDeclaration {
                target,
                declared_type,
                value,
                leading_docs,
                span,
            })
        } else {
            Some(Statement::Declaration {
                target,
                declared_type: declared_type.expect("普通声明必须有显式类型注解"),
                constraint_path,
                value: Some(value),
                leading_docs,
                span,
            })
        }
    }

    /// 专用类型名仅在声明和注解位置具有类型含义。
    pub(super) fn opaque_value_type(&self) -> Option<DeclaredType> {
        if !self.at(TokenKind::Identifier) {
            return None;
        }
        Some(match self.current().text(self.source) {
            "json_value" => DeclaredType::JsonValue,
            "decimal" => DeclaredType::Decimal,
            "fraction" => DeclaredType::Fraction,
            "random_state" => DeclaredType::RandomState,
            "regex_program" => DeclaredType::RegexProgram,
            "Secret" => DeclaredType::Secret,
            "AeadKey" => DeclaredType::AeadKey,
            "TlsSession" => DeclaredType::TlsSession,
            "HttpClient" => DeclaredType::HttpClient,
            "HttpResponse" => DeclaredType::HttpResponse,
            "RedisConnection" => DeclaredType::RedisConnection,
            "RedisResult" => DeclaredType::RedisResult,
            "HttpServer" => DeclaredType::HttpServer,
            "HttpRequest" => DeclaredType::HttpRequest,
            "SqliteConn" => DeclaredType::SqliteConn,
            "SqliteStmt" => DeclaredType::SqliteStmt,
            "SqliteTx" => DeclaredType::SqliteTx,
            "SqliteResult" => DeclaredType::SqliteResult,
            "PostgresConn" => DeclaredType::PostgresConn,
            "PostgresTx" => DeclaredType::PostgresTx,
            "PostgresStmt" => DeclaredType::PostgresStmt,
            "PostgresResult" => DeclaredType::PostgresResult,
            "MysqlConn" => DeclaredType::MysqlConn,
            "MysqlStmt" => DeclaredType::MysqlStmt,
            "MysqlTx" => DeclaredType::MysqlTx,
            "MysqlResult" => DeclaredType::MysqlResult,
            _ => return None,
        })
    }

    /// 解析标量或 `set<T | U>` 类型注解；`const` 的集合限制由调用方处理。
    fn parse_declared_type(&mut self) -> Option<DeclaredType> {
        if let Some(ty) = self.opaque_value_type() {
            self.bump();
            return Some(ty);
        }
        if is_scalar_type_token(self.current().kind()) {
            let token = self.bump();
            let scalar = ScalarType::from_keyword(
                token
                    .kind()
                    .keyword()
                    .expect("标量类型 Token 必须携带关键字"),
            )
            .expect("标量类型关键字必须映射到 ScalarType");
            return Some(DeclaredType::Scalar(scalar));
        }
        if let Some(keyword) = self.current().kind().keyword()
            && let Some(resource) = ResourceKind::from_keyword(keyword)
        {
            self.bump();
            return Some(DeclaredType::Resource(resource));
        }
        self.starts_set_type()
            .then(|| self.parse_set_type_annotation(false))
            .flatten()
            .map(DeclaredType::Set)
            .or_else(|| self.parse_concurrency_declared_type())
    }

    /// 判断当前位置是否为 D-1 乙规定的并发专用注解起点。
    ///
    /// 这些名称保持为普通标识符，避免扩大语言关键字集合；只有在声明或函数
    /// 注解位置，且后面紧跟 `<`（泛型句柄）或名称边界（`runtime`/`pool`）时
    /// 才获得类型含义。
    pub(super) fn starts_concurrency_type(&self) -> bool {
        if self.current().kind() != TokenKind::Identifier {
            return false;
        }
        let name = self.current().text(self.source);
        if !matches!(
            name,
            "thread" | "task" | "shared" | "shared_mut" | "lock_guard" | "runtime" | "pool"
        ) {
            return false;
        }
        match name {
            "runtime" | "pool" => self.lookahead_kind(1) != Some(TokenKind::LeftParen),
            _ => self.lookahead_kind(1) == Some(TokenKind::Less),
        }
    }

    /// 判断当前位置是否明确进入变量声明位置的并发专用注解。
    fn starts_concurrency_declaration(&self) -> bool {
        if !self.starts_concurrency_type() {
            return false;
        }
        match self.current().text(self.source) {
            "runtime" | "pool" => self
                .lookahead_kind(1)
                .is_some_and(is_declaration_name_token),
            _ => true,
        }
    }

    /// 判断当前位置是否像一个被禁止的通用 `Name<T>` 类型声明。
    pub(super) fn starts_invalid_generic_type(&self) -> bool {
        if self.current().kind() != TokenKind::Identifier
            || self.lookahead_kind(1) != Some(TokenKind::Less)
        {
            return false;
        }
        let Some(inner) = self.lookahead_kind(2) else {
            return false;
        };
        let Some(close) = self.lookahead_kind(3) else {
            return false;
        };
        let after = self.lookahead_kind(4);
        (is_type_keyword_token(inner) || inner == TokenKind::None || inner == TokenKind::Identifier)
            && close == TokenKind::Greater
            && after.is_some_and(is_declaration_name_token)
    }

    /// 解析声明位置的并发专用类型注解。
    fn parse_concurrency_declared_type(&mut self) -> Option<DeclaredType> {
        if !self.starts_concurrency_type() {
            return None;
        }
        let name = self.bump();
        let spelling = name.text(self.source);
        let simple = match spelling {
            "runtime" => return Some(DeclaredType::Runtime),
            "pool" => return Some(DeclaredType::Pool),
            _ => spelling,
        };
        let open = self.expect_delimiter(TokenKind::Less, name.span())?;
        self.soft_newline_depth += 1;
        self.skip_type_layout();
        let inner = self.parse_concurrency_inner_annotation();
        self.skip_type_layout();
        let close = self.expect_delimiter(TokenKind::Greater, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let inner = inner?;
        let value = Box::new(inner);
        Some(match simple {
            "thread" => DeclaredType::Thread(value),
            "task" => DeclaredType::Task(value),
            "shared" => DeclaredType::Shared(value),
            "shared_mut" => DeclaredType::SharedMut(value),
            "lock_guard" => DeclaredType::LockGuard(value),
            _ => {
                let span = close.map_or(name.span(), |token| token.span());
                self.push_error(
                    INVALID_FUNCTION_TYPE_CODE,
                    "x04.parse.invalid_concurrency_type",
                    span,
                    "未知并发类型注解".to_owned(),
                );
                return None;
            }
        })
    }

    /// 解析并发句柄的内部基础类型。保持专用语法范围，不接受任意 `Name<T>`。
    fn parse_concurrency_inner_annotation(&mut self) -> Option<FunctionTypeAnnotation> {
        if self.at(TokenKind::None) {
            self.bump();
            return Some(FunctionTypeAnnotation::None);
        }
        if is_scalar_type_token(self.current().kind()) {
            let token = self.bump();
            return ScalarType::from_keyword(token.kind().keyword()?)
                .map(FunctionTypeAnnotation::Scalar);
        }
        if let Some(keyword) = self.current().kind().keyword()
            && let Some(resource) = ResourceKind::from_keyword(keyword)
        {
            self.bump();
            return Some(FunctionTypeAnnotation::Resource(resource));
        }
        if self.starts_concurrency_type() {
            let declared = self.parse_concurrency_declared_type()?;
            return Some(match declared {
                DeclaredType::Thread(inner) => FunctionTypeAnnotation::Thread(inner),
                DeclaredType::Task(inner) => FunctionTypeAnnotation::Task(inner),
                DeclaredType::Runtime => FunctionTypeAnnotation::Runtime,
                DeclaredType::Pool => FunctionTypeAnnotation::Pool,
                DeclaredType::Shared(inner) => FunctionTypeAnnotation::Shared(inner),
                DeclaredType::SharedMut(inner) => FunctionTypeAnnotation::SharedMut(inner),
                DeclaredType::LockGuard(inner) => FunctionTypeAnnotation::LockGuard(inner),
                DeclaredType::Scalar(_)
                | DeclaredType::Set(_)
                | DeclaredType::Resource(_)
                | DeclaredType::JsonValue
                | DeclaredType::Decimal
                | DeclaredType::Fraction
                | DeclaredType::RandomState
                | DeclaredType::RegexProgram
                | DeclaredType::Secret
                | DeclaredType::AeadKey
                | DeclaredType::TlsSession
                | DeclaredType::HttpClient
                | DeclaredType::HttpResponse
                | DeclaredType::RedisConnection
                | DeclaredType::RedisResult
                | DeclaredType::HttpServer
                | DeclaredType::HttpRequest
                | DeclaredType::SqliteConn
                | DeclaredType::SqliteStmt
                | DeclaredType::SqliteTx
                | DeclaredType::SqliteResult
                | DeclaredType::PostgresConn
                | DeclaredType::PostgresTx
                | DeclaredType::PostgresStmt
                | DeclaredType::PostgresResult
                | DeclaredType::MysqlConn
                | DeclaredType::MysqlStmt
                | DeclaredType::MysqlTx
                | DeclaredType::MysqlResult => {
                    return None;
                }
            });
        }
        self.push_error(
            INVALID_FUNCTION_TYPE_CODE,
            "x04.parse.invalid_concurrency_type",
            self.current().span(),
            "并发句柄参数必须是基础类型或并发句柄类型".to_owned(),
        );
        None
    }

    /// 判断当前位置是否为未被反引号包裹的 `set<` 类型注解起点。
    fn starts_set_type(&self) -> bool {
        if self.current().kind() != TokenKind::Identifier
            || self.current().text(self.source) != "set"
            || self.lookahead_kind(1) != Some(TokenKind::Less)
        {
            return false;
        }
        // 无空格的 `set<...>` 是明确的类型前缀；带空格时，只有第三个
        // Token 已经是类型项才进入声明，避免把合法的 `set < value`
        // 比较表达式误判成集合声明。
        let adjacent = self
            .tokens
            .get(self.cursor + 1)
            .is_some_and(|less| self.current().span().end() == less.span().start());
        adjacent || self.lookahead_kind(2).is_some_and(is_set_type_term_token)
    }

    /// 解析 `set<T>` 或 `set<T | U>`，保留类型项源码区间。
    pub(super) fn parse_set_type_annotation(
        &mut self,
        allow_type_parameters: bool,
    ) -> Option<SetTypeAnnotation> {
        let open_name = self.bump();
        let open = if self.at(TokenKind::Less) {
            self.bump()
        } else {
            self.push_error(
                INVALID_SET_TYPE_ANNOTATION_CODE,
                "x03.parse.invalid_set_type_annotation",
                self.current().span(),
                "集合类型注解缺少左尖括号".to_string(),
            );
            return None;
        };
        self.soft_newline_depth += 1;
        self.skip_type_layout();
        let mut members = Vec::new();

        if self.at(TokenKind::Greater) {
            self.push_error(
                INVALID_SET_TYPE_ANNOTATION_CODE,
                "x03.parse.empty_set_type_annotation",
                self.current().span(),
                "集合类型注解至少需要一个类型项".to_string(),
            );
        } else {
            loop {
                let Some(term) = self.parse_set_type_term(allow_type_parameters) else {
                    self.recover_set_type_annotation();
                    break;
                };
                members.push(term);
                self.skip_type_layout();
                if !self.at(TokenKind::Pipe) {
                    break;
                }
                self.bump();
                self.skip_type_layout();
                if self.at(TokenKind::Greater) {
                    self.push_error(
                        INVALID_SET_TYPE_ANNOTATION_CODE,
                        "x03.parse.trailing_set_type_pipe",
                        self.current().span(),
                        "集合类型并集分隔符后缺少类型项".to_string(),
                    );
                    break;
                }
            }
        }

        self.skip_type_layout();
        let close = self.expect_delimiter(TokenKind::Greater, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let end = close.map_or_else(
            || {
                members
                    .last()
                    .map_or(open_name.span().end(), |_| open.span().end())
            },
            |token| token.span().end(),
        );
        Some(SetTypeAnnotation::new(
            members,
            self.source_span(open_name.span().start(), end),
        ))
    }

    /// 解析集合类型项；资源项的不可哈希限制由类型层统一诊断。
    fn parse_set_type_term(&mut self, allow_type_parameters: bool) -> Option<TypeTerm> {
        let token = self.current();
        if is_scalar_type_token(token.kind()) {
            self.bump();
            return ScalarType::from_keyword(
                token
                    .kind()
                    .keyword()
                    .expect("标量类型 Token 必须携带关键字"),
            )
            .map(TypeTerm::Scalar);
        }
        if token.kind() == TokenKind::None {
            self.bump();
            return Some(TypeTerm::None);
        }
        if let Some(keyword) = token.kind().keyword()
            && let Some(resource) = ResourceKind::from_keyword(keyword)
        {
            self.bump();
            return Some(TypeTerm::Resource(resource));
        }
        if allow_type_parameters
            && matches!(
                token.kind(),
                TokenKind::Identifier | TokenKind::BacktickIdentifier
            )
        {
            self.bump();
            return Some(TypeTerm::TypeParameter(
                token.text(self.source).trim_matches('`').to_owned(),
            ));
        }
        self.push_error(
            INVALID_SET_TYPE_ANNOTATION_CODE,
            "x03.parse.invalid_set_type_term",
            token.span(),
            "集合类型并集只接受基础类型项".to_string(),
        );
        None
    }

    /// 将非法类型项消费到闭尖括号或语句边界，保证后续声明仍可恢复。
    fn recover_set_type_annotation(&mut self) {
        while !matches!(
            self.current().kind(),
            TokenKind::Greater
                | TokenKind::Newline
                | TokenKind::Indent
                | TokenKind::Dedent
                | TokenKind::Eof
        ) {
            self.bump();
        }
    }

    /// 跳过集合类型注解中的布局 Token。
    ///
    /// `<` 目前仍是普通比较 Token，词法器不会为它单独维护分隔符深度；
    /// 因而多行注解可能携带 `Indent`/`Dedent`。这些 Token 在类型注解内
    /// 只表示格式，不应泄漏为顶层代码块。
    fn skip_type_layout(&mut self) {
        while matches!(
            self.current().kind(),
            TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent
        ) {
            self.bump();
        }
    }

    /// 解析声明后的单个精确数组路径；范围和多选留给 C1。
    fn parse_declaration_path(&mut self) -> Option<IndexPath> {
        let open = self.bump();
        self.soft_newline_depth += 1;
        self.skip_soft_newlines();
        let path = self.parse_index_path();
        self.skip_soft_newlines();
        let close = self.expect_delimiter(TokenKind::RightBracket, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        if close.is_none() {
            return path;
        }
        path
    }

    /// 解析一个名称 Token 或标量类型关键字。
    fn parse_name(&mut self) -> Name {
        let token = self.bump();
        Name {
            generated: None,
            span: token.span(),
            backticked: token.kind() == TokenKind::BacktickIdentifier,
        }
    }

    /// 使用最低绑定强度解析一个完整表达式。
    fn parse_expression(&mut self) -> Option<Expression> {
        self.parse_expression_bp(0)
    }

    /// Pratt 解析器的核心递归函数。
    fn parse_expression_bp(&mut self, minimum_binding_power: u8) -> Option<Expression> {
        self.skip_soft_newlines();
        let mut left = self.parse_prefix_expression()?;
        loop {
            self.skip_soft_newlines();
            // 字典列的 `>` 同时也是比较运算符。若它后面紧跟外层
            // 分隔符、后缀或不能作为比较右值起点的运算符，优先把它
            // 还原为当前字典列的闭分隔符；复杂比较可用括号明确边界。
            if self.angle_depth > 0
                && self.at(TokenKind::Greater)
                && matches!(
                    self.lookahead_kind(1),
                    Some(
                        TokenKind::Comma
                            | TokenKind::RightParen
                            | TokenKind::RightBracket
                            | TokenKind::RightBrace
                            | TokenKind::LeftParen
                            | TokenKind::LeftBracket
                            | TokenKind::LeftBrace
                            | TokenKind::Dot
                            | TokenKind::Plus
                            | TokenKind::Minus
                            | TokenKind::Star
                            | TokenKind::Slash
                            | TokenKind::FloorDiv
                            | TokenKind::Percent
                            | TokenKind::Power
                            | TokenKind::Keyword(KeywordKind::As)
                            | TokenKind::Greater
                            | TokenKind::Newline
                            | TokenKind::Eof,
                    ) | None
                )
            {
                break;
            }
            if let Some((operator, left_bp, right_bp, extra_tokens)) = self.current_infix() {
                if left_bp < minimum_binding_power {
                    break;
                }
                self.bump();
                for _ in 1..extra_tokens {
                    self.bump();
                }
                let right = match self.parse_expression_bp(right_bp) {
                    Some(right) => right,
                    None => {
                        self.push_error(
                            MISSING_EXPRESSION_CODE,
                            "x01.parse.missing_expression",
                            self.current().span(),
                            "二元运算符右侧缺少表达式".to_string(),
                        );
                        break;
                    }
                };
                let span = self.source_span(left.span().start(), right.span().end());
                left = Expression::Binary {
                    operator,
                    left: Box::new(left),
                    right: Box::new(right),
                    span,
                };
                continue;
            }
            break;
        }
        Some(left)
    }

    /// 解析一个前缀原子并继续处理其后缀。
    fn parse_prefix_expression(&mut self) -> Option<Expression> {
        let token = self.current();
        let expression = match token.kind() {
            kind if LiteralKind::from_token_kind(kind).is_some() => {
                self.bump();
                Expression::Literal {
                    kind: LiteralKind::from_token_kind(token.kind()).expect("已确认是字面量 Token"),
                    span: token.span(),
                }
            }
            TokenKind::MonitorReference => Expression::Name(self.parse_name()),
            kind if is_expression_name_token(kind) => Expression::Name(self.parse_name()),
            TokenKind::Plus | TokenKind::Minus => {
                self.bump();
                let operand = match self.parse_expression_bp(55) {
                    Some(operand) => operand,
                    None => {
                        self.push_error(
                            MISSING_EXPRESSION_CODE,
                            "x01.parse.missing_unary_operand",
                            token.span(),
                            "一元运算符后缺少表达式".to_string(),
                        );
                        return None;
                    }
                };
                let span = self.source_span(token.span().start(), operand.span().end());
                Expression::Unary {
                    operator: if token.kind() == TokenKind::Plus {
                        UnaryOperator::Plus
                    } else {
                        UnaryOperator::Minus
                    },
                    operand: Box::new(operand),
                    span,
                }
            }
            TokenKind::Keyword(KeywordKind::Not) => {
                self.bump();
                let operand = match self.parse_expression_bp(55) {
                    Some(operand) => operand,
                    None => {
                        self.push_error(
                            MISSING_EXPRESSION_CODE,
                            "x01.parse.missing_unary_operand",
                            token.span(),
                            "not 后缺少表达式".to_string(),
                        );
                        return None;
                    }
                };
                let span = self.source_span(token.span().start(), operand.span().end());
                Expression::Unary {
                    operator: UnaryOperator::Not,
                    operand: Box::new(operand),
                    span,
                }
            }
            TokenKind::LeftParen => self.parse_parenthesized_expression()?,
            TokenKind::LeftBracket => self.parse_array_literal()?,
            TokenKind::LeftBrace => self.parse_brace_literal()?,
            TokenKind::Less => self.parse_dict_column_literal()?,
            TokenKind::Keyword(KeywordKind::New) => self.parse_new_expression()?,
            _ => return None,
        };
        self.parse_postfix_expression(expression)
    }

    /// 解析圆括号分组表达式或 Python 风格元组字面量。
    fn parse_parenthesized_expression(&mut self) -> Option<Expression> {
        let open = self.bump();
        self.soft_newline_depth += 1;
        self.skip_soft_newlines();
        if self.at(TokenKind::RightParen) {
            let close = self.bump();
            self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
            return Some(Expression::TupleLiteral {
                elements: Vec::new(),
                span: self.source_span(open.span().start(), close.span().end()),
            });
        }
        let first = self.parse_expression_bp(0);
        let Some(first) = first else {
            self.push_error(
                MISSING_EXPRESSION_CODE,
                "x01.parse.missing_group_expression",
                open.span(),
                "括号中缺少表达式".to_string(),
            );
            let _ = self.expect_delimiter(TokenKind::RightParen, open.span());
            self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
            return None;
        };
        self.skip_soft_newlines();
        if !self.at(TokenKind::Comma) {
            let close = self.expect_delimiter(TokenKind::RightParen, open.span());
            self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
            let end = close.map_or(first.span().end(), |token| token.span().end());
            return Some(Expression::Group {
                expression: Box::new(first),
                span: self.source_span(open.span().start(), end),
            });
        }

        let mut elements = vec![first];
        while self.at(TokenKind::Comma) {
            self.bump();
            self.skip_soft_newlines();
            if self.at(TokenKind::RightParen) {
                break;
            }
            let Some(element) = self.parse_expression_bp(0) else {
                self.push_error(
                    MISSING_EXPRESSION_CODE,
                    "x01.parse.missing_tuple_element",
                    self.current().span(),
                    "元组逗号后缺少表达式".to_string(),
                );
                self.recover_delimited(TokenKind::RightParen);
                break;
            };
            elements.push(element);
            self.skip_soft_newlines();
        }
        let close = self.expect_delimiter(TokenKind::RightParen, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let end = close.map_or_else(
            || {
                elements
                    .last()
                    .map_or(open.span().end(), |element| element.span().end())
            },
            |token| token.span().end(),
        );
        Some(Expression::TupleLiteral {
            elements,
            span: self.source_span(open.span().start(), end),
        })
    }

    /// 解析 `new Type(args...)` 构造调用。
    fn parse_new_expression(&mut self) -> Option<Expression> {
        let keyword = self.bump();
        let callee = self.parse_new_callee(keyword.span())?;
        if self.at(TokenKind::LeftParen) {
            let call = self.parse_call_suffix(callee)?;
            let Expression::Call {
                callee,
                arguments,
                span,
            } = call
            else {
                unreachable!("parse_call_suffix 必然返回调用节点");
            };
            Some(Expression::NewCall {
                callee,
                arguments,
                span: self.source_span(keyword.span().start(), span.end()),
            })
        } else {
            let other = callee;
            self.push_error(
                MISSING_DELIMITER_CODE,
                "x01.parse.new_call_parentheses",
                other.span(),
                "new 构造调用必须带括号参数列表".to_string(),
            );
            Some(Expression::NewCall {
                span: self.source_span(keyword.span().start(), other.span().end()),
                callee: Box::new(other),
                arguments: Vec::new(),
            })
        }
    }

    /// 解析 `new` 后的构造目标，并允许用点号组成限定名称。
    fn parse_new_callee(&mut self, keyword_span: SourceSpan) -> Option<Expression> {
        let mut callee = if is_expression_name_token(self.current().kind()) {
            Expression::Name(self.parse_name())
        } else if self.at(TokenKind::LeftParen) {
            self.parse_parenthesized_expression()?
        } else {
            self.push_error(
                MISSING_EXPRESSION_CODE,
                "x01.parse.missing_new_callee",
                keyword_span,
                "new 后缺少构造目标".to_string(),
            );
            return None;
        };

        while self.at(TokenKind::Dot) {
            let dot = self.bump();
            if !is_expression_name_token(self.current().kind()) {
                self.push_error(
                    INVALID_EXPRESSION_CODE,
                    "x01.parse.missing_member_name",
                    dot.span(),
                    "点号后缺少成员名称".to_string(),
                );
                break;
            }
            let member = self.parse_name();
            let span = self.source_span(callee.span().start(), member.span.end());
            callee = Expression::Member {
                object: Box::new(callee),
                member,
                span,
            };
        }
        Some(callee)
    }

    /// 解析数组字面量。
    fn parse_array_literal(&mut self) -> Option<Expression> {
        let open = self.bump();
        self.soft_newline_depth += 1;
        self.skip_soft_newlines();
        let mut elements = Vec::new();
        if !self.at(TokenKind::RightBracket) {
            loop {
                let Some(element) = self.parse_expression_bp(0) else {
                    self.push_error(
                        MISSING_EXPRESSION_CODE,
                        "x03.parse.missing_array_element",
                        self.current().span(),
                        "数组逗号后缺少表达式".to_string(),
                    );
                    self.recover_delimited(TokenKind::RightBracket);
                    break;
                };
                elements.push(element);
                self.skip_soft_newlines();
                if !self.at(TokenKind::Comma) {
                    break;
                }
                self.bump();
                self.skip_soft_newlines();
                if self.at(TokenKind::RightBracket) {
                    break;
                }
            }
        }
        let close = self.expect_delimiter(TokenKind::RightBracket, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let end = close.map_or_else(
            || {
                elements
                    .last()
                    .map_or(open.span().end(), |element| element.span().end())
            },
            |token| token.span().end(),
        );
        Some(Expression::ArrayLiteral {
            elements,
            span: self.source_span(open.span().start(), end),
        })
    }

    /// 根据花括号首个逻辑条目区分集合与字典表。
    ///
    /// 空花括号保留给字典表；非空花括号在首个条目的后继 Token 为
    /// `=` 或 `:` 时按字典表入口解析（这样非法键也能得到容器诊断），
    /// 其余情况按集合值列表解析。换行只是花括号内部的软分隔，不参与
    /// 这种语法消歧。
    fn parse_brace_literal(&mut self) -> Option<Expression> {
        if self.brace_uses_dictionary_entries() {
            self.parse_dict_table_literal()
        } else {
            self.parse_set_literal()
        }
    }

    /// 判断当前左花括号是否应进入字典表解析。
    fn brace_uses_dictionary_entries(&self) -> bool {
        let mut logical = self
            .tokens
            .iter()
            .skip(self.cursor.saturating_add(1))
            .filter(|token| token.kind() != TokenKind::Newline);
        let Some(first) = logical.next().map(|token| token.kind()) else {
            return false;
        };
        if first == TokenKind::RightBrace {
            return true;
        }
        matches!(
            logical.next().map(|token| token.kind()),
            Some(TokenKind::Equal | TokenKind::Colon)
        )
    }

    /// 解析无序集合字面量。
    ///
    /// 元素按源码顺序暂存，仅用于 AST 的源码定位与稳定诊断；集合的
    /// 无序语义由后续类型/运行时阶段负责，语法层不重排元素。
    fn parse_set_literal(&mut self) -> Option<Expression> {
        let open = self.bump();
        self.soft_newline_depth += 1;
        self.skip_soft_newlines();
        let mut elements = Vec::new();

        if !self.at(TokenKind::RightBrace) {
            loop {
                let Some(element) = self.parse_expression_bp(0) else {
                    self.push_error(
                        MISSING_EXPRESSION_CODE,
                        "x03.parse.missing_set_element",
                        self.current().span(),
                        "集合逗号后缺少表达式".to_string(),
                    );
                    self.recover_delimited(TokenKind::RightBrace);
                    break;
                };
                elements.push(element);
                self.skip_soft_newlines();

                // 值后出现 `=` 表示本花括号在集合值之后混入了字典条目。
                if self.at(TokenKind::Equal) {
                    self.push_error(
                        INVALID_CONTAINER_ENTRY_CODE,
                        "x03.parse.mixed_brace_entries",
                        self.current().span(),
                        "花括号不能混合集合元素和字典键值条目".to_string(),
                    );
                    self.recover_delimited(TokenKind::RightBrace);
                    break;
                }
                if self.at(TokenKind::Colon) {
                    self.push_error(
                        INVALID_CONTAINER_ENTRY_CODE,
                        "x03.parse.invalid_set_separator",
                        self.current().span(),
                        "集合元素之间必须使用逗号分隔".to_string(),
                    );
                    self.recover_delimited(TokenKind::RightBrace);
                    break;
                }

                if self.at(TokenKind::Comma) {
                    self.bump();
                    self.skip_soft_newlines();
                    if self.at(TokenKind::RightBrace) {
                        break;
                    }
                    continue;
                }
                if !self.at(TokenKind::RightBrace) {
                    self.push_error(
                        INVALID_CONTAINER_ENTRY_CODE,
                        "x03.parse.missing_set_comma",
                        self.current().span(),
                        "集合元素之间必须使用逗号分隔".to_string(),
                    );
                    self.recover_delimited(TokenKind::RightBrace);
                }
                break;
            }
        }

        let close = self.expect_delimiter(TokenKind::RightBrace, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let end = close.map_or_else(
            || {
                elements
                    .last()
                    .map_or(open.span().end(), |element| element.span().end())
            },
            |token| token.span().end(),
        );
        Some(Expression::SetLiteral {
            elements,
            span: self.source_span(open.span().start(), end),
        })
    }

    /// 解析无序字典表字面量。
    fn parse_dict_table_literal(&mut self) -> Option<Expression> {
        let open = self.bump();
        let entries = self.parse_dict_entries(TokenKind::RightBrace);
        let close = self.expect_delimiter(TokenKind::RightBrace, open.span());
        let end = close.map_or_else(
            || {
                entries
                    .last()
                    .map_or(open.span().end(), |entry| entry.span.end())
            },
            |token| token.span().end(),
        );
        Some(Expression::DictTableLiteral {
            entries,
            span: self.source_span(open.span().start(), end),
        })
    }

    /// 解析保持顺序的字典列字面量。
    fn parse_dict_column_literal(&mut self) -> Option<Expression> {
        let open = self.bump();
        self.soft_newline_depth += 1;
        self.angle_depth += 1;
        self.skip_soft_newlines();
        let entries = self.parse_dict_entries(TokenKind::Greater);
        self.skip_soft_newlines();
        let close = self.expect_delimiter(TokenKind::Greater, open.span());
        self.angle_depth = self.angle_depth.saturating_sub(1);
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let end = close.map_or_else(
            || {
                entries
                    .last()
                    .map_or(open.span().end(), |entry| entry.span.end())
            },
            |token| token.span().end(),
        );
        Some(Expression::DictColumnLiteral {
            entries,
            span: self.source_span(open.span().start(), end),
        })
    }

    /// 解析字典容器共用的键值条目列表。
    fn parse_dict_entries(&mut self, close: TokenKind) -> Vec<DictEntry> {
        self.soft_newline_depth += 1;
        self.skip_soft_newlines();
        let mut entries = Vec::new();
        if !self.at(close) {
            loop {
                let key_token = self.current();
                let key = match key_token.kind() {
                    TokenKind::Identifier | TokenKind::BacktickIdentifier => {
                        self.bump();
                        DictKey::Name(Name {
                            generated: None,
                            span: key_token.span(),
                            backticked: key_token.kind() == TokenKind::BacktickIdentifier,
                        })
                    }
                    TokenKind::String => {
                        self.bump();
                        DictKey::String(key_token.span())
                    }
                    _ => {
                        self.push_error(
                            INVALID_CONTAINER_CODE,
                            "x03.parse.invalid_dict_key",
                            key_token.span(),
                            "字典键必须是名称或字符串".to_string(),
                        );
                        self.recover_delimited(close);
                        break;
                    }
                };
                if !self.at(TokenKind::Equal) {
                    self.push_error(
                        INVALID_CONTAINER_ENTRY_CODE,
                        "x03.parse.missing_dict_equal",
                        self.current().span(),
                        "字典键后必须使用 = 连接值".to_string(),
                    );
                    self.recover_delimited(close);
                    break;
                }
                self.bump();
                let Some(value) = self.parse_expression_bp(0) else {
                    self.push_error(
                        INVALID_CONTAINER_ENTRY_CODE,
                        "x03.parse.missing_dict_value",
                        self.current().span(),
                        "字典键值对缺少值表达式".to_string(),
                    );
                    self.recover_delimited(close);
                    break;
                };
                let span = self.source_span(key.span().start(), value.span().end());
                entries.push(DictEntry { key, value, span });
                self.skip_soft_newlines();
                if !self.at(TokenKind::Comma) {
                    break;
                }
                self.bump();
                self.skip_soft_newlines();
                if self.at(close) {
                    break;
                }
            }
        }
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        entries
    }

    /// 消费一个分隔容器中的错误内容，保留闭分隔符供调用方处理。
    fn recover_delimited(&mut self, close: TokenKind) {
        while self.current().kind() != close && self.current().kind() != TokenKind::Eof {
            self.bump();
        }
    }

    /// 循环解析调用、成员、转换、步长和选择器后缀。
    fn parse_postfix_expression(&mut self, mut expression: Expression) -> Option<Expression> {
        loop {
            match self.current().kind() {
                TokenKind::LeftParen => {
                    expression = self.parse_call_suffix(expression)?;
                }
                TokenKind::Dot => {
                    let dot = self.bump();
                    if !is_expression_name_token(self.current().kind()) {
                        self.push_error(
                            INVALID_EXPRESSION_CODE,
                            "x01.parse.missing_member_name",
                            dot.span(),
                            "点号后缺少成员名称".to_string(),
                        );
                        break;
                    }
                    let member = self.parse_name();
                    let span = self.source_span(expression.span().start(), member.span.end());
                    expression = Expression::Member {
                        object: Box::new(expression),
                        member,
                        span,
                    };
                }
                TokenKind::Keyword(KeywordKind::As) => {
                    let as_token = self.bump();
                    let target_token = self.current();
                    let target = match target_token
                        .kind()
                        .keyword()
                        .and_then(ScalarType::from_keyword)
                    {
                        Some(target) => {
                            self.bump();
                            target
                        }
                        None => {
                            self.push_error(
                                INVALID_CAST_TARGET_CODE,
                                "x01.parse.invalid_cast_target",
                                target_token.span(),
                                "as 后只能使用受支持的标量类型".to_string(),
                            );
                            if !is_statement_boundary(target_token.kind()) {
                                self.bump();
                            }
                            break;
                        }
                    };
                    let span =
                        self.source_span(expression.span().start(), target_token.span().end());
                    let _ = as_token;
                    expression = Expression::Cast {
                        expression: Box::new(expression),
                        target,
                        span,
                    };
                }
                TokenKind::LeftBrace => {
                    let brace = self.bump();
                    self.soft_newline_depth += 1;
                    self.skip_soft_newlines();
                    let step = self.parse_expression_bp(0);
                    self.skip_soft_newlines();
                    let close = self.expect_delimiter(TokenKind::RightBrace, brace.span());
                    self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
                    let Some(step) = step else {
                        self.push_error(
                            INVALID_SELECTOR_CODE,
                            "x01.parse.missing_step",
                            brace.span(),
                            "步长花括号中缺少表达式".to_string(),
                        );
                        break;
                    };
                    if !matches!(self.current().kind(), TokenKind::LeftBracket) {
                        self.push_error(
                            INVALID_SELECTOR_CODE,
                            "x01.parse.step_without_selector",
                            close.map_or(brace.span(), |token| token.span()),
                            "步长后必须紧跟方括号选择器".to_string(),
                        );
                        break;
                    }
                    expression = self.parse_selector_suffix(expression, Some(step))?;
                }
                TokenKind::LeftBracket => {
                    expression = self.parse_selector_suffix(expression, None)?;
                }
                _ => break,
            }
        }
        Some(expression)
    }

    /// 解析普通调用后缀。
    fn parse_call_suffix(&mut self, callee: Expression) -> Option<Expression> {
        let open = self.bump();
        self.soft_newline_depth += 1;
        self.skip_soft_newlines();
        let mut arguments = Vec::new();
        if !self.at(TokenKind::RightParen) {
            loop {
                let Some(argument) = self.parse_call_argument() else {
                    self.push_error(
                        MISSING_EXPRESSION_CODE,
                        "x01.parse.missing_call_argument",
                        self.current().span(),
                        "调用参数缺少表达式".to_string(),
                    );
                    self.recover_call_arguments();
                    break;
                };
                arguments.push(argument);
                self.skip_soft_newlines();
                if self.at(TokenKind::Comma) {
                    self.bump();
                    self.skip_soft_newlines();
                    if self.at(TokenKind::RightParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.skip_soft_newlines();
        let close = self.expect_delimiter(TokenKind::RightParen, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let end = close.map_or_else(
            || {
                arguments
                    .last()
                    .map_or(open.span().end(), |arg| arg.span().end())
            },
            |token| token.span().end(),
        );
        Some(Expression::Call {
            callee: Box::new(callee.clone()),
            arguments,
            span: self.source_span(callee.span().start(), end),
        })
    }

    /// 解析位置、关键字、`*` 和 `**` 调用参数。
    fn parse_call_argument(&mut self) -> Option<CallArgument> {
        let start = self.current().span();
        if self.at(TokenKind::Star) || self.at(TokenKind::Power) {
            let prefix = self.bump();
            let kind = if prefix.kind() == TokenKind::Power || self.at(TokenKind::Star) {
                if prefix.kind() != TokenKind::Power {
                    self.bump();
                }
                CallArgumentKind::DoubleStar
            } else {
                CallArgumentKind::Star
            };
            let value = self.parse_expression_bp(0)?;
            return Some(CallArgument {
                name: None,
                span: self.source_span(start.start(), value.span().end()),
                value,
                kind,
            });
        }
        if is_declaration_name_token(self.current().kind())
            && self.lookahead_kind(1) == Some(TokenKind::Equal)
        {
            let name = self.parse_name();
            self.bump();
            let value = self.parse_expression_bp(0)?;
            return Some(CallArgument {
                name: Some(name),
                span: self.source_span(start.start(), value.span().end()),
                value,
                kind: CallArgumentKind::Keyword,
            });
        }
        let value = self.parse_expression_bp(0)?;
        Some(CallArgument::positional(value))
    }

    /// 解析一个带可选步长的方括号选择器。
    fn parse_selector_suffix(
        &mut self,
        source: Expression,
        step: Option<Expression>,
    ) -> Option<Expression> {
        let open = self.bump();
        self.soft_newline_depth += 1;
        self.skip_soft_newlines();
        let mut items = Vec::new();
        let mut stopped_at_statement_boundary = false;

        if self.at(TokenKind::RightBracket) {
            self.push_error(
                INVALID_SELECTOR_CODE,
                "x01.parse.empty_selector",
                open.span(),
                "方括号选择器不能为空".to_string(),
            );
        } else {
            loop {
                let item = self.parse_selector_item();
                let item_failed = item.is_none();
                if let Some(item) = item {
                    items.push(item);
                } else {
                    self.recover_selector_item();
                }
                // 选择器内部的换行通常是软换行，但错误项后若下一枚
                // Token 已经落在换行处，优先把它当作顶层同步点，避免
                // 未闭合的 `[` 吞掉下一条语句。
                if item_failed && self.at(TokenKind::Newline) {
                    // 若换行后紧跟逗号或右方括号，仍把它视为选择器
                    // 内部的软换行；否则把换行交还外层语句恢复。
                    if !matches!(
                        self.lookahead_non_newline_kind(),
                        Some(TokenKind::Comma | TokenKind::RightBracket)
                    ) {
                        stopped_at_statement_boundary = true;
                        break;
                    }
                }
                if self.at(TokenKind::Newline)
                    && !matches!(
                        self.lookahead_non_newline_kind(),
                        Some(TokenKind::Comma | TokenKind::RightBracket)
                    )
                {
                    // 已完成的选择项后若没有逗号/右括号，换行很可能
                    // 是下一条顶层语句的边界；不要为了软换行而吞掉它。
                    stopped_at_statement_boundary = true;
                    break;
                }
                self.skip_soft_newlines();
                if self.at(TokenKind::Comma) {
                    let comma = self.bump();
                    self.skip_soft_newlines();
                    if self.at(TokenKind::RightBracket) {
                        self.push_error(
                            INVALID_SELECTOR_CODE,
                            "x01.parse.trailing_selector_comma",
                            comma.span(),
                            "选择器不能以逗号结尾".to_string(),
                        );
                        break;
                    }
                    if self.at(TokenKind::Eof) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }

        if !stopped_at_statement_boundary {
            self.skip_soft_newlines();
        }
        let close = self.expect_delimiter(TokenKind::RightBracket, open.span());
        self.soft_newline_depth = self.soft_newline_depth.saturating_sub(1);
        let end = close.map_or_else(
            || {
                items
                    .last()
                    .map_or(open.span().end(), |item| item.span().end())
            },
            |token| token.span().end(),
        );
        let selector = Selector::new(items, self.source_span(open.span().start(), end));
        let span = self.source_span(source.span().start(), end);
        Some(Expression::Selector {
            source: Box::new(source),
            step: step.map(Box::new),
            selector,
            span,
        })
    }

    /// 将调用参数中的错误输入消费到右括号或 EOF。
    fn recover_call_arguments(&mut self) {
        while !matches!(
            self.current().kind(),
            TokenKind::RightParen | TokenKind::Eof
        ) {
            self.bump();
        }
    }

    /// 解析一个选择项：精确、范围、边界、全选或随机项。
    fn parse_selector_item(&mut self) -> Option<SelectorItem> {
        let first = self.current();
        match first.kind() {
            TokenKind::Equal => {
                self.bump();
                Some(SelectorItem::All { span: first.span() })
            }
            TokenKind::Question | TokenKind::BangQuestion => {
                let mode = if first.kind() == TokenKind::Question {
                    RandomMode::WithoutReplacement
                } else {
                    RandomMode::WithReplacement
                };
                self.bump();
                self.skip_soft_newlines();
                if selector_item_boundary(self.current().kind()) {
                    self.push_error(
                        INVALID_SELECTOR_CODE,
                        "x01.parse.missing_random_count",
                        first.span(),
                        "随机选择前缀后缺少数量表达式".to_string(),
                    );
                    return None;
                }
                let count_diagnostics = self.diagnostics.len();
                let count = match self.parse_expression_bp(0) {
                    Some(count) => count,
                    None => {
                        if self.diagnostics.len() == count_diagnostics {
                            self.push_error(
                                INVALID_SELECTOR_CODE,
                                "x01.parse.invalid_random_count",
                                first.span(),
                                "随机选择数量不是有效表达式".to_string(),
                            );
                        }
                        return None;
                    }
                };
                let span = self.source_span(first.span().start(), count.span().end());
                Some(SelectorItem::Random {
                    mode,
                    count: Box::new(count),
                    span,
                })
            }
            TokenKind::Less
            | TokenKind::LessEqual
            | TokenKind::Greater
            | TokenKind::GreaterEqual => {
                self.bump();
                let endpoint_diagnostics = self.diagnostics.len();
                let endpoint = match self.parse_index_path() {
                    Some(endpoint) => endpoint,
                    None => {
                        if self.diagnostics.len() == endpoint_diagnostics {
                            self.push_error(
                                INVALID_SELECTOR_CODE,
                                "x01.parse.missing_range_endpoint",
                                first.span(),
                                "单边范围缺少路径端点".to_string(),
                            );
                        }
                        return None;
                    }
                };
                let (start, end, include_start, include_end) = match first.kind() {
                    TokenKind::Less => (None, Some(endpoint), false, false),
                    TokenKind::LessEqual => (None, Some(endpoint), false, true),
                    TokenKind::Greater => (Some(endpoint), None, false, false),
                    TokenKind::GreaterEqual => (Some(endpoint), None, true, false),
                    _ => unreachable!("已由 match 过滤边界运算符"),
                };
                let endpoint_end = start
                    .as_ref()
                    .or(end.as_ref())
                    .expect("单边范围必须有端点")
                    .span()
                    .end();
                Some(SelectorItem::OpenRange {
                    start,
                    end,
                    include_start,
                    include_end,
                    span: self.source_span(first.span().start(), endpoint_end),
                })
            }
            _ => {
                let checkpoint = self.cursor;
                let diagnostics_checkpoint = self.diagnostics.len();
                let start_token = self.current().span();
                let Some(start) = self.parse_index_path() else {
                    if !selector_expression_start(self.current().kind()) {
                        return None;
                    }
                    self.cursor = checkpoint;
                    self.diagnostics.truncate(diagnostics_checkpoint);
                    let expression = self.parse_expression_bp(0)?;
                    return Some(SelectorItem::ExactExpression {
                        span: expression.span(),
                        expression: Box::new(expression),
                    });
                };
                if !matches!(
                    self.current().kind(),
                    TokenKind::RightBracket
                        | TokenKind::Comma
                        | TokenKind::Tilde
                        | TokenKind::Newline
                ) {
                    if !selector_expression_start(self.current().kind())
                        && !selector_expression_continuation(self.current().kind())
                    {
                        return Some(SelectorItem::Exact {
                            span: self.source_span(start_token.start(), start.span().end()),
                            path: start,
                        });
                    }
                    self.cursor = checkpoint;
                    self.diagnostics.truncate(diagnostics_checkpoint);
                    let expression = self.parse_expression_bp(0)?;
                    return Some(SelectorItem::ExactExpression {
                        span: self.source_span(start_token.start(), expression.span().end()),
                        expression: Box::new(expression),
                    });
                }
                if self.at(TokenKind::Tilde) {
                    self.bump();
                    let end_diagnostics = self.diagnostics.len();
                    let end = match self.parse_index_path() {
                        Some(end) => end,
                        None => {
                            if self.diagnostics.len() == end_diagnostics {
                                self.push_error(
                                    INVALID_SELECTOR_CODE,
                                    "x01.parse.missing_range_endpoint",
                                    first.span(),
                                    "闭区间缺少右侧路径端点".to_string(),
                                );
                            }
                            return None;
                        }
                    };
                    Some(SelectorItem::Range {
                        span: self.source_span(first.span().start(), end.span().end()),
                        start,
                        end,
                    })
                } else {
                    Some(SelectorItem::Exact {
                        span: self.source_span(first.span().start(), start.span().end()),
                        path: start,
                    })
                }
            }
        }
    }

    /// 解析由 `/` 连接的数字或名称路径。
    fn parse_index_path(&mut self) -> Option<IndexPath> {
        let first = self.current();
        let mut segments = Vec::new();
        loop {
            let segment = self.parse_path_segment()?;
            let end = segment.span().end();
            segments.push(segment);
            if self.at(TokenKind::Slash) {
                self.bump();
                if selector_item_boundary(self.current().kind()) {
                    self.push_error(
                        INVALID_SELECTOR_CODE,
                        "x01.parse.missing_path_segment",
                        self.current().span(),
                        "路径分隔符后缺少路径段".to_string(),
                    );
                    return None;
                }
                continue;
            }
            return Some(IndexPath::new(
                segments,
                self.source_span(first.span().start(), end),
            ));
        }
    }

    /// 解析一个数字或名称路径段。
    fn parse_path_segment(&mut self) -> Option<PathSegment> {
        let token = self.current();
        match token.kind() {
            TokenKind::Integer => {
                self.bump();
                Some(PathSegment::Integer {
                    span: token.span(),
                    negative: false,
                })
            }
            TokenKind::Minus => {
                self.bump();
                let number = self.current();
                if number.kind() != TokenKind::Integer {
                    self.push_error(
                        INVALID_SELECTOR_CODE,
                        "x01.parse.invalid_path_segment",
                        token.span(),
                        "负索引后必须是十进制整数".to_string(),
                    );
                    return None;
                }
                self.bump();
                Some(PathSegment::Integer {
                    span: self.source_span(token.span().start(), number.span().end()),
                    negative: true,
                })
            }
            kind if is_expression_name_token(kind) => {
                self.bump();
                Some(PathSegment::Name(Name {
                    generated: None,
                    span: token.span(),
                    backticked: token.kind() == TokenKind::BacktickIdentifier,
                }))
            }
            // 这些 Token 表示调用方已经能够准确描述的“缺少路径段”边界。
            // 不在这里重复报告通用的非法路径段，避免 `1~]` 之类输入
            // 同时产生“非法路径段”和“缺少范围端点”两条诊断。
            TokenKind::Comma | TokenKind::RightBracket | TokenKind::Newline | TokenKind::Eof => {
                None
            }
            _ => {
                self.push_error(
                    INVALID_SELECTOR_CODE,
                    "x01.parse.invalid_path_segment",
                    token.span(),
                    "路径段必须是整数、普通名称或反引号名称".to_string(),
                );
                None
            }
        }
    }

    /// 将选择器内部的错误输入消费到逗号、右方括号或 EOF。
    fn recover_selector_item(&mut self) {
        while !matches!(
            self.current().kind(),
            TokenKind::Comma
                | TokenKind::RightBracket
                | TokenKind::Newline
                | TokenKind::Dedent
                | TokenKind::Eof
        ) {
            self.bump();
        }
    }

    /// 返回当前 Token 对应的中缀运算及其绑定强度。
    fn current_infix(&self) -> Option<(BinaryOperator, u8, u8, usize)> {
        let kind = self.current().kind();
        let result = match kind {
            TokenKind::Power => (BinaryOperator::Power, 60, 60, 1),
            TokenKind::Star => (BinaryOperator::Multiply, 50, 51, 1),
            TokenKind::Slash => (BinaryOperator::Divide, 50, 51, 1),
            TokenKind::FloorDiv => (BinaryOperator::FloorDivide, 50, 51, 1),
            TokenKind::Percent => (BinaryOperator::Remainder, 50, 51, 1),
            TokenKind::Plus => (BinaryOperator::Add, 40, 41, 1),
            TokenKind::Minus => (BinaryOperator::Subtract, 40, 41, 1),
            TokenKind::Ampersand => (BinaryOperator::Intersect, 25, 26, 1),
            TokenKind::Caret => (BinaryOperator::SymmetricDifference, 24, 25, 1),
            TokenKind::Less => (BinaryOperator::Less, 30, 31, 1),
            TokenKind::LessEqual => (BinaryOperator::LessEqual, 30, 31, 1),
            TokenKind::Greater => (BinaryOperator::Greater, 30, 31, 1),
            TokenKind::GreaterEqual => (BinaryOperator::GreaterEqual, 30, 31, 1),
            TokenKind::EqualEqual => (BinaryOperator::Equal, 30, 31, 1),
            TokenKind::BangEqual => (BinaryOperator::NotEqual, 30, 31, 1),
            TokenKind::Keyword(KeywordKind::In) => (BinaryOperator::In, 30, 31, 1),
            TokenKind::Keyword(KeywordKind::Is) => {
                if self.lookahead_kind(1) == Some(TokenKind::Keyword(KeywordKind::Not)) {
                    (BinaryOperator::IsNot, 30, 31, 2)
                } else {
                    (BinaryOperator::Is, 30, 31, 1)
                }
            }
            TokenKind::Keyword(KeywordKind::Not) => {
                if self.lookahead_kind(1) == Some(TokenKind::Keyword(KeywordKind::In)) {
                    (BinaryOperator::NotIn, 30, 31, 2)
                } else {
                    return None;
                }
            }
            TokenKind::Keyword(KeywordKind::And) => (BinaryOperator::And, 20, 21, 1),
            TokenKind::Keyword(KeywordKind::Or) => (BinaryOperator::Or, 10, 11, 1),
            _ => return None,
        };
        Some(result)
    }

    /// 查看相对当前位置的 Token 类别。
    fn lookahead_kind(&self, distance: usize) -> Option<TokenKind> {
        self.tokens
            .get(self.cursor.saturating_add(distance))
            .map(|token| token.kind())
    }

    /// 返回当前位置之后第一枚非换行 Token，用于错误恢复时判断软换行
    /// 后是否仍有选择器内部的逗号或闭分隔符。
    fn lookahead_non_newline_kind(&self) -> Option<TokenKind> {
        self.tokens
            .iter()
            .skip(self.cursor)
            .find(|token| token.kind() != TokenKind::Newline)
            .map(|token| token.kind())
    }

    /// 返回当前位置之前最近的非换行 Token 类别。
    fn previous_non_newline_kind(&self) -> Option<TokenKind> {
        self.tokens
            .get(..self.cursor)
            .into_iter()
            .flatten()
            .rev()
            .find(|token| token.kind() != TokenKind::Newline)
            .map(|token| token.kind())
    }

    /// 跳过括号、路径或步长内部的软换行。
    fn skip_soft_newlines(&mut self) {
        if self.soft_newline_depth == 0 {
            return;
        }
        while self.at(TokenKind::Newline) {
            self.bump();
        }
    }

    /// 期待一个配对分隔符；缺失时只报告错误，不吞掉同步点。
    fn expect_delimiter(&mut self, expected: TokenKind, opener: SourceSpan) -> Option<Token> {
        if self.at(expected) {
            return Some(self.bump());
        }
        let current = self.current();
        let span = if current.span().is_empty() {
            opener
        } else {
            current.span()
        };
        self.push_error(
            MISSING_DELIMITER_CODE,
            "x01.parse.missing_delimiter",
            span,
            format!("缺少配对分隔符 {:?}", expected),
        );
        None
    }

    /// 消费语句结尾的真实换行；`Dedent`/`Eof` 留给外层循环处理。
    fn consume_newline(&mut self) {
        if self.at(TokenKind::Newline) {
            self.bump();
        }
    }

    /// 报告完整表达式后仍未消费的语法尾部。
    fn report_unexpected_tail(&mut self) {
        if self.current().kind() != TokenKind::Invalid {
            self.push_error(
                UNSUPPORTED_EXPRESSION_CODE,
                "x01.parse.unsupported_expression",
                self.current().span(),
                "表达式后存在未预期的语法内容".to_string(),
            );
        }
    }

    /// 将错误输入消费到换行、反缩进或 EOF，以便继续解析后续语句。
    fn synchronize_to_boundary(&mut self) {
        loop {
            match self.current().kind() {
                TokenKind::Newline => {
                    self.bump();
                    break;
                }
                TokenKind::Dedent | TokenKind::Eof => break,
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// 跳过一个 P0 不支持的缩进区域，并保留其后的顶层语句和文档区间。
    fn skip_indented_region(&mut self, orphan_doc_comments: &mut Vec<SourceSpan>) {
        let mut depth = 1usize;
        while depth > 0 && !self.at(TokenKind::Eof) {
            match self.current().kind() {
                TokenKind::DocComment => {
                    orphan_doc_comments.push(self.bump().span());
                }
                TokenKind::Indent => {
                    depth += 1;
                    self.bump();
                }
                TokenKind::Dedent => {
                    depth -= 1;
                    self.bump();
                }
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// 追加一条带源码区间的解析错误。
    fn push_error(
        &mut self,
        code: &'static str,
        message_id: &'static str,
        span: SourceSpan,
        message: String,
    ) {
        self.diagnostics
            .push(Diagnostic::error_at(code, message_id, span, message));
    }

    /// 从两个已经验证的字节边界创建源码区间。
    fn source_span(&self, start: usize, end: usize) -> SourceSpan {
        self.source
            .span(start, end)
            .expect("Token 区间端点必须属于同一份 UTF-8 源码")
    }
}

/// 解析一个已经验证的 Xiao 源文件。
///
/// 这是 [`Parser::new`] 与 [`Parser::parse`] 的便捷入口，适合编译器前端
/// 和规格测试直接调用。
#[must_use]
pub fn parse(source: &SourceFile) -> ParseResult {
    Parser::new(source).parse()
}

/// 判断 Token 是否可以作为表达式中的名称。
///
/// 标量类型关键字在调用位置也作为名称保留，使 `bool(value)`、
/// `int(value)` 等构造式能够先进入统一调用 AST；类型检查阶段再决定
/// 其具体转换或构造语义。
fn is_expression_name_token(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Identifier
            | TokenKind::BacktickIdentifier
            | TokenKind::Keyword(
                KeywordKind::Int
                    | KeywordKind::Sint
                    | KeywordKind::Lint
                    | KeywordKind::Float
                    | KeywordKind::Sfloat
                    | KeywordKind::Lfloat
                    | KeywordKind::Str
                    | KeywordKind::Bool
            )
    )
}

/// 判断选择器中是否应尝试把路径起点解释为表达式。
fn selector_expression_start(kind: TokenKind) -> bool {
    is_expression_name_token(kind)
        || matches!(
            kind,
            TokenKind::Integer
                | TokenKind::Float
                | TokenKind::String
                | TokenKind::Boolean
                | TokenKind::None
                | TokenKind::Minus
                | TokenKind::LeftParen
                | TokenKind::LeftBracket
                | TokenKind::LeftBrace
                | TokenKind::Keyword(KeywordKind::New | KeywordKind::Not)
        )
}

/// 判断路径前缀后是否出现了需要回退并解析完整表达式的中缀/成员操作。
fn selector_expression_continuation(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::FloorDiv
            | TokenKind::Percent
            | TokenKind::Power
            | TokenKind::Ampersand
            | TokenKind::Caret
            | TokenKind::Less
            | TokenKind::LessEqual
            | TokenKind::Greater
            | TokenKind::GreaterEqual
            | TokenKind::EqualEqual
            | TokenKind::BangEqual
            | TokenKind::Keyword(
                KeywordKind::And
                    | KeywordKind::Or
                    | KeywordKind::In
                    | KeywordKind::Is
                    | KeywordKind::Not
            )
            | TokenKind::Dot
            | TokenKind::LeftBracket
    )
}

/// 判断 Token 是否为 P2 支持的标量类型关键字。
fn is_type_keyword_token(kind: TokenKind) -> bool {
    is_scalar_type_token(kind)
        || matches!(
            kind,
            TokenKind::Keyword(
                KeywordKind::File
                    | KeywordKind::Directory
                    | KeywordKind::Process
                    | KeywordKind::Resource
            )
        )
}

/// 判断 Token 是否为可用于声明或函数注解的标量类型关键字。
fn is_scalar_type_token(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Keyword(
            KeywordKind::Int
                | KeywordKind::Sint
                | KeywordKind::Lint
                | KeywordKind::Float
                | KeywordKind::Sfloat
                | KeywordKind::Lfloat
                | KeywordKind::Str
                | KeywordKind::Bool
        )
    )
}

/// 判断 Token 是否可以作为 `set<...>` 的首个类型项。
fn is_set_type_term_token(kind: TokenKind) -> bool {
    is_type_keyword_token(kind) || kind == TokenKind::None
}

/// 判断 Token 是否可作为声明目标名称。
fn is_declaration_name_token(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Identifier | TokenKind::BacktickIdentifier | TokenKind::MonitorReference
    )
}

/// 判断语法节点是否可作为表体成员。
fn is_table_member_statement(statement: &Statement) -> bool {
    matches!(
        statement,
        Statement::Assignment { .. }
            | Statement::Declaration { .. }
            | Statement::ConstDeclaration { .. }
            | Statement::Function { .. }
    )
}

/// 将词法赋值 Token 映射为 P1 赋值运算符。
fn assignment_operator(kind: TokenKind) -> Option<AssignmentOperator> {
    Some(match kind {
        TokenKind::Equal => AssignmentOperator::Assign,
        TokenKind::PlusEqual => AssignmentOperator::AddAssign,
        TokenKind::MinusEqual => AssignmentOperator::SubtractAssign,
        TokenKind::AmpersandEqual => AssignmentOperator::IntersectAssign,
        TokenKind::CaretEqual => AssignmentOperator::SymmetricDifferenceAssign,
        TokenKind::StarEqual => AssignmentOperator::MultiplyAssign,
        TokenKind::SlashEqual => AssignmentOperator::DivideAssign,
        TokenKind::FloorDivEqual => AssignmentOperator::FloorDivideAssign,
        TokenKind::PercentEqual => AssignmentOperator::RemainderAssign,
        TokenKind::PowerEqual => AssignmentOperator::PowerAssign,
        _ => return None,
    })
}

/// 判断表达式是否具备语法上的可赋值目标形状。
fn is_assignable_syntax(expression: &Expression) -> bool {
    matches!(
        expression,
        Expression::Name(_) | Expression::Member { .. } | Expression::Selector { .. }
    )
}

/// 判断选择器当前位置是否已经到达一个项目边界。
fn selector_item_boundary(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Comma
            | TokenKind::RightBracket
            | TokenKind::Newline
            | TokenKind::Dedent
            | TokenKind::Eof
    )
}

/// 判断 Token 是否是 P0 顶层语句边界。
fn is_statement_boundary(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
    )
}
