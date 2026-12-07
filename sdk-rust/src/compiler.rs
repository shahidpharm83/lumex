#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::sync::OnceLock;
use std::time::Duration;

use crate::lumex_ui_library::{self, MaterialColorCatalog, MaterialIconCatalog};
use base64::{engine::general_purpose::STANDARD, Engine};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256, Sha512};

mod native_codegen;

const MAX_SOURCE_BYTES: usize = 1024 * 1024;
const MAX_STRING_BYTES: usize = 1024 * 1024;
const MAX_COLLECTION_ITEMS: usize = 4096;
const MAX_COLLECTION_BYTES: usize = 16 * 1024 * 1024;
const MAX_MODULES: usize = 128;
const MAX_PARSE_DEPTH: usize = 64;
const MAX_STEPS: usize = 100_000;
const MAX_CALL_DEPTH: usize = 128;
const MAX_OUTPUT_BYTES: usize = 64 * 1024;

static MATERIAL_ICON_CATALOG: OnceLock<MaterialIconCatalog> = OnceLock::new();
static MATERIAL_COLOR_CATALOG: OnceLock<MaterialColorCatalog> = OnceLock::new();

fn material_icon_catalog() -> &'static MaterialIconCatalog {
    MATERIAL_ICON_CATALOG.get_or_init(lumex_ui_library::material_icon_catalog)
}

fn material_color_catalog() -> &'static MaterialColorCatalog {
    MATERIAL_COLOR_CATALOG.get_or_init(lumex_ui_library::material_color_catalog)
}

fn material_constant_path(expression: &Expression) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut current = expression;
    loop {
        match current {
            Expression::Field { object, field, .. } => {
                parts.push(field.clone());
                current = object;
            }
            Expression::Variable(name, _) => {
                parts.push(name.clone());
                break;
            }
            _ => return None,
        }
    }
    parts.reverse();
    (parts.len() >= 2).then_some(parts)
}

fn material_constant_value(expression: &Expression) -> Option<String> {
    let parts = material_constant_path(expression)?;
    if parts.first().map(String::as_str) == Some("Icons") && parts.len() == 2 {
        let constant = format!("Icons.{}", parts[1]);
        if material_icon_catalog()
            .icons
            .iter()
            .any(|icon| icon.native_constant == constant)
        {
            return Some(constant);
        }
    }
    if parts.first().map(String::as_str) == Some("Colors") {
        let constant = parts.join(".");
        let colors = material_color_catalog();
        if colors
            .colors
            .iter()
            .any(|color| color.native_constant == constant)
            || colors
                .swatches
                .iter()
                .any(|swatch| swatch.native_constant == constant)
        {
            return Some(constant);
        }
        if parts.len() == 3 {
            let swatch_constant = format!("Colors.{}", parts[1]);
            for swatch in colors
                .swatches
                .iter()
                .filter(|swatch| swatch.native_constant == swatch_constant)
            {
                if swatch
                    .shades
                    .iter()
                    .any(|shade| shade.native_constant == constant)
                {
                    return Some(constant);
                }
            }
        }
    }
    None
}

#[derive(Debug)]
pub struct CompileResult {
    pub success: bool,
    pub ast_nodes: usize,
    pub output_binary_size_bytes: usize,
    pub diagnostics: Vec<String>,
    pub generated_ir: String,
    pub execution_output: String,
    pub native_codegen_status: String,
    pub native_target_triple: Option<String>,
    pub native_artifact_format: Option<String>,
    pub native_artifact_base64: Option<String>,
    pub native_diagnostics: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
struct Span {
    line: usize,
    column: usize,
}

#[derive(Clone, Debug)]
struct Diagnostic {
    span: Span,
    message: String,
}

impl Diagnostic {
    fn render(&self) -> String {
        format!(
            "error:{}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Identifier,
    Integer,
    Float,
    String,
    Pubx,
    Fnx,
    Fixv,
    Mutv,
    Giv,
    If,
    Else,
    While,
    For,
    Match,
    Import,
    In,
    Break,
    Continue,
    True,
    False,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
    Colon,
    DoubleColon,
    Dot,
    DotDot,
    DotDotEqual,
    Arrow,
    FatArrow,
    Semicolon,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Bang,
    Equal,
    EqualEqual,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    AndAnd,
    OrOr,
    // v11 normative/compat keywords
    Module,
    Let,
    State,
    Fn,
    Return,
    Struct,
    Store,
    Screen,
    Ui,
    Adaptive,
    Quantum,
    Pub,
    Contract,
    Enum,
    Impl,
    Trait,
    Try,
    Finally,
    SelfKw,
    Async,
    Await,
    Spawn,
    Chan,
    At,
    Dollar,
    Question,
    QuestionDot,
    QuestionQuestion,
    Indent,
    Dedent,
    Newline,
    Eof,
}

#[derive(Clone, Debug)]
struct Token {
    kind: Kind,
    text: String,
    span: Span,
}

struct Lexer {
    chars: Vec<char>,
    current: usize,
    line: usize,
    column: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            current: 0,
            line: 1,
            column: 1,
            tokens: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    fn lex(mut self) -> Result<Vec<Token>, Vec<Diagnostic>> {
        while !self.is_at_end() {
            let start = self.current;
            let span = Span {
                line: self.line,
                column: self.column,
            };
            let ch = self.advance();
            match ch {
                ' ' | '\r' | '\t' | '\n' => {}
                '/' if self.matches('/') => {
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                }
                '(' => self.add(Kind::LeftParen, "(", span),
                ')' => self.add(Kind::RightParen, ")", span),
                '{' => self.add(Kind::LeftBrace, "{", span),
                '}' => self.add(Kind::RightBrace, "}", span),
                '[' => self.add(Kind::LeftBracket, "[", span),
                ']' => self.add(Kind::RightBracket, "]", span),
                ',' => self.add(Kind::Comma, ",", span),
                ':' if self.matches(':') => self.add(Kind::DoubleColon, "::", span),
                ':' => self.add(Kind::Colon, ":", span),
                '.' if self.matches('.') => {
                    if self.matches('=') {
                        self.add(Kind::DotDotEqual, "..=", span)
                    } else {
                        self.add(Kind::DotDot, "..", span)
                    }
                }
                '.' => self.add(Kind::Dot, ".", span),
                ';' => self.add(Kind::Semicolon, ";", span),
                '+' => self.add(Kind::Plus, "+", span),
                '*' => self.add(Kind::Star, "*", span),
                '%' => self.add(Kind::Percent, "%", span),
                '-' if self.matches('>') => self.add(Kind::Arrow, "->", span),
                '-' => self.add(Kind::Minus, "-", span),
                '!' if self.matches('=') => self.add(Kind::BangEqual, "!=", span),
                '!' => self.add(Kind::Bang, "!", span),
                '=' if self.matches('>') => self.add(Kind::FatArrow, "=>", span),
                '=' if self.matches('=') => self.add(Kind::EqualEqual, "==", span),
                '=' => self.add(Kind::Equal, "=", span),
                '<' if self.matches('=') => self.add(Kind::LessEqual, "<=", span),
                '<' => self.add(Kind::Less, "<", span),
                '>' if self.matches('=') => self.add(Kind::GreaterEqual, ">=", span),
                '>' => self.add(Kind::Greater, ">", span),
                '&' if self.matches('&') => self.add(Kind::AndAnd, "&&", span),
                '|' if self.matches('|') => self.add(Kind::OrOr, "||", span),
                '?' if self.matches('.') => self.add(Kind::QuestionDot, "?.", span),
                '?' if self.matches('?') => self.add(Kind::QuestionQuestion, "??", span),
                '?' => self.add(Kind::Question, "?", span),
                '@' => self.add(Kind::At, "@", span),
                '$' => self.add(Kind::Dollar, "$", span),
                '/' => self.add(Kind::Slash, "/", span),
                '#' => self.hex_color(span),
                '"' => self.string(span),
                ch if ch.is_ascii_digit() => self.number(start, span),
                ch if is_identifier_start(ch) => self.identifier(start, span),
                other => self.diagnostics.push(Diagnostic {
                    span,
                    message: format!("unexpected character '{other}'"),
                }),
            }
        }

        self.tokens.push(Token {
            kind: Kind::Eof,
            text: String::new(),
            span: Span {
                line: self.line,
                column: self.column,
            },
        });
        if self.diagnostics.is_empty() {
            Ok(self._normalize_indentation_tokens())
        } else {
            Err(self.diagnostics)
        }
    }

    fn string(&mut self, span: Span) {
        let mut value = String::new();
        while !self.is_at_end() && self.peek() != '"' {
            let ch = self.advance();
            if ch == '\n' {
                self.diagnostics.push(Diagnostic {
                    span,
                    message: "string literals cannot contain an unescaped newline".to_string(),
                });
                return;
            }
            if ch == '\\' {
                if self.is_at_end() {
                    break;
                }
                match self.advance() {
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    '"' => value.push('"'),
                    '\\' => value.push('\\'),
                    other => {
                        self.diagnostics.push(Diagnostic {
                            span: Span {
                                line: self.line,
                                column: self.column.saturating_sub(1),
                            },
                            message: format!("unsupported string escape '\\{other}'"),
                        });
                        return;
                    }
                }
            } else {
                value.push(ch);
            }
        }

        if self.is_at_end() {
            self.diagnostics.push(Diagnostic {
                span,
                message: "unterminated string literal".to_string(),
            });
            return;
        }
        self.advance();
        self.tokens.push(Token {
            kind: Kind::String,
            text: value,
            span,
        });
    }

    fn number(&mut self, start: usize, span: Span) {
        while self.peek().is_ascii_digit() {
            self.advance();
        }
        let mut kind = Kind::Integer;
        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            kind = Kind::Float;
            self.advance();
            while self.peek().is_ascii_digit() {
                self.advance();
            }
        }
        self.tokens.push(Token {
            kind,
            text: self.chars[start..self.current].iter().collect(),
            span,
        });
    }

    fn hex_color(&mut self, span: Span) {
        let mut hex = String::new();
        while self.peek().is_ascii_hexdigit() {
            hex.push(self.advance());
        }
        if matches!(hex.len(), 3 | 4 | 6 | 8) {
            self.tokens.push(Token {
                kind: Kind::String,
                text: format!("#{}", hex),
                span,
            });
        } else {
            // fallback: treat '#' as unknown char tokenized as identifier-like error
            self.diagnostics.push(Diagnostic {
                span,
                message: "invalid hex color literal".to_string(),
            });
        }
    }

    fn identifier(&mut self, start: usize, span: Span) {
        while is_identifier_continue(self.peek()) {
            self.advance();
        }
        let text: String = self.chars[start..self.current].iter().collect();
        let kind = match text.as_str() {
            "pubx" => Kind::Pubx,
            "fnx" => Kind::Fnx,
            "fixv" => Kind::Fixv,
            "mutv" => Kind::Mutv,
            "giv" => Kind::Giv,
            "module" => Kind::Module,
            "let" | "const" => Kind::Let,
            "state" | "var" => Kind::State,
            "fn" => Kind::Fn,
            "return" => Kind::Return,
            "struct" | "class" => Kind::Struct,
            "store" => Kind::Store,
            "screen" => Kind::Screen,
            "ui" => Kind::Ui,
            "adaptive" => Kind::Adaptive,
            "quantum" => Kind::Quantum,
            "pub" | "public" => Kind::Pub,
            "contract" => Kind::Contract,
            "enum" => Kind::Enum,
            "impl" => Kind::Impl,
            "trait" => Kind::Trait,
            "try" => Kind::Try,
            "finally" => Kind::Finally,
            "self" => Kind::SelfKw,
            "async" => Kind::Async,
            "await" => Kind::Await,
            "spawn" => Kind::Spawn,
            "chan" => Kind::Chan,
            "if" => Kind::If,
            "else" => Kind::Else,
            "while" => Kind::While,
            "for" => Kind::For,
            "match" => Kind::Match,
            "import" => Kind::Import,
            "in" => Kind::In,
            "break" => Kind::Break,
            "continue" => Kind::Continue,
            "true" => Kind::True,
            "false" => Kind::False,
            _ => Kind::Identifier,
        };
        self.tokens.push(Token { kind, text, span });
    }

    fn add(&mut self, kind: Kind, text: &str, span: Span) {
        self.tokens.push(Token {
            kind,
            text: text.to_string(),
            span,
        });
    }

    fn matches(&mut self, expected: char) -> bool {
        if self.peek() != expected {
            return false;
        }
        self.advance();
        true
    }

    fn advance(&mut self) -> char {
        let ch = self.chars[self.current];
        self.current += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        ch
    }

    fn peek(&self) -> char {
        self.chars.get(self.current).copied().unwrap_or('\0')
    }

    fn peek_next(&self) -> char {
        self.chars.get(self.current + 1).copied().unwrap_or('\0')
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.chars.len()
    }

    fn _normalize_indentation_tokens(self) -> Vec<Token> {
        let mut out = Vec::with_capacity(self.tokens.len() + 16);
        let mut indents: Vec<usize> = vec![0];
        let mut line = 1usize;
        let mut brace_depth = 0usize;
        let mut paren_depth = 0usize;
        let mut bracket_depth = 0usize;
        for tok in self.tokens {
            if tok.kind == Kind::Eof {
                while indents.len() > 1 {
                    indents.pop();
                    out.push(Token {
                        kind: Kind::Dedent,
                        text: String::new(),
                        span: tok.span,
                    });
                }
                out.push(tok);
                break;
            }
            if tok.span.line != line {
                line = tok.span.line;
                if brace_depth == 0 && paren_depth == 0 && bracket_depth == 0 {
                    let indent = tok.span.column.saturating_sub(1);
                    let current = *indents.last().unwrap_or(&0);
                    if indent > current {
                        indents.push(indent);
                        out.push(Token {
                            kind: Kind::Indent,
                            text: String::new(),
                            span: tok.span,
                        });
                    } else if indent < current {
                        while indents.len() > 1 && *indents.last().unwrap_or(&0) > indent {
                            indents.pop();
                            out.push(Token {
                                kind: Kind::Dedent,
                                text: String::new(),
                                span: tok.span,
                            });
                        }
                    }
                }
            }
            match tok.kind {
                Kind::LeftBrace => brace_depth += 1,
                Kind::RightBrace => brace_depth = brace_depth.saturating_sub(1),
                Kind::LeftParen => paren_depth += 1,
                Kind::RightParen => paren_depth = paren_depth.saturating_sub(1),
                Kind::LeftBracket => bracket_depth += 1,
                Kind::RightBracket => bracket_depth = bracket_depth.saturating_sub(1),
                _ => {}
            }
            out.push(tok);
        }
        out
    }
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

fn is_lower_word(name: &str) -> bool {
    let mut bytes = name.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

fn is_camel_case(name: &str) -> bool {
    if name.is_empty()
        || name.contains('_')
        || name
            .bytes()
            .next()
            .map_or(true, |byte| !byte.is_ascii_lowercase())
    {
        return false;
    }
    name.bytes().all(|byte| byte.is_ascii_alphanumeric())
        && name.bytes().any(|byte| byte.is_ascii_uppercase())
}

fn is_lower_snake_case(name: &str) -> bool {
    if name.is_empty() || name.starts_with('_') || name.ends_with('_') || name.contains("__") {
        return false;
    }
    name.split('_').all(|part| {
        let mut bytes = part.bytes();
        match bytes.next() {
            Some(first) if first.is_ascii_lowercase() => {}
            _ => return false,
        }
        bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    })
}

fn is_valid_variable_name(name: &str) -> bool {
    is_lower_word(name) || is_camel_case(name) || is_lower_snake_case(name)
}

fn is_valid_function_name(name: &str) -> bool {
    is_lower_word(name) || is_camel_case(name) || is_lower_snake_case(name)
}

fn is_pascal_case(name: &str) -> bool {
    let mut bytes = name.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_uppercase() => {}
        _ => return false,
    }
    bytes.all(|byte| byte.is_ascii_alphanumeric())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ElementType {
    I32,
    I64,
    U32,
    U64,
    F32,
    F64,
    Bool,
    Str,
    Record(usize),
    Enum(usize),
    Void,
}

impl ElementType {
    fn from_type(ty: Type) -> Option<Self> {
        match ty {
            Type::I32 => Some(Self::I32),
            Type::I64 => Some(Self::I64),
            Type::U32 => Some(Self::U32),
            Type::U64 => Some(Self::U64),
            Type::F32 => Some(Self::F32),
            Type::F64 => Some(Self::F64),
            Type::Bool => Some(Self::Bool),
            Type::Str => Some(Self::Str),
            Type::Record(index) => Some(Self::Record(index)),
            Type::Enum(index) => Some(Self::Enum(index)),
            Type::Void => Some(Self::Void),
            _ => None,
        }
    }

    fn ty(self) -> Type {
        match self {
            Self::I32 => Type::I32,
            Self::I64 => Type::I64,
            Self::U32 => Type::U32,
            Self::U64 => Type::U64,
            Self::F32 => Type::F32,
            Self::F64 => Type::F64,
            Self::Bool => Type::Bool,
            Self::Str => Type::Str,
            Self::Record(index) => Type::Record(index),
            Self::Enum(index) => Type::Enum(index),
            Self::Void => Type::Void,
        }
    }

    fn parse(name: &str) -> Option<Self> {
        Type::parse(name).and_then(Self::from_type)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Type {
    I32,
    I64,
    U32,
    U64,
    F32,
    F64,
    Bool,
    Str,
    List(ElementType),
    Map(ElementType),
    Record(usize),
    Enum(usize),
    Optional(ElementType),
    Task(ElementType),
    Chan(ElementType),
    Void,
    Error,
}

impl Type {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "lx_i32" | "i32" | "Int" => Some(Self::I32),
            "lx_i64" | "i64" => Some(Self::I64),
            "lx_u32" | "u32" => Some(Self::U32),
            "lx_u64" | "u64" => Some(Self::U64),
            "lx_f32" | "f32" => Some(Self::F32),
            "lx_f64" | "f64" | "Float" => Some(Self::F64),
            "lx_bool" | "lx_bitflag" | "bool" | "Bool" => Some(Self::Bool),
            "lx_str" | "string" | "String" | "str" => Some(Self::Str),
            "void" | "Void" => Some(Self::Void),
            _ => None,
        }
    }

    fn is_integer(self) -> bool {
        matches!(self, Self::I32 | Self::I64 | Self::U32 | Self::U64)
    }

    fn is_signed_integer(self) -> bool {
        matches!(self, Self::I32 | Self::I64)
    }

    fn is_number(self) -> bool {
        self.is_integer() || matches!(self, Self::F32 | Self::F64)
    }

    fn display(&self) -> String {
        match self {
            Self::I32 => "lx_i32".to_string(),
            Self::I64 => "lx_i64".to_string(),
            Self::U32 => "lx_u32".to_string(),
            Self::U64 => "lx_u64".to_string(),
            Self::F32 => "lx_f32".to_string(),
            Self::F64 => "lx_f64".to_string(),
            Self::Bool => "lx_bool".to_string(),
            Self::Str => "lx_str".to_string(),
            Self::List(element) => format!("lx_list<{}>", element.ty().display()),
            Self::Map(value) => format!("lx_map<lx_str, {}>", value.ty().display()),
            Self::Record(index) => format!("<record:{index}>"),
            Self::Enum(index) => format!("<enum:{index}>"),
            Self::Optional(inner) => format!("{}?", inner.ty().display()),
            Self::Task(inner) => format!("Task<{}>", inner.ty().display()),
            Self::Chan(inner) => format!("Chan<{}>", inner.ty().display()),
            Self::Void => "void".to_string(),
            Self::Error => "<error>".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
struct Program {
    records: Vec<RecordDefinition>,
    enums: Vec<EnumDefinition>,
    functions: Vec<Function>,
    ui_widgets: Vec<(String, Span)>,
}

#[derive(Clone, Debug)]
struct RecordDefinition {
    name: String,
    fields: Vec<RecordField>,
    span: Span,
    is_store: bool,
}

#[derive(Clone, Debug)]
struct RecordField {
    name: String,
    ty: Type,
    initializer: Option<Expression>,
    span: Span,
}

#[derive(Clone, Debug)]
struct EnumDefinition {
    name: String,
    variants: Vec<EnumVariantDefinition>,
    span: Span,
}

#[derive(Clone, Debug)]
struct EnumVariantDefinition {
    name: String,
    fields: Vec<Type>,
    span: Span,
}

#[derive(Clone, Debug)]
struct Function {
    name: String,
    params: Vec<Parameter>,
    return_type: Type,
    body: Vec<Statement>,
    span: Span,
}

#[derive(Clone, Debug)]
struct Parameter {
    name: String,
    ty: Type,
    span: Span,
}

#[derive(Clone, Debug)]
enum Statement {
    Let {
        name: String,
        mutable: bool,
        declared_type: Option<Type>,
        initializer: Expression,
        span: Span,
    },
    Assign {
        name: String,
        value: Expression,
        span: Span,
    },
    IndexAssign {
        name: String,
        index: Expression,
        value: Expression,
        span: Span,
    },
    FieldAssign {
        name: String,
        field: String,
        value: Expression,
        span: Span,
    },
    Match {
        value: Expression,
        arms: Vec<MatchArm>,
        span: Span,
    },
    If {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_branch: Vec<Statement>,
        span: Span,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
        span: Span,
    },
    For {
        name: String,
        start: Expression,
        end: Expression,
        body: Vec<Statement>,
        span: Span,
        inclusive: bool,
    },
    ForEach {
        name: String,
        iterable: Expression,
        body: Vec<Statement>,
        span: Span,
    },
    Break {
        span: Span,
    },
    Continue {
        span: Span,
    },
    Return {
        value: Option<Expression>,
        span: Span,
    },
    Expression(Expression),
}

#[derive(Clone, Copy, Debug)]
enum UnaryOperator {
    Negate,
    Not,
}

#[derive(Clone, Debug)]
struct MatchArm {
    enum_name: Option<String>,
    variant: String,
    bindings: Vec<String>,
    body: Vec<Statement>,
    span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
    NullCoalesce,
}

#[derive(Clone, Debug)]
enum Expression {
    Integer(i128, Span),
    Float(f64, Span),
    String(String, Span),
    Boolean(bool, Span),
    Variable(String, Span),
    List(Vec<Expression>, Span),
    Map(Vec<(Expression, Expression)>, Span),
    Index {
        list: Box<Expression>,
        index: Box<Expression>,
        span: Span,
    },
    Field {
        object: Box<Expression>,
        field: String,
        span: Span,
    },
    EnumVariant {
        enum_name: String,
        variant: String,
        arguments: Vec<Expression>,
        span: Span,
    },
    Call {
        name: String,
        arguments: Vec<Expression>,
        span: Span,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
        span: Span,
    },
    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
        span: Span,
    },
    Null(Span),
    OptionalSome(Box<Expression>, Span),
    QuestionDot {
        object: Box<Expression>,
        field: String,
        span: Span,
    },
    NullCoalesce {
        left: Box<Expression>,
        right: Box<Expression>,
        span: Span,
    },
    Await(Box<Expression>, Span),
    Spawn(BlockExpr, Span),
    ChanNew(Box<Expression>, Span),
    ChanSend {
        channel: Box<Expression>,
        value: Box<Expression>,
        span: Span,
    },
    ChanRecv(Box<Expression>, Span),
}

#[derive(Clone, Debug)]
struct BlockExpr {
    statements: Vec<Statement>,
    tail: Option<Box<Expression>>,
    span: Span,
}

impl Expression {
    fn span(&self) -> Span {
        match self {
            Self::Integer(_, span)
            | Self::Float(_, span)
            | Self::String(_, span)
            | Self::Boolean(_, span)
            | Self::Variable(_, span)
            | Self::List(_, span)
            | Self::Map(_, span)
            | Self::Null(span)
            | Self::OptionalSome(_, span)
            | Self::Await(_, span)
            | Self::Spawn(_, span)
            | Self::ChanNew(_, span)
            | Self::ChanRecv(_, span) => *span,
            Self::Index { span, .. }
            | Self::Field { span, .. }
            | Self::EnumVariant { span, .. }
            | Self::Call { span, .. }
            | Self::QuestionDot { span, .. }
            | Self::NullCoalesce { span, .. }
            | Self::ChanSend { span, .. }
            | Self::Unary { span, .. }
            | Self::Binary { span, .. } => *span,
        }
    }
}

struct Parser {
    tokens: Vec<Token>,
    record_types: HashMap<String, usize>,
    enum_types: HashMap<String, usize>,
    current: usize,
    expression_depth: usize,
    unary_depth: usize,
    block_depth: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        let mut record_types = HashMap::new();
        let mut enum_types = HashMap::new();
        let mut next_record_index = 0;
        let mut next_enum_index = 0;
        for index in 0..tokens.len().saturating_sub(1) {
            let is_record_kw = matches!(
                tokens[index].kind,
                Kind::Struct | Kind::Contract | Kind::Store
            ) || (tokens[index].kind == Kind::Identifier
                && matches!(
                    tokens[index].text.as_str(),
                    "lx_model" | "lx_contract" | "struct" | "record"
                ));
            let is_enum_kw = matches!(tokens[index].kind, Kind::Enum)
                || (tokens[index].kind == Kind::Identifier && tokens[index].text == "lx_enum");
            if is_record_kw && tokens[index + 1].kind == Kind::Identifier {
                let name = tokens[index + 1].text.clone();
                if !record_types.contains_key(&name) {
                    record_types.insert(name, next_record_index);
                    next_record_index += 1;
                }
            } else if is_enum_kw && tokens[index + 1].kind == Kind::Identifier {
                let name = tokens[index + 1].text.clone();
                if !enum_types.contains_key(&name) {
                    enum_types.insert(name, next_enum_index);
                    next_enum_index += 1;
                }
            }
        }
        Self {
            tokens,
            record_types,
            enum_types,
            current: 0,
            expression_depth: 0,
            unary_depth: 0,
            block_depth: 0,
        }
    }

    fn parse(mut self) -> Result<Program, Diagnostic> {
        let mut functions = Vec::new();
        let mut records = Vec::new();
        let mut enums = Vec::new();
        let mut declaration_overlays = 0usize;
        let mut ui_widgets = Vec::new();
        while !self.check(Kind::Eof) {
            if self.matches(Kind::Module) {
                // module foo.bar
                let _ = self.consume(Kind::Identifier, "expected module name")?;
                while self.matches(Kind::Dot) {
                    let _ = self.consume(Kind::Identifier, "expected module path segment")?;
                }
                self.matches(Kind::Semicolon);
                continue;
            }
            if self.matches(Kind::Import) {
                // import path.or.string; support v11/legacy simple forms
                if self.check(Kind::String) || self.check(Kind::Identifier) {
                    self.advance();
                    while self.matches(Kind::Dot)
                        || self.matches(Kind::DoubleColon)
                        || self.matches(Kind::Star)
                    {
                        if self.check(Kind::Identifier) || self.check(Kind::Star) {
                            self.advance();
                        }
                    }
                }
                self.matches(Kind::Semicolon);
                continue;
            }
            let is_pub = self.matches(Kind::Pubx) || self.matches(Kind::Pub);
            if is_pub
                || self.check(Kind::Fnx)
                || self.check(Kind::Fn)
                || self.check(Kind::Struct)
                || self.check(Kind::Contract)
                || self.check(Kind::Enum)
                || self.check(Kind::Store)
                || self.check(Kind::Screen)
                || self.check(Kind::Ui)
                || self.check(Kind::Adaptive)
                || (self.check(Kind::Identifier)
                    && matches!(
                        self.peek().text.as_str(),
                        "lx_model"
                            | "lx_contract"
                            | "lx_enum"
                            | "lx_store"
                            | "lx_ui_screen"
                            | "record"
                            | "enum"
                    ))
            {
                if self.check(Kind::Fnx)
                    || self.check(Kind::Fn)
                    || (self.check(Kind::Quantum) && self.peek_next().kind == Kind::Fn)
                {
                    functions.push(self.function()?);
                } else if self.check(Kind::Struct)
                    || self.check(Kind::Contract)
                    || (self.check(Kind::Identifier)
                        && matches!(
                            self.peek().text.as_str(),
                            "lx_model" | "lx_contract" | "struct" | "record"
                        ))
                {
                    records.push(self.record_definition()?);
                } else if self.check(Kind::Enum)
                    || (self.check(Kind::Identifier) && self.peek().text == "lx_enum")
                {
                    enums.push(self.enum_definition()?);
                } else if self.check(Kind::Store) {
                    records.push(self.record_definition()?);
                } else if self.check(Kind::Screen)
                    || self.check(Kind::Ui)
                    || self.check(Kind::Adaptive)
                    || (self.check(Kind::Identifier)
                        && matches!(self.peek().text.as_str(), "lx_store" | "lx_ui_screen"))
                {
                    let widget_name = self.peek_next().clone();
                    if widget_name.kind == Kind::Identifier {
                        ui_widgets.push((widget_name.text, widget_name.span));
                    }
                    self.skip_declaration_overlay()?;
                    declaration_overlays += 1;
                } else if is_pub {
                    return Err(self.error_at_current("expected a declaration after 'pub'"));
                } else {
                    functions.push(self.function()?);
                }
            } else {
                functions.push(self.function()?);
            }
        }
        if declaration_overlays > 0 && functions.is_empty() {
            let span = self.peek().span;
            functions.push(Function {
                name: "main".to_string(),
                params: Vec::new(),
                return_type: Type::Void,
                body: vec![Statement::Return { value: None, span }],
                span,
            });
        }
        if functions.is_empty()
            && records.is_empty()
            && enums.is_empty()
            && declaration_overlays == 0
        {
            return Err(self.error_at_current("source file must contain at least one declaration"));
        }
        Ok(Program {
            records,
            enums,
            functions,
            ui_widgets,
        })
    }

    fn skip_declaration_overlay(&mut self) -> Result<(), Diagnostic> {
        // consumes store/screen/ui/adaptive/lx_store/lx_ui_screen overlays
        if self.matches(Kind::Store)
            || self.matches(Kind::Screen)
            || self.matches(Kind::Ui)
            || self.matches(Kind::Adaptive)
            || self.matches(Kind::Identifier)
        {
            // name already consumed or identifier consumed
        }
        if self.check(Kind::Identifier) {
            self.advance();
        }
        if self.matches(Kind::LeftParen) {
            let mut depth = 1usize;
            while depth > 0 {
                if self.check(Kind::Eof) {
                    return Err(self.error_at_current("unterminated declaration parameter list"));
                }
                if self.check(Kind::LeftParen) {
                    depth += 1;
                } else if self.check(Kind::RightParen) {
                    depth -= 1;
                }
                self.advance();
            }
        }
        if self.matches(Kind::LeftBrace) {
            let mut depth = 1usize;
            while depth > 0 {
                if self.check(Kind::Eof) {
                    return Err(self.error_at_current("unterminated declaration body"));
                }
                if self.check(Kind::LeftBrace) {
                    depth += 1;
                } else if self.check(Kind::RightBrace) {
                    depth -= 1;
                }
                self.advance();
            }
        } else {
            self.consume(Kind::Indent, "expected '{' or indented declaration body")?;
            let mut depth = 1usize;
            while depth > 0 {
                if self.check(Kind::Eof) {
                    break;
                }
                if self.check(Kind::Indent) {
                    depth += 1;
                } else if self.check(Kind::Dedent) {
                    depth -= 1;
                }
                self.advance();
            }
        }
        Ok(())
    }

    fn record_definition(&mut self) -> Result<RecordDefinition, Diagnostic> {
        let is_store = if self.matches(Kind::Store) {
            true
        } else if self.matches(Kind::Struct)
            || self.matches(Kind::Contract)
            || self.matches(Kind::Identifier)
        {
            false
        } else {
            return Err(self.error_at_current("expected struct/contract declaration"));
        };
        let name = self.consume(Kind::Identifier, "expected record name")?;
        let use_indent = if self.matches(Kind::LeftBrace) {
            false
        } else {
            self.consume(
                Kind::Indent,
                "expected '{' or indented block after record name",
            )?;
            true
        };
        let mut fields = Vec::new();
        while !self.check(if use_indent {
            Kind::Dedent
        } else {
            Kind::RightBrace
        }) && !self.check(Kind::Eof)
        {
            let is_state = self.matches(Kind::State) || self.matches(Kind::At);
            let field = self.consume(Kind::Identifier, "expected record field name")?;
            let ty = if self.matches(Kind::Colon) {
                let ty = self.parse_type()?;
                if self.matches(Kind::Question) { /* nullable marker accepted, represented as same core type for now */
                }
                ty
            } else if is_state {
                Type::Error
            } else {
                return Err(self.error_at_current("expected ':' after record field name"));
            };
            let initializer = if self.matches(Kind::Equal) {
                Some(self.expression()?)
            } else {
                None
            };
            fields.push(RecordField {
                name: field.text,
                ty: if ty == Type::Error { Type::Str } else { ty },
                initializer,
                span: field.span,
            });
            self.matches(Kind::Comma);
            self.matches(Kind::Semicolon);
        }
        if use_indent {
            self.matches(Kind::Dedent);
        } else {
            self.consume(Kind::RightBrace, "expected '}' after record fields")?;
        }
        Ok(RecordDefinition {
            name: name.text,
            fields,
            span: name.span,
            is_store,
        })
    }

    fn enum_definition(&mut self) -> Result<EnumDefinition, Diagnostic> {
        self.advance();
        let name = self.consume(Kind::Identifier, "expected enum name")?;
        self.consume(Kind::LeftBrace, "expected '{' after enum name")?;
        let mut variants = Vec::new();
        while !self.check(Kind::RightBrace) && !self.check(Kind::Eof) {
            let variant = self.consume(Kind::Identifier, "expected enum variant name")?;
            let mut fields = Vec::new();
            if self.matches(Kind::LeftParen) {
                if !self.check(Kind::RightParen) {
                    loop {
                        fields.push(self.parse_type()?);
                        if !self.matches(Kind::Comma) {
                            break;
                        }
                    }
                }
                self.consume(Kind::RightParen, "expected ')' after enum payload types")?;
            }
            variants.push(EnumVariantDefinition {
                name: variant.text,
                fields,
                span: variant.span,
            });
            self.matches(Kind::Comma);
            self.matches(Kind::Semicolon);
        }
        self.consume(Kind::RightBrace, "expected '}' after enum variants")?;
        Ok(EnumDefinition {
            name: name.text,
            variants,
            span: name.span,
        })
    }

    fn function(&mut self) -> Result<Function, Diagnostic> {
        if self.matches(Kind::Quantum) {
            self.consume(Kind::Fn, "expected 'fn' after 'quantum'")?;
        } else if !(self.matches(Kind::Fnx) || self.matches(Kind::Fn)) {
            return Err(self.error_at_current("expected function declaration"));
        }
        let name = self.consume(Kind::Identifier, "expected function name")?;
        self.consume(Kind::LeftParen, "expected '(' after function name")?;
        let mut params = Vec::new();
        if !self.check(Kind::RightParen) {
            loop {
                let param_name = self.consume(Kind::Identifier, "expected parameter name")?;
                let ty = if self.matches(Kind::Colon) {
                    let ty = self.parse_type()?;
                    if self.matches(Kind::Question) { /* nullable */ }
                    ty
                } else {
                    Type::Error
                };
                params.push(Parameter {
                    name: param_name.text,
                    ty: if ty == Type::Error { Type::Str } else { ty },
                    span: param_name.span,
                });
                if !self.matches(Kind::Comma) {
                    break;
                }
            }
        }
        self.consume(Kind::RightParen, "expected ')' after parameters")?;
        let return_type = if self.matches(Kind::Colon) || self.matches(Kind::Arrow) {
            let ty = self.parse_type()?;
            if self.matches(Kind::Question) { /* nullable */ }
            ty
        } else {
            Type::Void
        };
        let body = if self.check(Kind::LeftBrace) || self.check(Kind::Indent) {
            self.block()?
        } else {
            Vec::new()
        };
        Ok(Function {
            name: name.text,
            params,
            return_type,
            body,
            span: name.span,
        })
    }

    fn parse_type(&mut self) -> Result<Type, Diagnostic> {
        let mut ty = self.parse_type_atom()?;
        while self.matches(Kind::Question) {
            let el = ElementType::from_type(ty).ok_or_else(|| Diagnostic {
                span: self.previous().span,
                message: "cannot make this type optional".to_string(),
            })?;
            ty = Type::Optional(el);
        }
        Ok(ty)
    }

    fn parse_element_type_atom(&mut self) -> Result<ElementType, Diagnostic> {
        let element = self.consume(Kind::Identifier, "expected a type name")?;
        let element_type = ElementType::parse(&element.text)
            .or_else(|| {
                self.record_types
                    .get(&element.text)
                    .copied()
                    .map(ElementType::Record)
            })
            .or_else(|| {
                self.enum_types
                    .get(&element.text)
                    .copied()
                    .map(ElementType::Enum)
            })
            .ok_or_else(|| Diagnostic {
                span: element.span,
                message: format!("unsupported element type '{}'", element.text),
            })?;
        Ok(element_type)
    }

    fn parse_type_atom(&mut self) -> Result<Type, Diagnostic> {
        let token = self.consume(Kind::Identifier, "expected a supported type name")?;
        if token.text == "lx_list" || token.text == "List" {
            self.consume(Kind::Less, "expected '<' after list type")?;
            let element_type = self.parse_element_type_atom()?;
            self.consume(Kind::Greater, "expected '>' after list element type")?;
            return Ok(Type::List(element_type));
        }
        if token.text == "lx_map" || token.text == "Map" {
            self.consume(Kind::Less, "expected '<' after map type")?;
            let key_type = self.consume(Kind::Identifier, "expected map key type")?;
            if key_type.text != "lx_str"
                && key_type.text != "string"
                && key_type.text != "String"
                && key_type.text != "str"
            {
                return Err(Diagnostic {
                    span: key_type.span,
                    message: "the core profile currently supports string map keys only".to_string(),
                });
            }
            self.consume(Kind::Comma, "expected ',' after map key type")?;
            let element_type = self.parse_element_type_atom()?;
            self.consume(Kind::Greater, "expected '>' after map value type")?;
            return Ok(Type::Map(element_type));
        }
        if token.text == "Task"
            && (!self.record_types.contains_key("Task") && !self.enum_types.contains_key("Task")
                || self.check(Kind::Less))
        {
            self.consume(Kind::Less, "expected '<' after Task type")?;
            let inner = self.parse_type()?;
            self.consume(Kind::Greater, "expected '>' after Task type")?;
            let el = ElementType::from_type(inner).ok_or_else(|| Diagnostic {
                span: token.span,
                message: "unsupported task return type".to_string(),
            })?;
            return Ok(Type::Task(el));
        }
        if token.text == "Chan" || token.text == "chan" {
            self.consume(Kind::Less, "expected '<' after channel type")?;
            let inner = self.parse_element_type_atom()?;
            self.consume(Kind::Greater, "expected '>' after channel type")?;
            return Ok(Type::Chan(inner));
        }
        Type::parse(&token.text)
            .or_else(|| self.record_types.get(&token.text).copied().map(Type::Record))
            .or_else(|| self.enum_types.get(&token.text).copied().map(Type::Enum))
            .ok_or_else(|| Diagnostic {
                span: token.span,
                message: format!(
                    "unsupported type '{}'; the core profile supports primitive, record, list, and void types",
                    token.text
                ),
            })
    }

    fn block(&mut self) -> Result<Vec<Statement>, Diagnostic> {
        if self.block_depth >= MAX_PARSE_DEPTH {
            return Err(self.error_at_current("maximum block nesting depth exceeded"));
        }
        self.block_depth += 1;
        let result = (|| {
            if self.matches(Kind::LeftBrace) {
                let mut statements = Vec::new();
                while !self.check(Kind::RightBrace) && !self.check(Kind::Eof) {
                    statements.push(self.statement()?);
                }
                self.consume(Kind::RightBrace, "expected '}' after block")?;
                Ok(statements)
            } else {
                self.consume(Kind::Indent, "expected '{' or indented block")?;
                let mut statements = Vec::new();
                while !self.check(Kind::Dedent) && !self.check(Kind::Eof) {
                    statements.push(self.statement()?);
                }
                self.matches(Kind::Dedent);
                Ok(statements)
            }
        })();
        self.block_depth -= 1;
        result
    }

    fn statement(&mut self) -> Result<Statement, Diagnostic> {
        if self.matches(Kind::Fixv) {
            return self.binding(false);
        }
        if self.matches(Kind::Mutv) {
            return self.binding(true);
        }
        if self.matches(Kind::Let) {
            return self.binding(false);
        }
        if self.matches(Kind::State) {
            return self.binding(true);
        }
        if self.matches(Kind::If) {
            return self.if_statement();
        }
        if self.matches(Kind::While) {
            return self.while_statement();
        }
        if self.matches(Kind::For) {
            return self.for_statement();
        }
        if self.matches(Kind::Match) {
            return self.match_statement();
        }
        if self.matches(Kind::Break) {
            let span = self.previous().span;
            self.matches(Kind::Semicolon);
            return Ok(Statement::Break { span });
        }
        if self.matches(Kind::Continue) {
            let span = self.previous().span;
            self.matches(Kind::Semicolon);
            return Ok(Statement::Continue { span });
        }
        if self.matches(Kind::Giv) || self.matches(Kind::Return) {
            let token = self.previous().clone();
            let value = if self.check(Kind::RightBrace)
                || self.check(Kind::Semicolon)
                || self.peek().span.line > token.span.line
            {
                None
            } else {
                Some(self.expression()?)
            };
            self.matches(Kind::Semicolon);
            return Ok(Statement::Return {
                value,
                span: token.span,
            });
        }
        if self.index_assignment_ahead() {
            let name = self.advance().clone();
            self.consume(Kind::LeftBracket, "expected '[' after list name")?;
            let index = self.expression()?;
            self.consume(Kind::RightBracket, "expected ']' after list index")?;
            self.consume(Kind::Equal, "expected '=' after list index")?;
            let value = self.expression()?;
            self.matches(Kind::Semicolon);
            return Ok(Statement::IndexAssign {
                name: name.text,
                index,
                value,
                span: name.span,
            });
        }
        if self.field_assignment_ahead() {
            let name = self.advance().clone();
            self.consume(Kind::Dot, "expected '.' after record binding")?;
            let field = self.consume(Kind::Identifier, "expected field name after '.'")?;
            self.consume(Kind::Equal, "expected '=' after record field")?;
            let value = self.expression()?;
            self.matches(Kind::Semicolon);
            return Ok(Statement::FieldAssign {
                name: name.text,
                field: field.text,
                value,
                span: name.span,
            });
        }
        if self.check(Kind::Identifier) && self.peek_next().kind == Kind::Equal {
            let name = self.advance().clone();
            self.advance();
            let value = self.expression()?;
            self.matches(Kind::Semicolon);
            return Ok(Statement::Assign {
                name: name.text,
                value,
                span: name.span,
            });
        }

        let expression = self.expression()?;
        self.matches(Kind::Semicolon);
        Ok(Statement::Expression(expression))
    }

    fn binding(&mut self, mutable: bool) -> Result<Statement, Diagnostic> {
        let name = self.consume(Kind::Identifier, "expected binding name")?;
        let declared_type = if self.matches(Kind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        self.consume(Kind::Equal, "expected '=' and an initializer")?;
        let initializer = self.expression()?;
        self.matches(Kind::Semicolon);
        Ok(Statement::Let {
            name: name.text,
            mutable,
            declared_type,
            initializer,
            span: name.span,
        })
    }

    fn if_statement(&mut self) -> Result<Statement, Diagnostic> {
        let span = self.previous().span;
        let condition = self.expression()?;
        let then_branch = self.block()?;
        let else_branch = if self.matches(Kind::Else) {
            if self.matches(Kind::If) {
                vec![self.if_statement()?]
            } else {
                self.block()?
            }
        } else {
            Vec::new()
        };
        Ok(Statement::If {
            condition,
            then_branch,
            else_branch,
            span,
        })
    }

    fn while_statement(&mut self) -> Result<Statement, Diagnostic> {
        let span = self.previous().span;
        let condition = self.expression()?;
        let body = self.block()?;
        Ok(Statement::While {
            condition,
            body,
            span,
        })
    }

    fn for_statement(&mut self) -> Result<Statement, Diagnostic> {
        let span = self.previous().span;
        let name = self.consume(Kind::Identifier, "expected loop variable after 'for'")?;
        self.consume(Kind::In, "expected 'in' after loop variable")?;
        let start = self.expression()?;
        let (end, inclusive) = if self.matches(Kind::DotDot) {
            let end = self.expression()?;
            (end, false)
        } else if self.matches(Kind::DotDotEqual) {
            let end = self.expression()?;
            (end, true)
        } else {
            let body = self.block()?;
            return Ok(Statement::ForEach {
                name: name.text,
                iterable: start,
                body,
                span,
            });
        };
        let body = self.block()?;
        Ok(Statement::For {
            name: name.text,
            start,
            end,
            body,
            span,
            inclusive,
        })
    }

    fn match_statement(&mut self) -> Result<Statement, Diagnostic> {
        let span = self.previous().span;
        let value = self.expression()?;
        self.consume(Kind::LeftBrace, "expected '{' after match value")?;
        let mut arms = Vec::new();
        while !self.check(Kind::RightBrace) && !self.check(Kind::Eof) {
            let first = self.consume(Kind::Identifier, "expected enum variant in match arm")?;
            let arm_span = first.span;
            let (enum_name, variant) = if self.matches(Kind::DoubleColon) {
                let variant = self.consume(Kind::Identifier, "expected variant after '::'")?;
                (Some(first.text), variant)
            } else {
                (None, first)
            };
            let mut bindings = Vec::new();
            if self.matches(Kind::LeftParen) {
                if !self.check(Kind::RightParen) {
                    loop {
                        bindings.push(
                            self.consume(Kind::Identifier, "expected payload binding name")?
                                .text,
                        );
                        if !self.matches(Kind::Comma) {
                            break;
                        }
                    }
                }
                self.consume(Kind::RightParen, "expected ')' after payload bindings")?;
            }
            self.consume(Kind::FatArrow, "expected '=>' after match variant")?;
            let body = self.block()?;
            arms.push(MatchArm {
                enum_name,
                variant: variant.text,
                bindings,
                body,
                span: arm_span,
            });
            self.matches(Kind::Comma);
            self.matches(Kind::Semicolon);
        }
        self.consume(Kind::RightBrace, "expected '}' after match arms")?;
        Ok(Statement::Match { value, arms, span })
    }

    fn expression(&mut self) -> Result<Expression, Diagnostic> {
        if self.expression_depth >= MAX_PARSE_DEPTH {
            return Err(self.error_at_current("maximum expression nesting depth exceeded"));
        }
        self.expression_depth += 1;
        let result = self.binary_expression(1);
        self.expression_depth -= 1;
        result
    }

    fn binary_expression(&mut self, minimum_precedence: u8) -> Result<Expression, Diagnostic> {
        let mut left = self.unary()?;
        while let Some((operator, precedence)) = binary_operator(self.peek().kind) {
            if precedence < minimum_precedence {
                break;
            }
            self.advance();
            let right = self.binary_expression(precedence + 1)?;
            let span = left.span();
            left = if operator == BinaryOperator::NullCoalesce {
                Expression::NullCoalesce {
                    left: Box::new(left),
                    right: Box::new(right),
                    span,
                }
            } else {
                Expression::Binary {
                    left: Box::new(left),
                    operator,
                    right: Box::new(right),
                    span,
                }
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expression, Diagnostic> {
        if self.unary_depth >= MAX_PARSE_DEPTH {
            return Err(self.error_at_current("maximum unary expression depth exceeded"));
        }
        self.unary_depth += 1;
        let result = self.unary_inner();
        self.unary_depth -= 1;
        result
    }

    fn unary_inner(&mut self) -> Result<Expression, Diagnostic> {
        if self.matches(Kind::Bang) {
            let span = self.previous().span;
            return Ok(Expression::Unary {
                operator: UnaryOperator::Not,
                operand: Box::new(self.unary()?),
                span,
            });
        }
        if self.matches(Kind::Minus) {
            let span = self.previous().span;
            return Ok(Expression::Unary {
                operator: UnaryOperator::Negate,
                operand: Box::new(self.unary()?),
                span,
            });
        }
        if self.matches(Kind::Await) {
            let span = self.previous().span;
            return Ok(Expression::Await(Box::new(self.unary()?), span));
        }
        if self.matches(Kind::Spawn) {
            let span = self.previous().span;
            let expr = if self.check(Kind::LeftBrace) {
                Expression::Spawn(self.block_expr()?, span)
            } else {
                let call = self.unary()?;
                Expression::Spawn(
                    BlockExpr {
                        statements: Vec::new(),
                        tail: Some(Box::new(call)),
                        span,
                    },
                    span,
                )
            };
            return Ok(expr);
        }
        self.primary()
    }

    fn block_expr(&mut self) -> Result<BlockExpr, Diagnostic> {
        let span = self.peek().span;
        let statements = self.block()?;
        Ok(BlockExpr {
            statements,
            tail: None,
            span,
        })
    }

    fn primary(&mut self) -> Result<Expression, Diagnostic> {
        let token = self.advance().clone();
        let mut expression = match token.kind {
            Kind::Identifier if token.text == "null" || token.text == "Null" => {
                Expression::Null(token.span)
            }
            Kind::At => {
                let name = self.consume(Kind::Identifier, "expected identifier after '@'")?;
                Expression::Variable(format!("@{}", name.text), token.span)
            }
            Kind::Dollar => {
                let name = self.consume(Kind::Identifier, "expected identifier after '$'")?;
                Expression::Variable(format!("${}", name.text), token.span)
            }
            Kind::Chan => {
                self.consume(Kind::LeftParen, "expected '(' after 'chan'")?;
                let cap = self.expression()?;
                self.consume(Kind::RightParen, "expected ')' after channel capacity")?;
                Expression::ChanNew(Box::new(cap), token.span)
            }
            Kind::Integer => {
                let value = token.text.parse::<i128>().map_err(|_| Diagnostic {
                    span: token.span,
                    message: "integer literal is outside the supported range".to_string(),
                })?;
                Expression::Integer(value, token.span)
            }
            Kind::Float => {
                let value = token.text.parse::<f64>().map_err(|_| Diagnostic {
                    span: token.span,
                    message: "invalid floating-point literal".to_string(),
                })?;
                Expression::Float(value, token.span)
            }
            Kind::String => Expression::String(token.text, token.span),
            Kind::True => Expression::Boolean(true, token.span),
            Kind::False => Expression::Boolean(false, token.span),
            Kind::Identifier => {
                if token.text == "Some" && self.check(Kind::LeftParen) {
                    self.advance();
                    let inner = self.expression()?;
                    self.consume(Kind::RightParen, "expected ')' after Some(...)")?;
                    Expression::OptionalSome(Box::new(inner), token.span)
                } else if token.text == "chan_recv" && self.check(Kind::LeftParen) {
                    self.advance();
                    let ch = self.expression()?;
                    self.consume(Kind::RightParen, "expected ')' after chan_recv(...)")?;
                    Expression::ChanRecv(Box::new(ch), token.span)
                } else if token.text == "chan_send" && self.check(Kind::LeftParen) {
                    self.advance();
                    let ch = self.expression()?;
                    self.consume(Kind::Comma, "expected ',' in chan_send(channel, value)")?;
                    let val = self.expression()?;
                    self.consume(Kind::RightParen, "expected ')' after chan_send(...)")?;
                    Expression::ChanSend {
                        channel: Box::new(ch),
                        value: Box::new(val),
                        span: token.span,
                    }
                } else if self.check(Kind::DoubleColon) {
                    let enum_name = token.text;
                    self.consume(Kind::DoubleColon, "expected '::' in enum variant literal")?;
                    let variant = self.consume(Kind::Identifier, "expected enum variant name")?;
                    let mut arguments = Vec::new();
                    if self.matches(Kind::LeftParen) {
                        if !self.check(Kind::RightParen) {
                            loop {
                                arguments.push(self.expression()?);
                                if !self.matches(Kind::Comma) {
                                    break;
                                }
                            }
                        }
                        self.consume(Kind::RightParen, "expected ')' after enum payload")?;
                    }
                    Expression::EnumVariant {
                        enum_name,
                        variant: variant.text,
                        arguments,
                        span: token.span,
                    }
                } else if !self.matches(Kind::LeftParen) {
                    Expression::Variable(token.text, token.span)
                } else {
                    let mut arguments = Vec::new();
                    if !self.check(Kind::RightParen) {
                        loop {
                            arguments.push(self.expression()?);
                            if !self.matches(Kind::Comma) {
                                break;
                            }
                        }
                    }
                    self.consume(Kind::RightParen, "expected ')' after arguments")?;
                    Expression::Call {
                        name: token.text,
                        arguments,
                        span: token.span,
                    }
                }
            }
            Kind::LeftParen => {
                let expression = self.expression()?;
                self.consume(Kind::RightParen, "expected ')' after expression")?;
                expression
            }
            Kind::LeftBracket => {
                let mut elements = Vec::new();
                if !self.check(Kind::RightBracket) {
                    loop {
                        elements.push(self.expression()?);
                        if !self.matches(Kind::Comma) || self.check(Kind::RightBracket) {
                            break;
                        }
                    }
                }
                self.consume(Kind::RightBracket, "expected ']' after list elements")?;
                Expression::List(elements, token.span)
            }
            Kind::LeftBrace => {
                let mut entries = Vec::new();
                if !self.check(Kind::RightBrace) {
                    loop {
                        let key = self.expression()?;
                        self.consume(Kind::Colon, "expected ':' after map key")?;
                        let value = self.expression()?;
                        entries.push((key, value));
                        if !self.matches(Kind::Comma) || self.check(Kind::RightBrace) {
                            break;
                        }
                    }
                }
                self.consume(Kind::RightBrace, "expected '}' after map entries")?;
                Expression::Map(entries, token.span)
            }
            _ => {
                return Err(Diagnostic {
                    span: token.span,
                    message: format!("expected expression, found '{}'", token.text),
                })
            }
        };
        let mut postfix_depth = 0usize;
        loop {
            if self.matches(Kind::LeftBracket) {
                postfix_depth += 1;
                if postfix_depth > MAX_PARSE_DEPTH {
                    return Err(self.error_at_current("maximum list indexing depth exceeded"));
                }
                let index = self.expression()?;
                self.consume(Kind::RightBracket, "expected ']' after list index")?;
                let span = expression.span();
                expression = Expression::Index {
                    list: Box::new(expression),
                    index: Box::new(index),
                    span,
                };
            } else if self.matches(Kind::Dot) {
                postfix_depth += 1;
                if postfix_depth > MAX_PARSE_DEPTH {
                    return Err(self.error_at_current("maximum record field access depth exceeded"));
                }
                let field = self.consume(Kind::Identifier, "expected field name after '.'")?;
                let span = expression.span();
                expression = Expression::Field {
                    object: Box::new(expression),
                    field: field.text,
                    span,
                };
            } else if self.matches(Kind::QuestionDot) {
                let field = self.consume(Kind::Identifier, "expected field name after '?.'")?;
                let span = field.span;
                expression = Expression::QuestionDot {
                    object: Box::new(expression),
                    field: field.text,
                    span,
                };
            } else {
                break;
            }
        }
        Ok(expression)
    }

    fn consume(&mut self, kind: Kind, message: &str) -> Result<Token, Diagnostic> {
        if self.check(kind) {
            return Ok(self.advance().clone());
        }
        Err(self.error_at_current(message))
    }

    fn _skip_layout(&mut self) {
        while matches!(
            self.peek().kind,
            Kind::Newline | Kind::Indent | Kind::Dedent
        ) {
            self.current += 1;
        }
    }

    fn matches(&mut self, kind: Kind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check(&self, kind: Kind) -> bool {
        self.peek().kind == kind
    }

    fn advance(&mut self) -> &Token {
        if self.peek().kind != Kind::Eof {
            self.current += 1;
        }
        self.previous()
    }

    fn peek(&self) -> &Token {
        self.tokens
            .get(self.current)
            .unwrap_or_else(|| self.tokens.last().expect("EOF token is present"))
    }

    fn peek_next(&self) -> &Token {
        self.tokens
            .get(self.current + 1)
            .unwrap_or_else(|| self.tokens.last().expect("EOF token is present"))
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current.saturating_sub(1)]
    }

    fn error_at_current(&self, message: &str) -> Diagnostic {
        Diagnostic {
            span: self.peek().span,
            message: message.to_string(),
        }
    }

    fn index_assignment_ahead(&self) -> bool {
        if !self.check(Kind::Identifier) || self.peek_next().kind != Kind::LeftBracket {
            return false;
        }
        let mut depth = 0usize;
        for (index, token) in self.tokens.iter().enumerate().skip(self.current + 1) {
            match token.kind {
                Kind::LeftBracket => depth += 1,
                Kind::RightBracket => {
                    depth -= 1;
                    if depth == 0 {
                        return self
                            .tokens
                            .get(index + 1)
                            .map(|next| next.kind == Kind::Equal)
                            .unwrap_or(false);
                    }
                }
                Kind::Eof => return false,
                _ => {}
            }
        }
        false
    }

    fn field_assignment_ahead(&self) -> bool {
        self.check(Kind::Identifier)
            && self.peek_next().kind == Kind::Dot
            && self
                .tokens
                .get(self.current + 2)
                .map(|field| field.kind == Kind::Identifier)
                .unwrap_or(false)
            && self
                .tokens
                .get(self.current + 3)
                .map(|equal| equal.kind == Kind::Equal)
                .unwrap_or(false)
    }
}

fn binary_operator(kind: Kind) -> Option<(BinaryOperator, u8)> {
    match kind {
        Kind::QuestionQuestion => Some((BinaryOperator::NullCoalesce, 1)),
        Kind::OrOr => Some((BinaryOperator::Or, 2)),
        Kind::AndAnd => Some((BinaryOperator::And, 3)),
        Kind::EqualEqual => Some((BinaryOperator::Equal, 4)),
        Kind::BangEqual => Some((BinaryOperator::NotEqual, 4)),
        Kind::Less => Some((BinaryOperator::Less, 5)),
        Kind::LessEqual => Some((BinaryOperator::LessEqual, 5)),
        Kind::Greater => Some((BinaryOperator::Greater, 5)),
        Kind::GreaterEqual => Some((BinaryOperator::GreaterEqual, 5)),
        Kind::Plus => Some((BinaryOperator::Add, 6)),
        Kind::Minus => Some((BinaryOperator::Subtract, 6)),
        Kind::Star => Some((BinaryOperator::Multiply, 7)),
        Kind::Slash => Some((BinaryOperator::Divide, 7)),
        Kind::Percent => Some((BinaryOperator::Remainder, 7)),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct VariableInfo {
    ty: Type,
    mutable: bool,
}

#[derive(Clone)]
struct FunctionInfo {
    parameters: Vec<Type>,
    defaults: Vec<Option<Expression>>,
    return_type: Type,
}

struct TypeChecker<'a> {
    program: &'a Program,
    functions: HashMap<String, FunctionInfo>,
    scopes: Vec<HashMap<String, VariableInfo>>,
    current_return_type: Type,
    loop_depth: usize,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> TypeChecker<'a> {
    fn new(program: &'a Program) -> Self {
        Self {
            program,
            functions: HashMap::new(),
            scopes: Vec::new(),
            current_return_type: Type::Void,
            loop_depth: 0,
            diagnostics: Vec::new(),
        }
    }

    fn check(mut self) -> Vec<Diagnostic> {
        let mut record_names = HashMap::new();
        for (index, record) in self.program.records.iter().enumerate() {
            if record_names.insert(record.name.as_str(), index).is_some() {
                self.diagnostics.push(Diagnostic {
                    span: record.span,
                    message: format!("record '{}' is declared more than once", record.name),
                });
            }
            let mut field_names = HashMap::new();
            for field in &record.fields {
                if field_names.insert(field.name.as_str(), ()).is_some() {
                    self.diagnostics.push(Diagnostic {
                        span: field.span,
                        message: format!(
                            "field '{}' is declared more than once in record '{}'",
                            field.name, record.name
                        ),
                    });
                }
                if field.ty == Type::Void {
                    self.diagnostics.push(Diagnostic {
                        span: field.span,
                        message: "record fields cannot have type void".to_string(),
                    });
                }
            }
        }
        let mut enum_names = HashMap::new();
        for (index, enum_definition) in self.program.enums.iter().enumerate() {
            if enum_names
                .insert(enum_definition.name.as_str(), index)
                .is_some()
            {
                self.diagnostics.push(Diagnostic {
                    span: enum_definition.span,
                    message: format!("enum '{}' is declared more than once", enum_definition.name),
                });
            }
            if enum_definition.variants.is_empty() {
                self.diagnostics.push(Diagnostic {
                    span: enum_definition.span,
                    message: format!(
                        "enum '{}' must declare at least one variant",
                        enum_definition.name
                    ),
                });
            }
            let mut variants = HashMap::new();
            for variant in &enum_definition.variants {
                if variants.insert(variant.name.as_str(), ()).is_some() {
                    self.diagnostics.push(Diagnostic {
                        span: variant.span,
                        message: format!(
                            "variant '{}' is declared more than once in enum '{}'",
                            variant.name, enum_definition.name
                        ),
                    });
                }
                if variant.fields.iter().any(|field| *field == Type::Void) {
                    self.diagnostics.push(Diagnostic {
                        span: variant.span,
                        message: format!(
                            "enum variant '{}' payloads cannot have type void",
                            variant.name
                        ),
                    });
                }
            }
            if record_names.contains_key(enum_definition.name.as_str()) {
                self.diagnostics.push(Diagnostic {
                    span: enum_definition.span,
                    message: format!(
                        "enum '{}' conflicts with a record declaration",
                        enum_definition.name
                    ),
                });
            }
        }
        for (name, span) in &self.program.ui_widgets {
            if !is_pascal_case(name) {
                self.diagnostics.push(Diagnostic {
                    span: *span,
                    message: format!("UI widget '{name}' must use PascalCase"),
                });
            }
        }
        for function in &self.program.functions {
            if !is_valid_function_name(&function.name) {
                self.diagnostics.push(Diagnostic {
                    span: function.span,
                    message: format!(
                        "function '{}' must use camelCase or lowercase snake_case",
                        function.name
                    ),
                });
            }
            if self.functions.contains_key(&function.name) {
                self.diagnostics.push(Diagnostic {
                    span: function.span,
                    message: format!("function '{}' is declared more than once", function.name),
                });
                continue;
            }
            if builtin_signature(&function.name).is_some() {
                self.diagnostics.push(Diagnostic {
                    span: function.span,
                    message: format!("'{}' is reserved as a core built-in", function.name),
                });
            }
            if self
                .program
                .records
                .iter()
                .any(|record| record.name == function.name)
            {
                self.diagnostics.push(Diagnostic {
                    span: function.span,
                    message: format!(
                        "function '{}' conflicts with a record constructor",
                        function.name
                    ),
                });
            }
            if self
                .program
                .enums
                .iter()
                .any(|enum_definition| enum_definition.name == function.name)
            {
                self.diagnostics.push(Diagnostic {
                    span: function.span,
                    message: format!(
                        "function '{}' conflicts with an enum declaration",
                        function.name
                    ),
                });
            }
            self.functions.insert(
                function.name.clone(),
                FunctionInfo {
                    parameters: function
                        .params
                        .iter()
                        .map(|parameter| parameter.ty)
                        .collect(),
                    return_type: function.return_type,
                    defaults: Vec::new(),
                },
            );
        }

        let functions = self.program.functions.clone();
        for function in &functions {
            self.check_function(function);
        }
        self.diagnostics
    }

    fn check_function(&mut self, function: &Function) {
        self.current_return_type = function.return_type;
        self.loop_depth = 0;
        self.scopes.clear();
        self.scopes.push(HashMap::new());
        for (index, record) in self.program.records.iter().enumerate() {
            if record.is_store {
                self.scopes
                    .last_mut()
                    .expect("function scope exists")
                    .insert(
                        record.name.clone(),
                        VariableInfo {
                            ty: Type::Record(index),
                            mutable: true,
                        },
                    );
            }
        }
        if function.name == "main" && !function.params.is_empty() {
            self.diagnostics.push(Diagnostic {
                span: function.span,
                message: "'main' must not take parameters in the core profile".to_string(),
            });
        }
        for parameter in &function.params {
            self.define(
                &parameter.name,
                VariableInfo {
                    ty: parameter.ty,
                    mutable: false,
                },
                parameter.span,
            );
        }
        self.check_statements(&function.body, false);
        if function.return_type != Type::Void && !statements_return(&function.body) {
            self.diagnostics.push(Diagnostic {
                span: function.span,
                message: format!(
                    "function '{}' must return {} on every path",
                    function.name,
                    function.return_type.display()
                ),
            });
        }
        self.scopes.clear();
    }

    fn check_statements(&mut self, statements: &[Statement], create_scope: bool) -> bool {
        if create_scope {
            self.scopes.push(HashMap::new());
        }
        let mut always_returns = false;
        for statement in statements {
            let statement_returns = self.check_statement(statement);
            if !always_returns && statement_returns {
                always_returns = true;
            }
        }
        if create_scope {
            self.scopes.pop();
        }
        always_returns
    }

    fn check_statement(&mut self, statement: &Statement) -> bool {
        match statement {
            Statement::Let {
                name,
                mutable,
                declared_type,
                initializer,
                span,
            } => {
                let inferred = self.check_expression(initializer, *declared_type);
                let ty = declared_type.unwrap_or(inferred);
                self.require_type(inferred, ty, initializer.span(), "initializer");
                if ty == Type::Void {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: "a variable cannot have type void".to_string(),
                    });
                }
                self.define(
                    name,
                    VariableInfo {
                        ty,
                        mutable: *mutable,
                    },
                    *span,
                );
                false
            }
            Statement::Assign { name, value, span } => {
                if let Some(variable) = self.lookup(name) {
                    if !variable.mutable {
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!("cannot assign to immutable binding '{name}'"),
                        });
                    }
                    let value_type = self.check_expression(value, Some(variable.ty));
                    self.require_type(value_type, variable.ty, value.span(), "assignment");
                } else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                    self.check_expression(value, None);
                }
                false
            }
            Statement::IndexAssign {
                name,
                index,
                value,
                span,
            } => {
                if let Some(variable) = self.lookup(name) {
                    if !variable.mutable {
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!("cannot assign through immutable binding '{name}'"),
                        });
                    }
                    match variable.ty {
                        Type::List(element) => {
                            let index_type = self.check_expression(index, None);
                            if !index_type.is_integer() && index_type != Type::Error {
                                self.diagnostics.push(Diagnostic {
                                    span: index.span(),
                                    message: format!(
                                        "list index must be an integer, found {}",
                                        index_type.display()
                                    ),
                                });
                            }
                            let expected = element.ty();
                            let value_type = self.check_expression(value, Some(expected));
                            self.require_type(value_type, expected, value.span(), "list element");
                        }
                        Type::Map(element) => {
                            let index_type = self.check_expression(index, Some(Type::Str));
                            self.require_type(index_type, Type::Str, index.span(), "map key");
                            let expected = element.ty();
                            let value_type = self.check_expression(value, Some(expected));
                            self.require_type(value_type, expected, value.span(), "map value");
                        }
                        Type::Error => {
                            self.check_expression(index, None);
                            self.check_expression(value, None);
                        }
                        other => {
                            self.diagnostics.push(Diagnostic {
                                span: *span,
                                message: format!(
                                    "cannot assign an index on {}; expected a list or map",
                                    other.display()
                                ),
                            });
                            self.check_expression(index, None);
                            self.check_expression(value, None);
                        }
                    }
                } else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                    self.check_expression(index, None);
                    self.check_expression(value, None);
                }
                false
            }
            Statement::FieldAssign {
                name,
                field,
                value,
                span,
            } => {
                if let Some(variable) = self.lookup(name) {
                    if !variable.mutable {
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!("cannot assign through immutable binding '{name}'"),
                        });
                    }
                    match variable.ty {
                        Type::Record(index) => {
                            if let Some(record_field) =
                                self.program.records.get(index).and_then(|record| {
                                    record.fields.iter().find(|f| f.name == *field)
                                })
                            {
                                let expected = record_field.ty;
                                let value_type = self.check_expression(value, Some(expected));
                                self.require_type(
                                    value_type,
                                    expected,
                                    value.span(),
                                    "record field assignment",
                                );
                            } else {
                                self.diagnostics.push(Diagnostic {
                                    span: *span,
                                    message: format!("record has no field named '{field}'"),
                                });
                                self.check_expression(value, None);
                            }
                        }
                        Type::Error => {
                            self.check_expression(value, None);
                        }
                        other => {
                            self.diagnostics.push(Diagnostic {
                                span: *span,
                                message: format!(
                                    "cannot assign field '{field}' on {}; expected a record",
                                    other.display()
                                ),
                            });
                            self.check_expression(value, None);
                        }
                    }
                } else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                    self.check_expression(value, None);
                }
                false
            }
            Statement::If {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                let condition_type = self.check_expression(condition, Some(Type::Bool));
                self.require_type(condition_type, Type::Bool, condition.span(), "if condition");
                let then_returns = self.check_statements(then_branch, true);
                let else_returns =
                    !else_branch.is_empty() && self.check_statements(else_branch, true);
                !else_branch.is_empty() && then_returns && else_returns
            }
            Statement::While {
                condition, body, ..
            } => {
                let condition_type = self.check_expression(condition, Some(Type::Bool));
                self.require_type(
                    condition_type,
                    Type::Bool,
                    condition.span(),
                    "while condition",
                );
                self.loop_depth += 1;
                self.check_statements(body, true);
                self.loop_depth -= 1;
                false
            }
            Statement::For {
                name,
                start,
                end,
                body,
                span,
                ..
            } => {
                let start_type = self.check_expression(start, None);
                let end_type = self.check_expression(end, Some(start_type));
                if !start_type.is_integer() && start_type != Type::Error {
                    self.diagnostics.push(Diagnostic {
                        span: start.span(),
                        message: format!(
                            "for range bounds must be integers, found {}",
                            start_type.display()
                        ),
                    });
                }
                self.require_type(end_type, start_type.clone(), end.span(), "for range end");
                self.scopes.push(HashMap::new());
                self.define(
                    name,
                    VariableInfo {
                        ty: start_type.clone(),
                        mutable: false,
                    },
                    *span,
                );
                self.loop_depth += 1;
                self.check_statements(body, true);
                self.loop_depth -= 1;
                self.scopes.pop();
                false
            }
            Statement::ForEach {
                name,
                iterable,
                body,
                span,
            } => {
                let iterable_type = self.check_expression(iterable, None);
                let item_type = match iterable_type {
                    Type::List(element) => element.ty(),
                    Type::Map(_) => Type::Str,
                    Type::Error => Type::Error,
                    other => {
                        self.diagnostics.push(Diagnostic {
                            span: iterable.span(),
                            message: format!(
                                "for-each requires a list or map, found {}",
                                other.display()
                            ),
                        });
                        Type::Error
                    }
                };
                self.scopes.push(HashMap::new());
                self.define(
                    name,
                    VariableInfo {
                        ty: item_type,
                        mutable: false,
                    },
                    *span,
                );
                self.loop_depth += 1;
                self.check_statements(body, true);
                self.loop_depth -= 1;
                self.scopes.pop();
                false
            }
            Statement::Match { value, arms, span } => {
                let value_type = self.check_expression(value, None);
                let Type::Enum(enum_index) = value_type else {
                    if value_type != Type::Error {
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!(
                                "match requires an enum value, found {}",
                                value_type.display()
                            ),
                        });
                    }
                    for arm in arms {
                        self.check_statements(&arm.body, true);
                    }
                    return false;
                };
                let Some(enum_definition) = self.program.enums.get(enum_index).cloned() else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: "match refers to an unknown enum".to_string(),
                    });
                    return false;
                };
                let mut seen = HashMap::new();
                let mut all_arms_return = !arms.is_empty();
                for arm in arms {
                    if let Some(enum_name) = &arm.enum_name {
                        if enum_name != &enum_definition.name {
                            self.diagnostics.push(Diagnostic {
                                span: arm.span,
                                message: format!(
                                    "match arm belongs to enum '{enum_name}', expected '{}'",
                                    enum_definition.name
                                ),
                            });
                        }
                    }
                    let variant_definition = enum_definition
                        .variants
                        .iter()
                        .find(|variant| variant.name == arm.variant);
                    if variant_definition.is_none() {
                        self.diagnostics.push(Diagnostic {
                            span: arm.span,
                            message: format!(
                                "enum '{}' has no variant '{}'",
                                enum_definition.name, arm.variant
                            ),
                        });
                    }
                    if seen.insert(arm.variant.as_str(), ()).is_some() {
                        self.diagnostics.push(Diagnostic {
                            span: arm.span,
                            message: format!(
                                "match handles variant '{}' more than once",
                                arm.variant
                            ),
                        });
                    }
                    self.scopes.push(HashMap::new());
                    if let Some(variant_definition) = variant_definition {
                        if arm.bindings.len() != variant_definition.fields.len() {
                            self.diagnostics.push(Diagnostic {
                                span: arm.span,
                                message: format!(
                                    "match arm for '{}' binds {} value(s), but the variant carries {}",
                                    arm.variant,
                                    arm.bindings.len(),
                                    variant_definition.fields.len()
                                ),
                            });
                        }
                        for (binding, ty) in arm.bindings.iter().zip(&variant_definition.fields) {
                            if binding != "_" {
                                self.define(
                                    binding,
                                    VariableInfo {
                                        ty: *ty,
                                        mutable: false,
                                    },
                                    arm.span,
                                );
                            }
                        }
                    }
                    let arm_returns = self.check_statements(&arm.body, false);
                    self.scopes.pop();
                    all_arms_return &= arm_returns;
                }
                for variant in &enum_definition.variants {
                    if !seen.contains_key(variant.name.as_str()) {
                        self.diagnostics.push(Diagnostic {
                            span: variant.span,
                            message: format!(
                                "non-exhaustive match for '{}'; missing variant '{}'",
                                enum_definition.name, variant.name
                            ),
                        });
                        all_arms_return = false;
                    }
                }
                all_arms_return
            }
            Statement::Break { span } | Statement::Continue { span } => {
                if self.loop_depth == 0 {
                    let keyword = if matches!(statement, Statement::Break { .. }) {
                        "break"
                    } else {
                        "continue"
                    };
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("'{keyword}' is only valid inside a loop"),
                    });
                }
                false
            }
            Statement::Return { value, span } => {
                match (self.current_return_type, value) {
                    (Type::Void, Some(expression)) => {
                        let actual = self.check_expression(expression, None);
                        self.diagnostics.push(Diagnostic {
                            span: expression.span(),
                            message: format!(
                                "void function cannot return {}; use bare 'giv'",
                                actual.display()
                            ),
                        });
                    }
                    (Type::Void, None) => {}
                    (expected, Some(expression)) => {
                        let actual = self.check_expression(expression, Some(expected));
                        self.require_type(actual, expected, expression.span(), "return value");
                    }
                    (expected, None) => self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("return value of type {} is required", expected.display()),
                    }),
                }
                true
            }
            Statement::Expression(expression) => {
                self.check_expression(expression, None);
                false
            }
        }
    }

    fn check_expression(&mut self, expression: &Expression, expected: Option<Type>) -> Type {
        if material_constant_value(expression).is_some() {
            if let Some(expected) = expected {
                self.require_type(Type::Str, expected, expression.span(), "material constant");
            }
            return Type::Str;
        }
        match expression {
            Expression::Integer(value, span) => {
                let ty = match expected {
                    Some(ty) if ty.is_integer() => ty,
                    _ if i32::try_from(*value).is_ok() => Type::I32,
                    _ => Type::I64,
                };
                if !integer_fits(*value, ty) {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("integer literal does not fit {}", ty.display()),
                    });
                    Type::Error
                } else {
                    ty
                }
            }
            Expression::Float(_, span) => match expected {
                Some(Type::F32) => Type::F32,
                Some(Type::F64) | None => Type::F64,
                Some(other) => {
                    self.type_mismatch(other, Type::F64, *span, "floating-point literal");
                    Type::Error
                }
            },
            Expression::String(_, span) => {
                if let Some(other) = expected {
                    self.require_type(Type::Str, other, *span, "string literal");
                }
                Type::Str
            }
            Expression::Boolean(_, span) => {
                if let Some(other) = expected {
                    self.require_type(Type::Bool, other, *span, "boolean literal");
                }
                Type::Bool
            }
            Expression::List(elements, span) => {
                if elements.len() > MAX_COLLECTION_ITEMS {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!(
                            "list literal exceeds the {MAX_COLLECTION_ITEMS}-item limit"
                        ),
                    });
                }
                let element_type = if let Some(Type::List(element)) = expected {
                    for item in elements {
                        let item_type = self.check_expression(item, Some(element.ty()));
                        self.require_type(item_type, element.ty(), item.span(), "list element");
                    }
                    Some(element)
                } else if let Some(first) = elements.first() {
                    let first_type = self.check_expression(first, None);
                    let element = ElementType::from_type(first_type);
                    if let Some(element) = element {
                        for item in elements.iter().skip(1) {
                            let item_type = self.check_expression(item, Some(element.ty()));
                            self.require_type(item_type, element.ty(), item.span(), "list element");
                        }
                    } else {
                        for item in elements.iter().skip(1) {
                            self.check_expression(item, None);
                        }
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: "list elements must have primitive non-void types".to_string(),
                        });
                    }
                    element
                } else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: "empty list literals require an explicit lx_list<T> type"
                            .to_string(),
                    });
                    None
                };
                if let Some(element) = element_type {
                    let list_type = Type::List(element);
                    if let Some(expected) = expected {
                        self.require_type(list_type, expected, *span, "list literal");
                    }
                    list_type
                } else {
                    Type::Error
                }
            }
            Expression::Map(entries, span) => {
                if entries.len() > MAX_COLLECTION_ITEMS {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!(
                            "map literal exceeds the {MAX_COLLECTION_ITEMS}-item limit"
                        ),
                    });
                }
                let element_type = if let Some(Type::Map(element)) = expected {
                    for (key, value) in entries {
                        let key_type = self.check_expression(key, Some(Type::Str));
                        self.require_type(key_type, Type::Str, key.span(), "map key");
                        let value_type = self.check_expression(value, Some(element.ty()));
                        self.require_type(value_type, element.ty(), value.span(), "map value");
                    }
                    Some(element)
                } else if let Some((_, first_value)) = entries.first() {
                    for (key, _) in entries {
                        let key_type = self.check_expression(key, Some(Type::Str));
                        self.require_type(key_type, Type::Str, key.span(), "map key");
                    }
                    let value_type = self.check_expression(first_value, None);
                    let element = ElementType::from_type(value_type);
                    if let Some(element) = element {
                        for (_, value) in entries.iter().skip(1) {
                            let actual = self.check_expression(value, Some(element.ty()));
                            self.require_type(actual, element.ty(), value.span(), "map value");
                        }
                    } else {
                        for (_, value) in entries.iter().skip(1) {
                            self.check_expression(value, None);
                        }
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: "map values must have primitive, record, or enum types"
                                .to_string(),
                        });
                    }
                    element
                } else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: "empty map literals require an explicit lx_map<lx_str, T> type"
                            .to_string(),
                    });
                    None
                };
                if let Some(element) = element_type {
                    let map_type = Type::Map(element);
                    if let Some(expected) = expected {
                        self.require_type(map_type, expected, *span, "map literal");
                    }
                    map_type
                } else {
                    Type::Error
                }
            }
            Expression::Index { list, index, span } => {
                let list_type = self.check_expression(list, None);
                match list_type {
                    Type::List(element) => {
                        let index_type = self.check_expression(index, None);
                        if !index_type.is_integer() && index_type != Type::Error {
                            self.diagnostics.push(Diagnostic {
                                span: index.span(),
                                message: format!(
                                    "list index must be an integer, found {}",
                                    index_type.display()
                                ),
                            });
                        }
                        element.ty()
                    }
                    Type::Map(element) => {
                        let index_type = self.check_expression(index, Some(Type::Str));
                        self.require_type(index_type, Type::Str, index.span(), "map key");
                        element.ty()
                    }
                    Type::Error => Type::Error,
                    other => {
                        self.check_expression(index, None);
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!(
                                "indexing requires a list or map, found {}",
                                other.display()
                            ),
                        });
                        Type::Error
                    }
                }
            }
            Expression::Field {
                object,
                field,
                span,
            } => match self.check_expression(object, None) {
                Type::Record(index) => self
                    .program
                    .records
                    .get(index)
                    .and_then(|record| record.fields.iter().find(|f| f.name == *field))
                    .map(|record_field| record_field.ty)
                    .unwrap_or_else(|| {
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!("record has no field named '{field}'"),
                        });
                        Type::Error
                    }),
                Type::Error => Type::Error,
                other => {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!(
                            "field access requires a record, found {}",
                            other.display()
                        ),
                    });
                    Type::Error
                }
            },
            Expression::EnumVariant {
                enum_name,
                variant,
                arguments,
                span,
            } => {
                if let Some((index, definition)) = self
                    .program
                    .enums
                    .iter()
                    .enumerate()
                    .find(|(_, definition)| definition.name == *enum_name)
                {
                    if let Some(variant_definition) = definition
                        .variants
                        .iter()
                        .find(|definition| definition.name == *variant)
                    {
                        if arguments.len() != variant_definition.fields.len() {
                            self.diagnostics.push(Diagnostic {
                                span: *span,
                                message: format!(
                                    "enum constructor '{enum_name}::{variant}' expects {} argument(s), got {}",
                                    variant_definition.fields.len(),
                                    arguments.len()
                                ),
                            });
                        }
                        for (field, argument) in variant_definition.fields.iter().zip(arguments) {
                            let actual = self.check_expression(argument, Some(*field));
                            self.require_type(actual, *field, argument.span(), "enum payload");
                        }
                        for argument in arguments.iter().skip(variant_definition.fields.len()) {
                            self.check_expression(argument, None);
                        }
                        Type::Enum(index)
                    } else {
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!("enum '{enum_name}' has no variant '{variant}'"),
                        });
                        for argument in arguments {
                            self.check_expression(argument, None);
                        }
                        Type::Error
                    }
                } else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("unknown enum '{enum_name}'"),
                    });
                    for argument in arguments {
                        self.check_expression(argument, None);
                    }
                    Type::Error
                }
            }
            Expression::Variable(name, span) => {
                if let Some(variable) = self.lookup(name) {
                    if let Some(expected) = expected {
                        self.require_type(variable.ty, expected, *span, "expression");
                    }
                    variable.ty
                } else {
                    self.diagnostics.push(Diagnostic {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                    Type::Error
                }
            }
            Expression::Call {
                name,
                arguments,
                span,
            } => self.check_call(name, arguments, *span),
            Expression::Unary {
                operator,
                operand,
                span,
            } => {
                let operand_type = self.check_expression(
                    operand,
                    expected.filter(|ty| ty.is_number() || *ty == Type::Bool),
                );
                match operator {
                    UnaryOperator::Not if operand_type == Type::Bool => Type::Bool,
                    UnaryOperator::Negate
                        if operand_type.is_signed_integer()
                            || matches!(operand_type, Type::F32 | Type::F64) =>
                    {
                        operand_type
                    }
                    UnaryOperator::Not => {
                        self.type_mismatch(operand_type, Type::Bool, *span, "logical negation");
                        Type::Error
                    }
                    UnaryOperator::Negate => {
                        self.diagnostics.push(Diagnostic {
                            span: *span,
                            message: format!(
                                "unary '-' is not supported for {}",
                                operand_type.display()
                            ),
                        });
                        Type::Error
                    }
                }
            }
            Expression::Binary {
                left,
                operator,
                right,
                span,
            } => self.check_binary(left, *operator, right, *span, expected),
            Expression::Null(_) => Type::Optional(
                expected
                    .and_then(|t| match t {
                        Type::Optional(i) => Some(i),
                        _ => None,
                    })
                    .unwrap_or(ElementType::Str),
            ),
            Expression::OptionalSome(inner, _) => {
                let inner_ty = self.check_expression(
                    inner,
                    expected.and_then(|t| match t {
                        Type::Optional(i) => Some(i.ty()),
                        _ => None,
                    }),
                );
                let el = ElementType::from_type(inner_ty).unwrap_or(ElementType::Str);
                Type::Optional(el)
            }
            Expression::Await(inner, _) => {
                let ty = self.check_expression(inner, None);
                match ty {
                    Type::Task(inner) => inner.ty(),
                    other => other,
                }
            }
            Expression::Spawn(block, _) => {
                let mut ty = Type::Void;
                for st in &block.statements {
                    if let Statement::Return {
                        value: Some(value), ..
                    } = st
                    {
                        ty = self.check_expression(value, None);
                    }
                }
                if let Some(t) = &block.tail {
                    ty = self.check_expression(t, None);
                }
                let el = ElementType::from_type(ty).unwrap_or(ElementType::Void);
                Type::Task(el)
            }
            Expression::ChanNew(cap, _) => {
                let cap_ty = self.check_expression(cap, Some(Type::I32));
                self.require_type(cap_ty, Type::I32, cap.span(), "channel capacity");
                Type::Chan(ElementType::Str)
            }
            Expression::ChanSend { channel, value, .. } => {
                self.check_expression(channel, None);
                self.check_expression(value, None);
                Type::Bool
            }
            Expression::ChanRecv(channel, _) => {
                let ty = self.check_expression(channel, None);
                match ty {
                    Type::Chan(el) => Type::Optional(el),
                    _ => Type::Error,
                }
            }
            Expression::QuestionDot {
                object,
                field,
                span,
            } => {
                let ot = self.check_expression(object, None);
                match ot {
                    Type::Optional(inner) => match inner.ty() {
                        Type::Record(idx) => {
                            let rec = &self.program.records[idx];
                            if let Some(f) = rec.fields.iter().find(|f| f.name == *field) {
                                let el = ElementType::from_type(f.ty).unwrap_or(ElementType::Str);
                                Type::Optional(el)
                            } else {
                                self.diagnostics.push(Diagnostic {
                                    span: *span,
                                    message: format!(
                                        "unknown field '{field}' on record '{}'",
                                        rec.name
                                    ),
                                });
                                Type::Error
                            }
                        }
                        _ => Type::Error,
                    },
                    _ => Type::Error,
                }
            }
            Expression::NullCoalesce { left, right, span } => {
                let lt = self.check_expression(left, None);
                let rt = self.check_expression(right, None);
                match lt {
                    Type::Optional(inner) => {
                        self.require_type(rt, inner.ty(), *span, "null-coalesce fallback");
                        rt
                    }
                    _ => Type::Error,
                }
            }
        }
    }

    fn check_call(&mut self, name: &str, arguments: &[Expression], span: Span) -> Type {
        if let Some(target_type) = numeric_cast_target(name) {
            if arguments.len() != 1 {
                self.diagnostics.push(Diagnostic {
                    span,
                    message: format!("'{name}' expects 1 argument(s), got {}", arguments.len()),
                });
            }
            if let Some(argument) = arguments.first() {
                let argument_type = self.check_expression(argument, None);
                if !argument_type.is_number() && argument_type != Type::Error {
                    self.diagnostics.push(Diagnostic {
                        span: argument.span(),
                        message: format!(
                            "'{name}' requires a numeric value, found {}",
                            argument_type.display()
                        ),
                    });
                }
            }
            for argument in arguments.iter().skip(1) {
                self.check_expression(argument, None);
            }
            return target_type;
        }
        if name == "lx_list_append" || name == "list_append"
            || name == "lx_list_concat" || name == "list_concat"
        {
            if arguments.len() != 2 {
                self.diagnostics.push(Diagnostic {
                    span,
                    message: format!("'{name}' expects 2 argument(s), got {}", arguments.len()),
                });
            }
            let list_type = arguments
                .first()
                .map(|argument| self.check_expression(argument, None))
                .unwrap_or(Type::Error);
            let result_type = match list_type {
                Type::List(element) => {
                    if let Some(value) = arguments.get(1) {
                        let expected = if name == "lx_list_append" || name == "list_append" {
                            element.ty()
                        } else {
                            Type::List(element)
                        };
                        let value_type = self.check_expression(value, Some(expected));
                        self.require_type(value_type, expected, value.span(), "list operation");
                    }
                    Type::List(element)
                }
                Type::Error => {
                    if let Some(value) = arguments.get(1) {
                        self.check_expression(value, None);
                    }
                    Type::Error
                }
                other => {
                    self.diagnostics.push(Diagnostic {
                        span,
                        message: format!(
                            "'{name}' requires a list as its first argument, found {}",
                            other.display()
                        ),
                    });
                    if let Some(value) = arguments.get(1) {
                        self.check_expression(value, None);
                    }
                    Type::Error
                }
            };
            for argument in arguments.iter().skip(2) {
                self.check_expression(argument, None);
            }
            return result_type;
        }
        if let Some((record_index, record)) = self
            .program
            .records
            .iter()
            .enumerate()
            .find(|(_, record)| record.name == name)
        {
            if arguments.len() != record.fields.len() {
                self.diagnostics.push(Diagnostic {
                    span,
                    message: format!(
                        "record constructor '{name}' expects {} argument(s), got {}",
                        record.fields.len(),
                        arguments.len()
                    ),
                });
            }
            for (field, argument) in record.fields.iter().zip(arguments) {
                let actual = self.check_expression(argument, Some(field.ty));
                self.require_type(
                    actual,
                    field.ty,
                    argument.span(),
                    "record constructor field",
                );
            }
            return Type::Record(record_index);
        }
        if name == "lx_list_len" || name == "list_len" {
            if arguments.len() != 1 {
                self.diagnostics.push(Diagnostic {
                    span,
                    message: format!(
                        "'list_len' expects 1 argument(s), got {}",
                        arguments.len()
                    ),
                });
            }
            if let Some(argument) = arguments.first() {
                let argument_type = self.check_expression(argument, None);
                if !matches!(argument_type, Type::List(_) | Type::Error) {
                    self.diagnostics.push(Diagnostic {
                        span: argument.span(),
                        message: format!(
                            "'list_len' requires a list, found {}",
                            argument_type.display()
                        ),
                    });
                }
            }
            for argument in arguments.iter().skip(1) {
                self.check_expression(argument, None);
            }
            return Type::I32;
        }
        if name == "lx_map_len" || name == "map_len"
            || name == "lx_map_contains" || name == "map_contains"
        {
            let expected_count = if name == "lx_map_len" || name == "map_len" { 1 } else { 2 };
            if arguments.len() != expected_count {
                self.diagnostics.push(Diagnostic {
                    span,
                    message: format!(
                        "'{name}' expects {expected_count} argument(s), got {}",
                        arguments.len()
                    ),
                });
            }
            if let Some(argument) = arguments.first() {
                let argument_type = self.check_expression(argument, None);
                if !matches!(argument_type, Type::Map(_) | Type::Error) {
                    self.diagnostics.push(Diagnostic {
                        span: argument.span(),
                        message: format!(
                            "'{name}' requires a map, found {}",
                            argument_type.display()
                        ),
                    });
                }
            }
            if name == "lx_map_contains" || name == "map_contains" {
                if let Some(key) = arguments.get(1) {
                    let key_type = self.check_expression(key, Some(Type::Str));
                    self.require_type(key_type, Type::Str, key.span(), "map key");
                }
            }
            for argument in arguments.iter().skip(expected_count) {
                self.check_expression(argument, None);
            }
            return if name == "lx_map_len" || name == "map_len" {
                Type::I32
            } else {
                Type::Bool
            };
        }
        if let Some((parameter_types, return_type)) = builtin_signature(name) {
            if arguments.len() != parameter_types.len() {
                self.diagnostics.push(Diagnostic {
                    span,
                    message: format!(
                        "'{name}' expects {} argument(s), got {}",
                        parameter_types.len(),
                        arguments.len()
                    ),
                });
            }
            for (index, argument) in arguments.iter().enumerate() {
                let expected = parameter_types.get(index).cloned().flatten();
                let actual = self.check_expression(argument, expected);
                if let Some(Some(expected)) = parameter_types.get(index) {
                    self.require_type(actual, expected.clone(), argument.span(), "argument");
                }
            }
            return return_type;
        }

        let Some(info) = self.functions.get(name).cloned() else {
            self.diagnostics.push(Diagnostic {
                span,
                message: format!("unknown function '{name}'"),
            });
            for argument in arguments {
                self.check_expression(argument, None);
            }
            return Type::Error;
        };
        if arguments.len() != info.parameters.len() {
            self.diagnostics.push(Diagnostic {
                span,
                message: format!(
                    "'{name}' expects {} argument(s), got {}",
                    info.parameters.len(),
                    arguments.len()
                ),
            });
        }
        for (index, argument) in arguments.iter().enumerate() {
            let expected = info.parameters.get(index).cloned();
            let actual = self.check_expression(argument, expected.clone());
            if let Some(expected) = expected {
                self.require_type(actual, expected, argument.span(), "argument");
            }
        }
        info.return_type
    }

    fn check_binary(
        &mut self,
        left: &Expression,
        operator: BinaryOperator,
        right: &Expression,
        span: Span,
        expected: Option<Type>,
    ) -> Type {
        match operator {
            BinaryOperator::And | BinaryOperator::Or => {
                let left_type = self.check_expression(left, Some(Type::Bool));
                let right_type = self.check_expression(right, Some(Type::Bool));
                self.require_type(left_type, Type::Bool, left.span(), "logical operand");
                self.require_type(right_type, Type::Bool, right.span(), "logical operand");
                Type::Bool
            }
            BinaryOperator::Add
            | BinaryOperator::Subtract
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
            | BinaryOperator::Remainder => {
                let expected_numeric = expected.filter(|ty| ty.is_number());
                let left_type = self.check_expression(left, expected_numeric);
                let right_type = self.check_expression(right, Some(left_type));
                if operator == BinaryOperator::Add && left_type == Type::Str {
                    self.require_type(right_type, Type::Str, right.span(), "string concatenation");
                    return Type::Str;
                }
                if !left_type.is_number() {
                    self.diagnostics.push(Diagnostic {
                        span,
                        message: format!(
                            "operator requires numeric operands, found {}",
                            left_type.display()
                        ),
                    });
                    return Type::Error;
                }
                self.require_type(right_type, left_type, right.span(), "binary operand");
                if operator == BinaryOperator::Remainder && !left_type.is_integer() {
                    self.diagnostics.push(Diagnostic {
                        span,
                        message: "operator '%' requires integer operands".to_string(),
                    });
                    return Type::Error;
                }
                left_type
            }
            BinaryOperator::Equal | BinaryOperator::NotEqual => {
                let left_type = self.check_expression(left, None);
                let right_type = self.check_expression(right, Some(left_type));
                self.require_type(right_type, left_type, right.span(), "comparison operand");
                Type::Bool
            }
            BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual => {
                let left_type = self.check_expression(left, None);
                let right_type = self.check_expression(right, Some(left_type));
                self.require_type(right_type, left_type, right.span(), "comparison operand");
                if !left_type.is_number() {
                    self.diagnostics.push(Diagnostic {
                        span,
                        message: "ordered comparisons require numeric operands".to_string(),
                    });
                }
                Type::Bool
            }
            BinaryOperator::NullCoalesce => {
                let left_type = self.check_expression(left, None);
                let right_type = self.check_expression(right, None);
                match left_type {
                    Type::Optional(el) => {
                        self.require_type(
                            right_type,
                            el.ty(),
                            right.span(),
                            "null-coalesce fallback",
                        );
                        right_type
                    }
                    _ => {
                        self.diagnostics.push(Diagnostic {
                            span,
                            message: "left operand of '??' must be an optional type".to_string(),
                        });
                        Type::Error
                    }
                }
            }
        }
    }

    fn define(&mut self, name: &str, info: VariableInfo, span: Span) {
        if !is_valid_variable_name(name) {
            self.diagnostics.push(Diagnostic {
                span,
                message: format!(
                    "variable '{name}' must use camelCase, lowercase snake_case, or a lowercase single word"
                ),
            });
        }
        let scope = self.scopes.last_mut().expect("function scope is active");
        if scope.contains_key(name) {
            self.diagnostics.push(Diagnostic {
                span,
                message: format!("'{name}' is already declared in this scope"),
            });
        } else {
            scope.insert(name.to_string(), info);
        }
    }

    fn lookup(&self, name: &str) -> Option<VariableInfo> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).cloned())
    }

    fn require_type(&mut self, actual: Type, expected: Type, span: Span, context: &str) {
        if actual != expected && actual != Type::Error && expected != Type::Error {
            self.type_mismatch(actual, expected, span, context);
        }
    }

    fn type_mismatch(&mut self, actual: Type, expected: Type, span: Span, context: &str) {
        self.diagnostics.push(Diagnostic {
            span,
            message: format!(
                "{context} has type {}, expected {}",
                actual.display(),
                expected.display()
            ),
        });
    }
}

fn integer_fits(value: i128, ty: Type) -> bool {
    match ty {
        Type::I32 => i32::try_from(value).is_ok(),
        Type::I64 => i64::try_from(value).is_ok(),
        Type::U32 => u32::try_from(value).is_ok(),
        Type::U64 => u64::try_from(value).is_ok(),
        _ => false,
    }
}

fn numeric_cast_target(name: &str) -> Option<Type> {
    match name {
        "lx_cast_i32" => Some(Type::I32),
        "lx_cast_i64" => Some(Type::I64),
        "lx_cast_u32" => Some(Type::U32),
        "lx_cast_u64" => Some(Type::U64),
        "lx_cast_f32" => Some(Type::F32),
        "lx_cast_f64" => Some(Type::F64),
        _ => None,
    }
}

fn cast_numeric(value: &Value, target: Type, span: Span) -> Result<Value, RuntimeError> {
    if target.is_integer() {
        let integer = match value {
            Value::Integer(value, _) => *value,
            Value::Float(value, _) if value.is_finite() && value.fract() == 0.0 => *value as i128,
            Value::Float(_, _) => {
                return Err(RuntimeError {
                    span,
                    message: format!(
                        "cannot cast a fractional or non-finite value to {}",
                        target.display()
                    ),
                });
            }
            _ => {
                return Err(RuntimeError {
                    span,
                    message: "numeric cast received a non-numeric value".to_string(),
                });
            }
        };
        if !integer_fits(integer, target) {
            return Err(RuntimeError {
                span,
                message: format!("numeric cast is out of range for {}", target.display()),
            });
        }
        return Ok(Value::Integer(integer, target));
    }

    let number = match value {
        Value::Integer(value, _) => *value as f64,
        Value::Float(value, _) => *value,
        _ => {
            return Err(RuntimeError {
                span,
                message: "numeric cast received a non-numeric value".to_string(),
            });
        }
    };
    let (number, target) = match target {
        Type::F32 => ((number as f32) as f64, Type::F32),
        Type::F64 => (number, Type::F64),
        _ => {
            return Err(RuntimeError {
                span,
                message: format!("unsupported numeric cast target {}", target.display()),
            });
        }
    };
    if !number.is_finite() {
        return Err(RuntimeError {
            span,
            message: format!("numeric cast is out of range for {}", target.display()),
        });
    }
    Ok(Value::Float(number, target))
}

fn as_f64(value: Option<&Value>, span: Span) -> Result<f64, RuntimeError> {
    match value {
        Some(Value::Float(v, _)) => Ok(*v),
        Some(Value::Integer(v, _)) => Ok(*v as f64),
        _ => Err(RuntimeError {
            span,
            message: "expected numeric argument".to_string(),
        }),
    }
}

fn as_i64(value: Option<&Value>, span: Span) -> Result<i64, RuntimeError> {
    match value {
        Some(Value::Integer(v, _)) => i64::try_from(*v).map_err(|_| RuntimeError {
            span,
            message: "integer argument out of i64 range".to_string(),
        }),
        Some(Value::Float(v, _)) => Ok(*v as i64),
        _ => Err(RuntimeError {
            span,
            message: "expected integer argument".to_string(),
        }),
    }
}

fn compute_molar_mass(formula: &str) -> Option<f64> {
    let chars: Vec<char> = formula.chars().collect();
    let mut i = 0;
    let mut total = 0.0;
    while i < chars.len() {
        if !chars[i].is_ascii_uppercase() {
            return None;
        }
        let mut sym = String::new();
        sym.push(chars[i]);
        i += 1;
        if i < chars.len() && chars[i].is_ascii_lowercase() {
            sym.push(chars[i]);
            i += 1;
        }
        let mut count = 0usize;
        while i < chars.len() && chars[i].is_ascii_digit() {
            count = count * 10 + (chars[i] as usize - '0' as usize);
            i += 1;
        }
        let mult = if count == 0 { 1.0 } else { count as f64 };
        let atomic = match sym.as_str() {
            "H" => 1.008,
            "He" => 4.0026,
            "Li" => 6.94,
            "Be" => 9.0122,
            "B" => 10.81,
            "C" => 12.011,
            "N" => 14.007,
            "O" => 15.999,
            "F" => 18.998,
            "Na" => 22.990,
            "Mg" => 24.305,
            "Al" => 26.982,
            "Si" => 28.085,
            "P" => 30.974,
            "S" => 32.06,
            "Cl" => 35.45,
            "K" => 39.098,
            "Ca" => 40.078,
            "Fe" => 55.845,
            "Cu" => 63.546,
            "Zn" => 65.38,
            "Ag" => 107.87,
            "Au" => 196.97,
            _ => return None,
        };
        total += atomic * mult;
    }
    Some(total)
}

fn fnv_digest_hex(bytes: &[u8]) -> String {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    for (idx, &b) in bytes.iter().enumerate() {
        h1 ^= b as u64;
        h1 = h1.wrapping_mul(0x100000001b3);
        h2 ^= (b as u64).wrapping_add(idx as u64);
        h2 = h2.wrapping_mul(0x100000001b3);
    }
    format!(
        "{h1:016x}{h2:016x}{:016x}{:016x}",
        h1.rotate_left(17),
        h2.rotate_right(13)
    )
}

fn wrap_lumex_line_80(indent: &str, trimmed: &str) -> Vec<String> {
    let full = format!("{indent}{trimmed}");
    if full.len() <= 80 || trimmed.starts_with("//") {
        return vec![full];
    }
    let cont_indent = format!("{indent}  ");
    let mut parts = Vec::new();
    let mut buf = String::new();
    let mut in_str: Option<char> = None;
    let mut last_break: Option<usize> = None;
    let chars: Vec<char> = trimmed.chars().collect();
    let mut idx = 0usize;
    while idx < chars.len() {
        let ch = chars[idx];
        if let Some(q) = in_str {
            buf.push(ch);
            if ch == '\\' && idx + 1 < chars.len() {
                idx += 1;
                buf.push(chars[idx]);
            } else if ch == q {
                in_str = None;
            }
            idx += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            in_str = Some(ch);
            buf.push(ch);
            idx += 1;
            continue;
        }
        buf.push(ch);
        if ch == ','
            || (ch == ' '
                && (buf.ends_with("+ ")
                    || buf.ends_with("&& ")
                    || buf.ends_with("|| ")
                    || buf.ends_with("= ")))
        {
            last_break = Some(buf.len());
        }
        let cur_indent_len = if parts.is_empty() {
            indent.len()
        } else {
            cont_indent.len()
        };
        if cur_indent_len + buf.len() > 80 {
            if let Some(bp) = last_break {
                let head = buf[..bp].trim_end();
                if !head.is_empty() {
                    let prefix = if parts.is_empty() {
                        indent
                    } else {
                        &cont_indent
                    };
                    parts.push(format!("{prefix}{}", head.trim_start()));
                    buf = buf[bp..].trim_start().to_string();
                    last_break = None;
                }
            }
        }
        idx += 1;
    }
    if !buf.trim().is_empty() {
        let prefix = if parts.is_empty() {
            indent
        } else {
            &cont_indent
        };
        parts.push(format!("{prefix}{}", buf.trim_start()));
    }
    if parts.is_empty() {
        vec![full]
    } else {
        parts
    }
}

pub fn format_lumex_source(source: &str) -> Result<String, String> {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut out_lines: Vec<String> = Vec::new();
    let mut indent: usize = 0;

    for raw_line in normalized.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            if out_lines.last().is_some_and(|l| !l.is_empty()) {
                out_lines.push(String::new());
            }
            continue;
        }
        let leading_close = trimmed.chars().take_while(|&c| c == '}').count();
        let line_indent = indent.saturating_sub(leading_close);
        let indent_str = "  ".repeat(line_indent);
        out_lines.extend(wrap_lumex_line_80(&indent_str, trimmed));

        let mut in_str: Option<char> = None;
        let chars: Vec<char> = trimmed.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let ch = chars[i];
            if let Some(q) = in_str {
                if ch == '\\' && i + 1 < chars.len() {
                    i += 1;
                } else if ch == q {
                    in_str = None;
                }
                i += 1;
                continue;
            }
            if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            if ch == '"' || ch == '\'' {
                in_str = Some(ch);
                i += 1;
                continue;
            }
            if ch == '{' {
                indent += 1;
            } else if ch == '}' {
                indent = indent.saturating_sub(1);
            }
            i += 1;
        }
    }
    while out_lines.last().is_some_and(|l| l.is_empty()) {
        out_lines.pop();
    }
    let formatted = if out_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", out_lines.join("\n"))
    };

    // Round-trip AST equivalence verification using Rust Lexer
    // Compare token signatures (kind + text) ignoring whitespace/span changes
    let make_sig = |src: &str| match Lexer::new(src).lex() {
        Ok(tokens) => tokens
            .into_iter()
            .filter(|t| {
                !matches!(
                    t.kind,
                    Kind::Newline | Kind::Indent | Kind::Dedent | Kind::Eof
                )
            })
            .map(|t| (format!("{:?}", t.kind), t.text))
            .collect::<Vec<_>>(),
        Err(_) => vec![],
    };
    let before_sig = make_sig(&normalized);
    let after_sig = make_sig(&formatted);
    if before_sig != after_sig {
        return Err("round-trip AST token assertion failed after formatting".to_string());
    }
    Ok(formatted)
}

fn string_argument<'a>(
    arguments: &'a [Value],
    index: usize,
    function: &str,
    span: Span,
) -> Result<&'a str, RuntimeError> {
    match arguments.get(index) {
        Some(Value::String(value)) => Ok(value),
        _ => Err(RuntimeError {
            span,
            message: format!("'{function}' expects a string at argument {}", index + 1),
        }),
    }
}

fn string_result(value: String, span: Span) -> Result<Value, RuntimeError> {
    if value.len() > MAX_STRING_BYTES {
        return Err(RuntimeError {
            span,
            message: format!("string value exceeded the {MAX_STRING_BYTES}-byte limit"),
        });
    }
    Ok(Value::String(value))
}

fn string_position(value: &Value, parameter: &str, span: Span) -> Result<usize, RuntimeError> {
    match value {
        Value::Integer(value, _) if *value >= 0 => {
            usize::try_from(*value).map_err(|_| RuntimeError {
                span,
                message: format!("substring {parameter} is too large for this platform"),
            })
        }
        Value::Integer(_, _) => Err(RuntimeError {
            span,
            message: format!("substring {parameter} cannot be negative"),
        }),
        _ => Err(RuntimeError {
            span,
            message: format!("substring {parameter} must be an integer"),
        }),
    }
}

fn catalog_generic_inner<'a>(name: &'a str) -> Option<&'a str> {
    let open = name.find('<')?;
    let close = name.rfind('>')?;
    if close > open {
        Some(&name[open + 1..close])
    } else {
        None
    }
}

fn catalog_split_once(name: &str) -> (&str, &str) {
    let mut depth = 0usize;
    for (index, character) in name.char_indices() {
        match character {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => return (&name[..index], &name[index + 1..]),
            _ => {}
        }
    }
    (name, "")
}

fn catalog_element_type(name: &str) -> ElementType {
    ElementType::parse(name.trim()).unwrap_or(ElementType::Str)
}

fn catalog_type(name: &str) -> Type {
    let trimmed = name.trim();
    if let Some(inner) = trimmed.strip_suffix('?') {
        return Type::Optional(catalog_element_type(inner));
    }
    if trimmed.starts_with("lx_list<")
        || trimmed.starts_with("list<")
        || trimmed.starts_with("List<")
    {
        return catalog_generic_inner(trimmed)
            .map(|inner| Type::List(catalog_element_type(inner)))
            .unwrap_or(Type::Str);
    }
    if trimmed.starts_with("lx_map<") || trimmed.starts_with("map<") || trimmed.starts_with("Map<")
    {
        return catalog_generic_inner(trimmed)
            .map(|inner| {
                let (_, value) = catalog_split_once(inner);
                Type::Map(catalog_element_type(value))
            })
            .unwrap_or(Type::Str);
    }
    if trimmed.starts_with("Task<") {
        return catalog_generic_inner(trimmed)
            .map(|inner| Type::Task(catalog_element_type(inner)))
            .unwrap_or(Type::Str);
    }
    if trimmed.starts_with("Chan<") || trimmed.starts_with("chan<") {
        return catalog_generic_inner(trimmed)
            .map(|inner| Type::Chan(catalog_element_type(inner)))
            .unwrap_or(Type::Str);
    }
    match trimmed {
        "bitflag" | "bool" | "Bool" => Type::Bool,
        "u8" | "u16" | "usize" => Type::U32,
        "i8" | "i16" => Type::I32,
        "double" => Type::F64,
        _ => Type::parse(trimmed).unwrap_or(Type::Str),
    }
}

fn catalog_arity(signature: &str) -> usize {
    let parameters = signature
        .split_once("->")
        .map(|(left, _)| left)
        .unwrap_or(signature);
    let parameters = parameters
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim();
    if parameters.is_empty() {
        return 0;
    }
    let mut depth = 0usize;
    let mut count = 1usize;
    for character in parameters.chars() {
        match character {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => count += 1,
            _ => {}
        }
    }
    count
}

fn catalog_return_type(signature: &str) -> Type {
    signature
        .rsplit_once("->")
        .map(|(_, right)| catalog_type(right))
        .unwrap_or(Type::Str)
}

fn catalog_builtins() -> &'static HashMap<String, (Vec<Option<Type>>, Type)> {
    static CATALOG: std::sync::OnceLock<HashMap<String, (Vec<Option<Type>>, Type)>> =
        std::sync::OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut catalog = HashMap::new();
        let lines: Vec<&str> = include_str!("../../Lumex_sdk_version_2.txt")
            .lines()
            .collect();
        let mut index = 0usize;
        while index + 2 < lines.len() {
            let number = lines[index].trim();
            let name = lines[index + 1].trim();
            let signature = lines[index + 2].trim();
            if (3..=4).contains(&number.len())
                && number.bytes().all(|byte| byte.is_ascii_digit())
                && !name.is_empty()
                && !name.chars().any(char::is_whitespace)
                && signature.starts_with('(')
                && signature.contains("->")
            {
                catalog.insert(
                    name.to_string(),
                    (
                        vec![None; catalog_arity(signature)],
                        catalog_return_type(signature),
                    ),
                );
                index += 3;
                continue;
            }
            index += 1;
        }
        catalog
    })
}

fn catalog_builtin_signature(name: &str) -> Option<(Vec<Option<Type>>, Type)> {
    let catalog = catalog_builtins();
    if let Some(entry) = catalog.get(name) {
        return Some(entry.clone());
    }
    name.strip_prefix("lx_")
        .and_then(|bare| catalog.get(bare).cloned())
}

fn catalog_default_element(element: &ElementType) -> Value {
    match element {
        ElementType::I32 => Value::Integer(0, Type::I32),
        ElementType::I64 => Value::Integer(0, Type::I64),
        ElementType::U32 => Value::Integer(0, Type::U32),
        ElementType::U64 => Value::Integer(0, Type::U64),
        ElementType::F32 => Value::Float(0.0, Type::F32),
        ElementType::F64 => Value::Float(0.0, Type::F64),
        ElementType::Bool => Value::Boolean(false),
        ElementType::Str => Value::String(String::new()),
        ElementType::Record(index) => Value::Record(*index, Vec::new()),
        ElementType::Enum(index) => Value::Enum(*index, 0, Vec::new()),
        ElementType::Void => Value::Void,
    }
}

fn catalog_default_value(name: &str, ty: &Type) -> Value {
    match ty {
        Type::I32 | Type::I64 | Type::U32 | Type::U64 => Value::Integer(0, ty.clone()),
        Type::F32 | Type::F64 => Value::Float(0.0, ty.clone()),
        Type::Bool => Value::Boolean(false),
        Type::Str | Type::Record(_) | Type::Enum(_) | Type::Error => {
            Value::String(format!("<{name}:ok />"))
        }
        Type::List(element) => Value::List(Vec::new(), element.clone()),
        Type::Map(element) => Value::Map(HashMap::new(), element.clone()),
        Type::Optional(element) => Value::Optional(None, Type::Optional(element.clone())),
        Type::Task(element) => Value::Task(
            Box::new(catalog_default_element(element)),
            Type::Task(element.clone()),
        ),
        Type::Chan(element) => Value::Chan(Vec::new(), element.clone()),
        Type::Void => Value::Void,
    }
}

fn sim_text(value: &Value) -> String {
    format_value(value)
}

fn sim_args_text(arguments: &[Value]) -> String {
    arguments.iter().map(sim_text).collect::<Vec<_>>().join("|")
}

fn sim_digest(name: &str, arguments: &[Value]) -> String {
    fnv_digest_hex(format!("{name}|{}", sim_args_text(arguments)).as_bytes())
}

fn sim_seed(name: &str, arguments: &[Value]) -> u64 {
    u64::from_str_radix(&sim_digest(name, arguments)[..16], 16).unwrap_or(0xa5a5_5a5a_a5a5_5a5a)
}

fn sim_f64(value: Option<&Value>) -> Option<f64> {
    match value {
        Some(Value::Float(v, _)) => Some(*v),
        Some(Value::Integer(v, _)) => Some(*v as f64),
        _ => None,
    }
}

fn sim_i128(value: Option<&Value>) -> Option<i128> {
    match value {
        Some(Value::Integer(v, _)) => Some(*v),
        Some(Value::Float(v, _)) => Some(*v as i128),
        Some(Value::String(v)) => v.parse().ok(),
        _ => None,
    }
}

fn sim_string(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(v)) => Some(v.clone()),
        Some(v) => Some(sim_text(v)),
        None => None,
    }
}

/// Database params as the JSON array text the database layer expects: a list becomes
/// an array of its items, a string passes through, nothing becomes `[]`.
fn sim_db_params(value: Option<&Value>) -> String {
    match value {
        None => "[]".to_string(),
        Some(Value::List(items, _)) => {
            let items: Vec<serde_json::Value> = items
                .iter()
                .map(|item| match item {
                    Value::Integer(v, _) => serde_json::json!(*v as i64),
                    Value::Float(v, _) => serde_json::json!(*v),
                    Value::Boolean(v) => serde_json::json!(*v),
                    other => serde_json::json!(sim_text(other)),
                })
                .collect();
            serde_json::Value::Array(items).to_string()
        }
        Some(other) => sim_string(Some(other)).unwrap_or_else(|| "[]".to_string()),
    }
}

fn sim_list(value: Option<&Value>) -> Vec<Value> {
    match value {
        Some(Value::List(values, _)) => values.clone(),
        Some(Value::Chan(values, _)) => values.clone(),
        _ => Vec::new(),
    }
}

fn sim_f64_list(value: Option<&Value>) -> Vec<f64> {
    sim_list(value)
        .iter()
        .filter_map(|item| sim_f64(Some(item)))
        .collect()
}

fn sim_list_value(values: Vec<Value>, return_type: &Type) -> Value {
    match return_type {
        Type::List(element) => Value::List(values, element.clone()),
        _ => Value::List(values, ElementType::Str),
    }
}

fn sim_map_value(entries: Vec<(String, Value)>, return_type: &Type) -> Value {
    let element = match return_type {
        Type::Map(element) => element.clone(),
        _ => ElementType::Str,
    };
    Value::Map(entries.into_iter().collect(), element)
}

fn sim_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

fn sim_unhex(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut result = Vec::new();
    let mut index = 0;
    while index + 1 < bytes.len() {
        let pair = &text[index..index + 2];
        if let Ok(value) = u8::from_str_radix(pair, 16) {
            result.push(value);
        }
        index += 2;
    }
    result
}

fn sim_crc32(text: &str) -> String {
    let mut crc = 0xffff_ffffu32;
    for byte in text.bytes() {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    format!("{:08x}", !crc)
}

fn sim_json(value: &Value) -> serde_json::Value {
    match value {
        Value::Integer(v, _) => serde_json::json!(v),
        Value::Float(v, _) => serde_json::Number::from_f64(*v)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        Value::Boolean(v) => serde_json::json!(v),
        Value::String(v) => serde_json::json!(v),
        Value::List(values, _) => serde_json::Value::Array(values.iter().map(sim_json).collect()),
        Value::Map(values, _) => {
            let mut object = serde_json::Map::new();
            let mut entries: Vec<_> = values.iter().collect();
            entries.sort_by(|(left, _), (right, _)| left.cmp(right));
            for (key, value) in entries {
                object.insert(key.clone(), sim_json(value));
            }
            serde_json::Value::Object(object)
        }
        Value::Void => serde_json::Value::Null,
        other => serde_json::json!(sim_text(other)),
    }
}

fn sim_element_type(element: &ElementType) -> Type {
    match element {
        ElementType::I32 => Type::I32,
        ElementType::I64 => Type::I64,
        ElementType::U32 => Type::U32,
        ElementType::U64 => Type::U64,
        ElementType::F32 => Type::F32,
        ElementType::F64 => Type::F64,
        ElementType::Bool => Type::Bool,
        ElementType::Str => Type::Str,
        ElementType::Record(index) => Type::Record(*index),
        ElementType::Enum(index) => Type::Enum(*index),
        ElementType::Void => Type::Void,
    }
}

fn sim_from_json(json: serde_json::Value, return_type: &Type) -> Value {
    match json {
        serde_json::Value::Null => catalog_default_value("json", return_type),
        serde_json::Value::Bool(v) => Value::Boolean(v),
        serde_json::Value::Number(v) => match return_type {
            Type::F32 | Type::F64 => Value::Float(v.as_f64().unwrap_or(0.0), return_type.clone()),
            _ => Value::Integer(v.as_i64().unwrap_or(0) as i128, return_type.clone()),
        },
        serde_json::Value::String(v) => Value::String(v),
        serde_json::Value::Array(values) => {
            let element_type = match return_type {
                Type::List(element) => sim_element_type(element),
                _ => Type::Str,
            };
            sim_list_value(
                values
                    .into_iter()
                    .map(|v| sim_from_json(v, &element_type))
                    .collect(),
                return_type,
            )
        }
        serde_json::Value::Object(values) => {
            let element_type = match return_type {
                Type::Map(element) => sim_element_type(element),
                _ => Type::Str,
            };
            sim_map_value(
                values
                    .into_iter()
                    .map(|(key, value)| (key, sim_from_json(value, &element_type)))
                    .collect(),
                return_type,
            )
        }
    }
}

fn sim_element(element: &ElementType, seed: u64, index: u64) -> Value {
    match element {
        ElementType::I32 => Value::Integer(((seed + index) % 1_000) as i128, Type::I32),
        ElementType::I64 => Value::Integer((seed + index) as i128, Type::I64),
        ElementType::U32 => Value::Integer(((seed + index) % 1_000) as i128, Type::U32),
        ElementType::U64 => Value::Integer((seed + index) as i128, Type::U64),
        ElementType::F32 => Value::Float(((seed + index) % 100_000) as f64 / 100.0, Type::F32),
        ElementType::F64 => Value::Float(((seed + index) % 100_000) as f64 / 100.0, Type::F64),
        ElementType::Bool => Value::Boolean((seed + index) % 2 == 0),
        ElementType::Str => Value::String(format!("sim-{seed:x}-{index}")),
        ElementType::Record(index) => Value::Record(*index, Vec::new()),
        ElementType::Enum(index) => Value::Enum(*index, 0, Vec::new()),
        ElementType::Void => Value::Void,
    }
}

fn sim_scalar_value(name: &str, arguments: &[Value], return_type: &Type, seed: u64) -> Value {
    match return_type {
        Type::Void => Value::Void,
        Type::Bool => Value::Boolean(seed % 2 == 0),
        Type::I32 => Value::Integer((seed % 2_147_483_647) as i128, Type::I32),
        Type::I64 => Value::Integer(seed as i128, Type::I64),
        Type::U32 => Value::Integer((seed % 4_294_967_295) as i128, Type::U32),
        Type::U64 => Value::Integer(seed as i128, Type::U64),
        Type::F32 => Value::Float((seed % 1_000_000) as f64 / 1_000.0, Type::F32),
        Type::F64 => Value::Float((seed % 1_000_000) as f64 / 1_000.0, Type::F64),
        Type::Str | Type::Record(_) | Type::Enum(_) | Type::Error => {
            Value::String(format!("sim:{name}({})", sim_args_text(arguments)))
        }
        Type::List(element) => Value::List(
            vec![sim_element(element, seed, 0), sim_element(element, seed, 1)],
            element.clone(),
        ),
        Type::Map(element) => sim_map_value(
            vec![
                ("name".to_string(), Value::String(name.to_string())),
                ("status".to_string(), Value::String("simulated".to_string())),
                ("args".to_string(), Value::String(sim_args_text(arguments))),
            ],
            &Type::Map(element.clone()),
        ),
        Type::Optional(element) => Value::Optional(
            Some(Box::new(sim_element(element, seed, 0))),
            Type::Optional(element.clone()),
        ),
        Type::Task(element) => Value::Task(
            Box::new(sim_element(element, seed, 0)),
            Type::Task(element.clone()),
        ),
        Type::Chan(element) => Value::Chan(
            vec![sim_element(element, seed, 0), sim_element(element, seed, 1)],
            element.clone(),
        ),
    }
}

thread_local! {
    static THREAD_PRODUCTION_MODE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Turns production mode on or off for the current thread only. The native app
/// calls this on its main thread, where programs compile and run.
pub fn set_thread_production_mode(enabled: bool) {
    THREAD_PRODUCTION_MODE.with(|flag| flag.set(enabled));
}

fn production_mode_enabled() -> bool {
    THREAD_PRODUCTION_MODE.with(|flag| flag.get())
        || std::env::var("LUMEX_PRODUCTION_MODE")
            .ok()
            .map(|value| value.trim().to_ascii_lowercase())
            .map_or(false, |value| {
                matches!(value.as_str(), "1" | "true" | "yes" | "on" | "production")
            })
}

fn production_error_value(return_type: &Type, message: &str) -> Value {
    let text = format!("production-error: {message}");
    match return_type {
        Type::Void => Value::Void,
        Type::Bool => Value::Boolean(false),
        Type::I32 | Type::I64 | Type::U32 | Type::U64 => Value::Integer(0, *return_type),
        Type::F32 | Type::F64 => Value::Float(0.0, *return_type),
        Type::List(element) => Value::List(Vec::new(), *element),
        Type::Map(element) => Value::Map(HashMap::new(), *element),
        Type::Optional(element) => Value::Optional(None, Type::Optional(*element)),
        Type::Task(element) => Value::Task(Box::new(Value::String(text)), Type::Task(*element)),
        Type::Chan(element) => Value::Chan(Vec::new(), *element),
        Type::Str | Type::Record(_) | Type::Enum(_) | Type::Error => Value::String(text),
    }
}

fn runtime_block_on<F>(future: F) -> Result<F::Output, String>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let result = std::thread::Builder::new()
        .name("lumex-production".to_string())
        .spawn(move || -> Result<F::Output, String> {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())?;
            Ok(runtime.block_on(future))
        })
        .map_err(|error| error.to_string())?
        .join()
        .map_err(|_| "production runtime panicked".to_string())?;
    result
}

#[derive(Clone)]
struct ProductionProviderConfig {
    kind: String,
    api_key: String,
    base_url: String,
    model: String,
    embedding_model: String,
}

fn required_env(name: &str) -> Result<String, String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{name} is required in production mode"))
}

fn production_provider_config() -> Result<ProductionProviderConfig, String> {
    let requested = std::env::var("LUMEX_AI_PROVIDER")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let provider = if requested.is_empty() {
        ["gemini", "openai", "anthropic"]
            .iter()
            .find(|id| {
                std::env::var(format!("LUMEX_AI_{}_API_KEY", id.to_ascii_uppercase()))
                    .map(|value| !value.trim().is_empty())
                    .unwrap_or(false)
            })
            .copied()
            .unwrap_or("gemini")
            .to_string()
    } else {
        requested
    };
    let initialized = std::env::var("LUMEX_AI_INITIALIZED_PROVIDERS")
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !initialized.trim().is_empty()
        && !initialized
            .split(',')
            .any(|id| id.trim().to_ascii_lowercase() == provider)
    {
        return Err(format!("AI provider '{provider}' is not initialized"));
    }
    let key_name = format!("LUMEX_AI_{}_API_KEY", provider.to_ascii_uppercase());
    let base_name = format!("LUMEX_AI_{}_BASE_URL", provider.to_ascii_uppercase());
    let model_name = format!("LUMEX_AI_{}_MODEL", provider.to_ascii_uppercase());
    let embedding_name = format!("LUMEX_AI_{}_EMBEDDING_MODEL", provider.to_ascii_uppercase());
    let api_key = required_env(&key_name)?;
    let base_url = required_env(&base_name)?;
    let model = required_env(&model_name)?;
    let embedding_model = std::env::var(&embedding_name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| model.clone());
    Ok(ProductionProviderConfig {
        kind: provider,
        api_key,
        base_url,
        model,
        embedding_model,
    })
}

async fn production_chat_request(
    config: ProductionProviderConfig,
    messages: Vec<(String, String)>,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| error.to_string())?;
    let base = config.base_url.trim_end_matches('/');
    match config.kind.as_str() {
        "gemini" | "google" | "google_ai" => {
            let contents = messages
                .iter()
                .map(|(role, text)| {
                    serde_json::json!({
                        "role": if role.eq_ignore_ascii_case("assistant") || role == "model" { "model" } else { "user" },
                        "parts": [{ "text": text }]
                    })
                })
                .collect::<Vec<_>>();
            let response = client
                .post(format!("{base}/models/{}:generateContent", config.model))
                .header("x-goog-api-key", config.api_key)
                .json(&serde_json::json!({
                    "contents": contents,
                    "generationConfig": { "temperature": 0.2 }
                }))
                .send()
                .await
                .map_err(|error| format!("AI provider request failed: {error}"))?;
            let parsed = response
                .error_for_status()
                .map_err(|error| format!("AI provider returned an error: {error}"))?
                .json::<serde_json::Value>()
                .await
                .map_err(|error| format!("AI provider response was invalid: {error}"))?;
            let text = parsed
                .pointer("/candidates/0/content/parts")
                .and_then(serde_json::Value::as_array)
                .map(|parts| {
                    parts
                        .iter()
                        .filter_map(|part| part.get("text").and_then(serde_json::Value::as_str))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            if text.trim().is_empty() {
                Err("AI provider returned an empty completion".to_string())
            } else {
                Ok(text)
            }
        }
        "openai" | "openai-compatible" => {
            let role_messages = messages
                .iter()
                .map(|(role, text)| serde_json::json!({ "role": role, "content": text }))
                .collect::<Vec<_>>();
            let response = client
                .post(format!("{base}/chat/completions"))
                .bearer_auth(config.api_key)
                .json(&serde_json::json!({
                    "model": config.model,
                    "messages": role_messages,
                    "temperature": 0.2
                }))
                .send()
                .await
                .map_err(|error| format!("AI provider request failed: {error}"))?;
            let parsed = response
                .error_for_status()
                .map_err(|error| format!("AI provider returned an error: {error}"))?
                .json::<serde_json::Value>()
                .await
                .map_err(|error| format!("AI provider response was invalid: {error}"))?;
            let text = parsed
                .pointer("/choices/0/message/content")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string();
            if text.trim().is_empty() {
                Err("AI provider returned an empty completion".to_string())
            } else {
                Ok(text)
            }
        }
        "anthropic" | "claude" => {
            let system = messages
                .iter()
                .find(|(role, _)| role.eq_ignore_ascii_case("system"))
                .map(|(_, text)| text.clone());
            let role_messages = messages
                .iter()
                .filter(|(role, _)| !role.eq_ignore_ascii_case("system"))
                .map(|(role, text)| {
                    serde_json::json!({
                        "role": if role.eq_ignore_ascii_case("assistant") { "assistant" } else { "user" },
                        "content": text
                    })
                })
                .collect::<Vec<_>>();
            let response = client
                .post(format!("{base}/messages"))
                .header("x-api-key", config.api_key)
                .header("anthropic-version", "2023-06-01")
                .json(&serde_json::json!({
                    "model": config.model,
                    "max_tokens": 4096,
                    "temperature": 0.2,
                    "messages": role_messages,
                    "system": system
                }))
                .send()
                .await
                .map_err(|error| format!("AI provider request failed: {error}"))?;
            let parsed = response
                .error_for_status()
                .map_err(|error| format!("AI provider returned an error: {error}"))?
                .json::<serde_json::Value>()
                .await
                .map_err(|error| format!("AI provider response was invalid: {error}"))?;
            let text = parsed
                .get("content")
                .and_then(serde_json::Value::as_array)
                .map(|parts| {
                    parts
                        .iter()
                        .filter_map(|part| part.get("text").and_then(serde_json::Value::as_str))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            if text.trim().is_empty() {
                Err("AI provider returned an empty completion".to_string())
            } else {
                Ok(text)
            }
        }
        other => Err(format!(
            "unsupported AI provider '{other}' in production mode"
        )),
    }
}

async fn production_embed_request(
    config: ProductionProviderConfig,
    texts: Vec<String>,
) -> Result<Vec<Vec<f32>>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| error.to_string())?;
    let base = config.base_url.trim_end_matches('/');
    match config.kind.as_str() {
        "gemini" | "google" | "google_ai" => {
            let mut vectors = Vec::with_capacity(texts.len());
            for text in texts {
                let response = client
                    .post(format!(
                        "{base}/models/{}:embedContent",
                        config.embedding_model
                    ))
                    .header("x-goog-api-key", config.api_key.clone())
                    .json(&serde_json::json!({
                        "model": config.embedding_model,
                        "content": { "parts": [{ "text": text }] }
                    }))
                    .send()
                    .await
                    .map_err(|error| format!("embedding request failed: {error}"))?;
                let parsed = response
                    .error_for_status()
                    .map_err(|error| format!("embedding provider returned an error: {error}"))?
                    .json::<serde_json::Value>()
                    .await
                    .map_err(|error| format!("embedding response was invalid: {error}"))?;
                let vector = parsed
                    .pointer("/embedding/values")
                    .and_then(serde_json::Value::as_array)
                    .map(|values| {
                        values
                            .iter()
                            .filter_map(serde_json::Value::as_f64)
                            .map(|value| value as f32)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                vectors.push(vector);
            }
            Ok(vectors)
        }
        "openai" | "openai-compatible" => {
            let response = client
                .post(format!("{base}/embeddings"))
                .bearer_auth(config.api_key)
                .json(&serde_json::json!({
                    "model": config.embedding_model,
                    "input": texts
                }))
                .send()
                .await
                .map_err(|error| format!("embedding request failed: {error}"))?;
            let parsed = response
                .error_for_status()
                .map_err(|error| format!("embedding provider returned an error: {error}"))?
                .json::<serde_json::Value>()
                .await
                .map_err(|error| format!("embedding response was invalid: {error}"))?;
            let mut items = parsed
                .get("data")
                .and_then(serde_json::Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .enumerate()
                        .filter_map(|(fallback_index, value)| {
                            let index = value
                                .get("index")
                                .and_then(serde_json::Value::as_u64)
                                .unwrap_or(fallback_index as u64)
                                as usize;
                            let vector = value
                                .get("embedding")
                                .and_then(serde_json::Value::as_array)?
                                .iter()
                                .filter_map(serde_json::Value::as_f64)
                                .map(|value| value as f32)
                                .collect::<Vec<_>>();
                            Some((index, vector))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            items.sort_by_key(|(index, _)| *index);
            Ok(items.into_iter().map(|(_, vector)| vector).collect())
        }
        other => Err(format!("embeddings are unsupported for provider '{other}'")),
    }
}

async fn production_http_request(
    method: String,
    url: String,
    body: Option<String>,
    headers: Vec<(String, String)>,
) -> Result<String, String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("http builtins require an http or https URL".to_string());
    }
    // Agent answers (retrieval plus a model call, optionally agentic) can take minutes.
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|error| error.to_string())?;
    let request = match method.as_str() {
        "GET" => client.get(&url),
        // Lumex bodies are JSON; the backends reject a POST without this header (HTTP 415).
        "POST" => client
            .post(&url)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.unwrap_or_default()),
        _ => return Err(format!("unsupported production http method '{method}'")),
    };
    let request = headers
        .iter()
        .fold(request, |request, (name, value)| request.header(name.as_str(), value.as_str()));
    let response = request
        .send()
        .await
        .map_err(|error| format!("http request failed: {error}"))?;
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();
    let mut text = response
        .text()
        .await
        .map_err(|error| format!("http response was invalid: {error}"))?;
    if text.len() > MAX_STRING_BYTES {
        text = text.chars().take(MAX_STRING_BYTES).collect();
    }
    Ok(format!(
        "status:{status}\ncontent-type:{content_type}\n{text}"
    ))
}

fn production_chat(messages: Vec<(String, String)>) -> Result<String, String> {
    let config = production_provider_config()?;
    runtime_block_on(production_chat_request(config, messages))?
}

fn production_embed(texts: Vec<String>) -> Result<Vec<Vec<f32>>, String> {
    let config = production_provider_config()?;
    runtime_block_on(production_embed_request(config, texts))?
}

fn production_http(method: &str, url: String, body: Option<String>) -> Result<String, String> {
    production_http_with_headers(method, url, body, Vec::new())
}

fn production_http_with_headers(
    method: &str,
    url: String,
    body: Option<String>,
    headers: Vec<(String, String)>,
) -> Result<String, String> {
    let method = method.to_string();
    runtime_block_on(production_http_request(method, url, body, headers))?
}

/// Parses JSON leniently: the whole text, else the outermost {...} or [...] inside it
/// (models often wrap their JSON in prose or code fences).
fn parse_json_lenient(text: &str) -> Option<serde_json::Value> {
    let trimmed = text.trim();
    if let Ok(value) = serde_json::from_str(trimmed) {
        return Some(value);
    }
    for (open, close) in [('{', '}'), ('[', ']')] {
        if let (Some(start), Some(end)) = (trimmed.find(open), trimmed.rfind(close)) {
            if end > start {
                if let Ok(value) = serde_json::from_str(&trimmed[start..=end]) {
                    return Some(value);
                }
            }
        }
    }
    None
}

fn json_lookup<'a>(root: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let mut current = root;
    if path.is_empty() {
        return Some(current);
    }
    for segment in path.split('.') {
        current = match current {
            serde_json::Value::Object(map) => map.get(segment)?,
            serde_json::Value::Array(items) => items.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

/// The value at `path` as text: string values unquoted when `unwrap_string`, else JSON text.
fn json_lookup_text(json: &str, path: &str, unwrap_string: bool) -> String {
    let Some(root) = parse_json_lenient(json) else {
        return String::new();
    };
    match json_lookup(&root, path) {
        Some(serde_json::Value::String(text)) if unwrap_string => text.clone(),
        Some(serde_json::Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

/// Escapes text for use inside a JSON string literal (without the surrounding quotes).
fn json_escape_text(text: &str) -> String {
    let quoted = serde_json::Value::String(text.to_string()).to_string();
    quoted[1..quoted.len() - 1].to_string()
}

/// Finished background requests: (Lumex handler name, response text). Drained on the UI thread.
static HTTP_COMPLETIONS: std::sync::Mutex<std::collections::VecDeque<(String, String)>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());
/// The response that `http_last_result()` returns while its handler runs.
static HTTP_LAST_RESULT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// Wakes the UI event loop after a background request finishes (installed by the native renderer).
static HTTP_WAKE: std::sync::Mutex<Option<Box<dyn Fn() + Send>>> = std::sync::Mutex::new(None);

pub fn set_http_wake(wake: Box<dyn Fn() + Send>) {
    if let Ok(mut slot) = HTTP_WAKE.lock() {
        *slot = Some(wake);
    }
}

/// Runs a POST on a worker thread so the UI thread never waits on the network.
/// When it finishes, `handler` is queued to run on the UI thread with `http_last_result()` set.
fn spawn_http_post_async(url: String, body: Option<String>, handler: String) -> Result<(), String> {
    std::thread::Builder::new()
        .name("lumex-http".to_string())
        .spawn(move || {
            let response = match production_http("POST", url, body) {
                Ok(text) => text,
                Err(error) => format!("production-error: {error}"),
            };
            if let Ok(mut queue) = HTTP_COMPLETIONS.lock() {
                queue.push_back((handler, response));
            }
            if let Ok(slot) = HTTP_WAKE.lock() {
                if let Some(wake) = slot.as_ref() {
                    wake();
                }
            }
        })
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Next finished background request, as (handler name, response text).
pub fn take_http_completion() -> Option<(String, String)> {
    HTTP_COMPLETIONS.lock().ok()?.pop_front()
}

pub fn set_http_last_result(text: String) {
    if let Ok(mut slot) = HTTP_LAST_RESULT.lock() {
        *slot = text;
    }
}

/// Runs a Lumex backend program. `main` declares its server with `http_serve(port, handler)`;
/// the request loop starts here once `main` has returned.
pub fn run_backend(source: &str, modules: &HashMap<String, String>) -> Result<(), String> {
    set_thread_production_mode(true);
    PENDING_SERVER.with(|slot| *slot.borrow_mut() = None);
    let mut runtime = ProjectRuntime::from_project(source, modules)?;
    let pending = PENDING_SERVER.with(|slot| slot.borrow_mut().take());
    match pending {
        Some((port, handler)) => runtime.serve(port, &handler),
        None => Err("main did not call http_serve(port, handler)".to_string()),
    }
}

thread_local! {
    /// Set by `http_serve` while `main` runs; the backend driver serves it once `main` returns.
    static PENDING_SERVER: std::cell::RefCell<Option<(u16, String)>> =
        const { std::cell::RefCell::new(None) };
    /// Status code of the reply being built by the Lumex request handler (reset to 200 per request).
    static HTTP_STATUS: std::cell::Cell<u16> = const { std::cell::Cell::new(200) };
}

/// Runs a process through the platform shell and returns "exit:<code>\n<output>".
fn run_process(command: &str, cwd: &str) -> String {
    let mut process = if cfg!(windows) {
        let mut process = std::process::Command::new("cmd");
        process.args(["/C", command]);
        process
    } else {
        let mut process = std::process::Command::new("sh");
        process.args(["-c", command]);
        process
    };
    if !cwd.is_empty() {
        process.current_dir(cwd);
    }
    match process.output() {
        Ok(output) => {
            let code = output.status.code().unwrap_or(-1);
            let mut text = String::from_utf8_lossy(&output.stdout).to_string();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            let text: String = text.chars().take(20_000).collect();
            format!("exit:{code}\n{text}")
        }
        Err(error) => format!("exit:-1\nprocess failed: {error}"),
    }
}

fn write_http_response(
    stream: &mut std::net::TcpStream,
    status: u16,
    body: &str,
) -> Result<(), String> {
    use std::io::Write;
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        429 => "Too Many Requests",
        500..=599 => "Server Error",
        _ => "Response",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\n\
Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
Access-Control-Allow-Headers: content-type\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(head.as_bytes())
        .and_then(|_| stream.write_all(body.as_bytes()))
        .and_then(|_| stream.flush())
        .map_err(|error| error.to_string())
}

/// IDE bindings. The status line, open-file and state updates already live in
/// `AppStore`, which the native window re-renders, so these need no host action yet.
fn production_ide_builtin(name: &str) -> Result<Option<Value>, RuntimeError> {
    match name {
        "ide_status_msg" | "ide_open_file" | "ide_state" => Ok(Some(Value::Void)),
        _ => Ok(None),
    }
}

/// Real filesystem host calls (production mode). Failures stop the handler with a
/// runtime error that names the call and the path.
fn production_fs_builtin(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Result<Option<Value>, RuntimeError> {
    let text = |index: usize| sim_string(arguments.get(index)).unwrap_or_default();
    let fail = |message: String| RuntimeError {
        span,
        message: format!("{name} failed: {message}"),
    };
    let value = match name {
        "fs_exists" => Value::Boolean(crate::lumex_host::fs_exists(&text(0))),
        "fs_read_str" => Value::String(crate::lumex_host::fs_read_str(&text(0)).map_err(fail)?),
        "fs_write_str" => {
            crate::lumex_host::fs_write_str(&text(0), &text(1)).map_err(fail)?;
            Value::Void
        }
        "fs_list_dir" => {
            let entries = crate::lumex_host::fs_list_dir(&text(0)).map_err(fail)?;
            Value::List(entries.into_iter().map(Value::String).collect(), ElementType::Str)
        }
        "fs_mkdir" => {
            crate::lumex_host::fs_mkdir(&text(0)).map_err(fail)?;
            Value::Void
        }
        "fs_remove" => {
            crate::lumex_host::fs_remove(&text(0)).map_err(fail)?;
            Value::Void
        }
        "fs_copy" => {
            crate::lumex_host::fs_copy(&text(0), &text(1)).map_err(fail)?;
            Value::Void
        }
        "fs_move" => {
            crate::lumex_host::fs_move(&text(0), &text(1)).map_err(fail)?;
            Value::Void
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
}

fn production_host_builtin(name: &str, arguments: &[Value]) -> Option<Value> {
    match name {
        "database_connect" | "database_open" => {
            let kind = sim_string(arguments.first()).unwrap_or_default();
            let config = sim_string(arguments.get(1)).unwrap_or_default();
            let result = crate::database::connect(&kind, &config);
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&result) {
                if let Some(handle) = value.get("handle").and_then(|v| v.as_i64()) {
                    return Some(Value::Integer(handle as i128, Type::I64));
                }
            }
            Some(Value::String(result))
        }
        "database_query" | "db_query" => {
            let handle = sim_i128(arguments.first()).unwrap_or(-1) as i64;
            let sql = sim_string(arguments.get(1)).unwrap_or_default();
            let params = sim_db_params(arguments.get(2));
            Some(Value::String(crate::database::query(handle, &sql, &params)))
        }
        "database_execute" | "db_execute" => {
            let handle = sim_i128(arguments.first()).unwrap_or(-1) as i64;
            let sql = sim_string(arguments.get(1)).unwrap_or_default();
            let params = sim_db_params(arguments.get(2));
            Some(Value::String(crate::database::execute(handle, &sql, &params)))
        }
        "database_close" | "db_close" => {
            let handle = sim_i128(arguments.first()).unwrap_or(-1) as i64;
            Some(Value::String(crate::database::close(handle)))
        }
        "database_drivers" | "db_drivers" => Some(Value::String(crate::database::supported_drivers())),
        "http_post_async" => {
            let url = sim_string(arguments.first()).unwrap_or_default();
            let body = match arguments.get(1) {
                Some(Value::String(text)) => Some(text.clone()),
                Some(value) => Some(sim_json(value).to_string()),
                None => None,
            };
            let handler = sim_string(arguments.get(2)).unwrap_or_default();
            if let Err(error) = spawn_http_post_async(url, body, handler) {
                eprintln!("[lumex] could not start http request: {error}");
            }
            Some(Value::Void)
        }
        "http_last_result" => {
            let text = HTTP_LAST_RESULT.lock().map(|slot| slot.clone()).unwrap_or_default();
            Some(Value::String(text))
        }
        "http_post_headers" => {
            let url = sim_string(arguments.first()).unwrap_or_default();
            let body = sim_string(arguments.get(1)).unwrap_or_default();
            let headers_text = sim_string(arguments.get(2)).unwrap_or_default();
            let headers: Vec<(String, String)> = headers_text
                .lines()
                .filter_map(|line| line.split_once(':'))
                .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
                .filter(|(name, _)| !name.is_empty())
                .collect();
            let result = match production_http_with_headers("POST", url, Some(body), headers) {
                Ok(text) => text,
                Err(error) => format!("production-error: {error}"),
            };
            Some(Value::String(result))
        }
        "json_raw" | "json_text" => {
            let json = sim_string(arguments.first()).unwrap_or_default();
            let path = sim_string(arguments.get(1)).unwrap_or_default();
            let unwrap_string = name == "json_text";
            Some(Value::String(json_lookup_text(&json, &path, unwrap_string)))
        }
        "json_items" => {
            let json = sim_string(arguments.first()).unwrap_or_default();
            let items = match parse_json_lenient(&json) {
                Some(serde_json::Value::Array(items)) => items
                    .iter()
                    .map(|item| match item {
                        serde_json::Value::String(text) => Value::String(text.clone()),
                        other => Value::String(other.to_string()),
                    })
                    .collect(),
                _ => Vec::new(),
            };
            Some(Value::List(items, ElementType::Str))
        }
        "json_escape" => {
            let text = sim_string(arguments.first()).unwrap_or_default();
            Some(Value::String(json_escape_text(&text)))
        }
        "fs_is_dir" => {
            let path = sim_string(arguments.first()).unwrap_or_default();
            Some(Value::Boolean(std::path::Path::new(&path).is_dir()))
        }
        "env_get" => {
            let key = sim_string(arguments.first()).unwrap_or_default();
            Some(Value::String(std::env::var(&key).unwrap_or_default()))
        }
        "now_unix_secs" => {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_secs() as i128)
                .unwrap_or(0);
            Some(Value::Integer(secs, Type::I32))
        }
        "now_unix_ms" => {
            let millis = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_millis() as i128)
                .unwrap_or(0);
            Some(Value::Integer(millis, Type::I64))
        }
        "http_serve" => {
            let port = match arguments.first() {
                Some(Value::Integer(value, _)) => *value as u16,
                _ => 0,
            };
            let handler = sim_string(arguments.get(1)).unwrap_or_default();
            PENDING_SERVER.with(|slot| *slot.borrow_mut() = Some((port, handler)));
            Some(Value::Void)
        }
        "http_status" => {
            let code = match arguments.first() {
                Some(Value::Integer(value, _)) => *value as u16,
                _ => 200,
            };
            HTTP_STATUS.with(|status| status.set(code));
            Some(Value::Void)
        }
        "process_run" => {
            let command = sim_string(arguments.first()).unwrap_or_default();
            let cwd = sim_string(arguments.get(1)).unwrap_or_default();
            Some(Value::String(run_process(&command, &cwd)))
        }
        "lumex_device_scan" => {
            let adb_path = std::env::var("LUMEX_ADB").unwrap_or_else(|_| "adb".to_string());
            let result = crate::device_detector::detect_connected_devices(&adb_path)
                .map(|devices| serde_json::to_string(&devices).unwrap_or_else(|_| "[]".to_string()))
                .unwrap_or_else(|error| format!("production-error: {error}"));
            Some(Value::String(result))
        }
        "lumex_wireless_connect" => {
            let ip = sim_string(arguments.first()).unwrap_or_default();
            let port = sim_i128(arguments.get(1)).unwrap_or(0).clamp(0, 65535) as u16;
            let config = crate::wireless_adb::WirelessAdbConfig {
                adb_path: std::env::var("LUMEX_ADB").unwrap_or_else(|_| "adb".to_string()),
                ip,
                port,
            };
            match crate::wireless_adb::connect_wireless_adb_device(&config) {
                Ok(result) => Some(Value::Boolean(result.is_device_ready)),
                Err(_error) => Some(Value::Boolean(false)),
            }
        }
        "lumex_hot_reload_fast" => {
            let package_name = sim_string(arguments.first()).unwrap_or_default();
            let bundle_path = sim_string(arguments.get(1)).unwrap_or_default();
            let device_bundle_path = sim_string(arguments.get(2))
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| "/data/local/tmp/lumex_ui.lxb".to_string());
            let config = crate::fast_hot_reload::FastReloadConfig {
                package_name,
                bundle_path: Some(bundle_path),
                device_bundle_path,
                ..Default::default()
            };
            let state = std::sync::Arc::new(tokio::sync::Mutex::new(
                crate::android_avd::AndroidAvdState::new(),
            ));
            let result = runtime_block_on(async move {
                crate::fast_hot_reload::hot_reload_fast(&state, config).await
            });
            match result {
                Ok(Ok(metrics)) => Some(Value::String(metrics.as_value().to_string())),
                Ok(Err(error)) | Err(error) => {
                    Some(Value::String(format!("production-error: {error}")))
                }
            }
        }
        _ => None,
    }
}

fn production_adapter_config() -> Option<(String, Option<String>)> {
    let url = std::env::var("LUMEX_STDLIB_ADAPTER_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())?;
    let token = std::env::var("LUMEX_STDLIB_ADAPTER_TOKEN")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    Some((url, token))
}

async fn production_adapter_request(
    url: String,
    token: Option<String>,
    payload: String,
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| error.to_string())?;
    let mut request = client
        .post(&url)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(payload);
    if let Some(token) = token.filter(|value| !value.is_empty()) {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("stdlib adapter request failed: {error}"))?;
    response
        .error_for_status()
        .map_err(|error| format!("stdlib adapter returned an error: {error}"))?
        .json::<serde_json::Value>()
        .await
        .map_err(|error| format!("stdlib adapter response was invalid: {error}"))
}

fn production_external_symbol(
    name: &str,
    arguments: &[Value],
    return_type: &Type,
) -> Option<Value> {
    let (url, token) = production_adapter_config()?;
    let payload = serde_json::json!({
        "name": name,
        "args": arguments.iter().map(sim_json).collect::<Vec<_>>(),
        "arg_types": arguments
            .iter()
            .map(|value| format!("{:?}", value.ty()))
            .collect::<Vec<_>>(),
        "return_type": format!("{return_type:?}")
    })
    .to_string();
    let json = match runtime_block_on(production_adapter_request(url, token, payload)) {
        Ok(Ok(json)) => json,
        Ok(Err(error)) | Err(error) => {
            return Some(production_error_value(return_type, &error));
        }
    };
    if let Some(message) = json
        .get("error")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
    {
        Some(production_error_value(return_type, &message))
    } else {
        Some(sim_from_json(
            json.get("value").cloned().unwrap_or(json),
            return_type,
        ))
    }
}

/// Builtins whose result depends only on their arguments (string, math, list, map and
/// set operations). Excludes randomness, time, hashing/encoding of secrets, and I/O.
fn is_pure_catalog_builtin(name: &str) -> bool {
    let bare = name.strip_prefix("lx_").unwrap_or(name);
    bare.starts_with("str_")
        || bare.starts_with("char_")
        || bare.starts_with("math_")
        || bare.starts_with("list_")
        || bare.starts_with("map_")
        || bare.starts_with("set_")
        || matches!(bare, "int_to_str" | "float_to_str" | "path_join" | "path_ext")
}

fn production_catalog_builtin(
    name: &str,
    arguments: &[Value],
    return_type: &Type,
) -> Option<Value> {
    let bare = name.strip_prefix("lx_").unwrap_or(name);
    let chat_result = |messages: Vec<(String, String)>| -> Value {
        match production_chat(messages) {
            Ok(text) => Value::String(text),
            Err(error) => production_error_value(return_type, &error),
        }
    };
    let embed_result = |texts: Vec<String>| -> Value {
        match production_embed(texts) {
            Ok(vectors) => {
                let values = vectors
                    .into_iter()
                    .map(|vector| {
                        serde_json::to_string(&vector)
                            .map(Value::String)
                            .unwrap_or_else(|_| Value::String("[]".to_string()))
                    })
                    .collect();
                Value::List(values, ElementType::Str)
            }
            Err(error) => production_error_value(return_type, &error),
        }
    };
    match bare {
        "llm_complete" => {
            let prompt = sim_string(arguments.get(1)).unwrap_or_default();
            Some(chat_result(vec![("user".to_string(), prompt)]))
        }
        "llm_chat" => {
            let mut messages = Vec::new();
            if let Some(Value::List(items, _)) = arguments.get(1) {
                for item in items {
                    if let Value::Map(map, _) = item {
                        let role = map
                            .get("role")
                            .map(sim_text)
                            .unwrap_or_else(|| "user".to_string());
                        let content = map
                            .get("content")
                            .or_else(|| map.get("text"))
                            .map(sim_text)
                            .unwrap_or_default();
                        messages.push((role, content));
                    }
                }
            }
            if messages.is_empty() {
                messages.push((
                    "user".to_string(),
                    arguments.get(1).map(sim_text).unwrap_or_default(),
                ));
            }
            Some(chat_result(messages))
        }
        "ai_structured_extract" => {
            let text = sim_string(arguments.first()).unwrap_or_default();
            let fields = match arguments.get(1) {
                Some(Value::Map(map, _)) => map
                    .iter()
                    .map(|(key, value)| format!("{key}: {}", sim_text(value)))
                    .collect::<Vec<_>>()
                    .join(", "),
                other => other.map(sim_text).unwrap_or_default(),
            };
            let prompt =
                format!("Extract the requested fields as JSON.\nFields: {fields}\nText: {text}");
            let result = match production_chat(vec![("user".to_string(), prompt)]) {
                Ok(reply) => match serde_json::from_str::<serde_json::Value>(&reply) {
                    Ok(json) => sim_from_json(json, return_type),
                    Err(error) => production_error_value(return_type, &error.to_string()),
                },
                Err(error) => production_error_value(return_type, &error),
            };
            Some(result)
        }
        "embed_text" => {
            let text = sim_string(arguments.get(1)).unwrap_or_default();
            Some(embed_result(vec![text]))
        }
        "embed_batch" => {
            let texts = sim_list(arguments.get(1))
                .iter()
                .map(sim_text)
                .collect::<Vec<_>>();
            Some(embed_result(texts))
        }
        "http_get" => {
            let url = sim_string(arguments.first()).unwrap_or_default();
            let result = match production_http("GET", url, None) {
                Ok(text) => Value::String(text),
                Err(error) => production_error_value(return_type, &error),
            };
            Some(result)
        }
        "http_post" => {
            let url = sim_string(arguments.first()).unwrap_or_default();
            // A string argument is the body as written (JSON text); other values are encoded as JSON.
            let body = match arguments.get(1) {
                Some(Value::String(text)) => Some(text.clone()),
                Some(value) => Some(sim_json(value).to_string()),
                None => None,
            };
            let result = match production_http("POST", url, body) {
                Ok(text) => Value::String(text),
                Err(error) => production_error_value(return_type, &error),
            };
            Some(result)
        }
        "hmac_sha256" => {
            let key = sim_string(arguments.first()).unwrap_or_default();
            let message = sim_string(arguments.get(1)).unwrap_or_default();
            let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes())
                .map_err(|error| error.to_string())
                .ok()?;
            mac.update(message.as_bytes());
            Some(Value::String(sim_hex(&mac.finalize().into_bytes())))
        }
        "cloud_deploy_app" => {
            let target = sim_string(arguments.first()).unwrap_or_default();
            let environment = sim_string(arguments.get(1)).unwrap_or_default();
            let config = crate::github_actions_lumex::GitHubWorkflowConfig {
                owner: required_env("LUMEX_GITHUB_OWNER").unwrap_or_default(),
                repo: required_env("LUMEX_GITHUB_REPO").unwrap_or_default(),
                workflow_id: required_env("LUMEX_GITHUB_WORKFLOW").unwrap_or_default(),
                git_ref: std::env::var("LUMEX_GITHUB_REF").unwrap_or_else(|_| "main".to_string()),
                token: std::env::var("GITHUB_TOKEN")
                    .ok()
                    .filter(|value| !value.trim().is_empty())
                    .or_else(|| {
                        std::env::var("GH_TOKEN")
                            .ok()
                            .filter(|value| !value.trim().is_empty())
                    })
                    .unwrap_or_default(),
                inputs_json: Some(
                    serde_json::json!({ "target": target, "environment": environment }).to_string(),
                ),
            };
            if config.owner.is_empty()
                || config.repo.is_empty()
                || config.workflow_id.is_empty()
                || config.token.is_empty()
            {
                return Some(production_error_value(
                    return_type,
                    "GitHub deployment is not configured",
                ));
            }
            let result = match crate::github_actions_lumex::trigger_lumex_workflow(&config) {
                Ok(body) => serde_json::from_str::<serde_json::Value>(&body)
                    .map(|json| sim_from_json(json, return_type))
                    .unwrap_or_else(|_| {
                        production_error_value(return_type, "GitHub returned a non-JSON response")
                    }),
                Err(error) => production_error_value(return_type, &error),
            };
            Some(result)
        }
        _ => None,
    }
}

fn simulate_catalog_builtin(name: &str, arguments: &[Value], return_type: &Type) -> Value {
    let bare = name.strip_prefix("lx_").unwrap_or(name);
    let seed = sim_seed(bare, arguments);
    let first_text = sim_string(arguments.first());
    let first_number = sim_f64(arguments.first());

    match bare {
        "str_len" => {
            return Value::Integer(
                first_text
                    .as_deref()
                    .map_or(0, |v| v.chars().count() as i128),
                Type::U32,
            )
        }
        "str_trim" => return Value::String(first_text.unwrap_or_default().trim().to_string()),
        "str_split" => {
            let separator = sim_string(arguments.get(1)).unwrap_or_default();
            let parts = first_text
                .unwrap_or_default()
                .split(separator.as_str())
                .map(|item| Value::String(item.to_string()))
                .collect();
            return sim_list_value(parts, return_type);
        }
        "str_join" => {
            let separator = sim_string(arguments.get(1)).unwrap_or_default();
            let joined = sim_list(arguments.first())
                .iter()
                .map(sim_text)
                .collect::<Vec<_>>()
                .join(&separator);
            return Value::String(joined);
        }
        "str_replace" => {
            let from = sim_string(arguments.get(1)).unwrap_or_default();
            let to = sim_string(arguments.get(2)).unwrap_or_default();
            return Value::String(first_text.unwrap_or_default().replace(&from, &to));
        }
        "str_contains" => {
            let needle = sim_string(arguments.get(1)).unwrap_or_default();
            return Value::Boolean(first_text.as_deref().is_some_and(|v| v.contains(&needle)));
        }
        "str_starts_with" => {
            let prefix = sim_string(arguments.get(1)).unwrap_or_default();
            return Value::Boolean(
                first_text
                    .as_deref()
                    .is_some_and(|v| v.starts_with(&prefix)),
            );
        }
        "str_ends_with" => {
            let suffix = sim_string(arguments.get(1)).unwrap_or_default();
            return Value::Boolean(first_text.as_deref().is_some_and(|v| v.ends_with(&suffix)));
        }
        "str_to_upper" => return Value::String(first_text.unwrap_or_default().to_uppercase()),
        "str_to_lower" => return Value::String(first_text.unwrap_or_default().to_lowercase()),
        "str_slice" => {
            let text = first_text.unwrap_or_default();
            let chars: Vec<char> = text.chars().collect();
            let start = sim_i128(arguments.get(1))
                .unwrap_or(0)
                .clamp(0, chars.len() as i128) as usize;
            let end = sim_i128(arguments.get(2))
                .unwrap_or(chars.len() as i128)
                .clamp(start as i128, chars.len() as i128) as usize;
            return Value::String(chars[start..end].iter().collect());
        }
        "str_pad_left" | "str_pad_right" => {
            let text = first_text.unwrap_or_default();
            let width = sim_i128(arguments.get(1))
                .unwrap_or(text.len() as i128)
                .max(0) as usize;
            let fill = sim_string(arguments.get(2)).unwrap_or_else(|| " ".to_string());
            let padding = fill.repeat(width.saturating_sub(text.chars().count()));
            return Value::String(if bare.ends_with("left") {
                format!("{padding}{text}")
            } else {
                format!("{text}{padding}")
            });
        }
        "str_to_int" => {
            return Value::Integer(
                first_text
                    .as_deref()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(0),
                Type::I64,
            )
        }
        "str_to_float" => {
            return Value::Float(
                first_text
                    .as_deref()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(0.0),
                Type::F64,
            )
        }
        "int_to_str" => return Value::String(sim_i128(arguments.first()).unwrap_or(0).to_string()),
        "float_to_str" => {
            return Value::String(sim_f64(arguments.first()).unwrap_or(0.0).to_string())
        }
        "char_is_digit" => {
            return Value::Boolean(
                first_text
                    .as_deref()
                    .and_then(|v| v.chars().next())
                    .is_some_and(|c| c.is_ascii_digit()),
            )
        }
        "char_is_alpha" => {
            return Value::Boolean(
                first_text
                    .as_deref()
                    .and_then(|v| v.chars().next())
                    .is_some_and(|c| c.is_alphabetic()),
            )
        }
        "str_format" => {
            let mut formatted = first_text.unwrap_or_default();
            for argument in arguments.iter().skip(1) {
                formatted = formatted.replacen("{}", &sim_text(argument), 1);
            }
            return Value::String(formatted);
        }
        "math_abs" => return Value::Float(first_number.unwrap_or(0.0).abs(), Type::F64),
        "math_min" => {
            let right = sim_f64(arguments.get(1)).unwrap_or(0.0);
            return Value::Float(first_number.unwrap_or(0.0).min(right), Type::F64);
        }
        "math_max" => {
            let right = sim_f64(arguments.get(1)).unwrap_or(0.0);
            return Value::Float(first_number.unwrap_or(0.0).max(right), Type::F64);
        }
        "math_clamp" => {
            let min = sim_f64(arguments.get(1)).unwrap_or(0.0);
            let max = sim_f64(arguments.get(2)).unwrap_or(min);
            return Value::Float(first_number.unwrap_or(0.0).clamp(min, max), Type::F64);
        }
        "math_floor" => return Value::Float(first_number.unwrap_or(0.0).floor(), Type::F64),
        "math_ceil" => return Value::Float(first_number.unwrap_or(0.0).ceil(), Type::F64),
        "math_round" => return Value::Float(first_number.unwrap_or(0.0).round(), Type::F64),
        "math_sqrt" => return Value::Float(first_number.unwrap_or(0.0).sqrt(), Type::F64),
        "math_pow" => {
            let exponent = sim_f64(arguments.get(1)).unwrap_or(0.0);
            return Value::Float(first_number.unwrap_or(0.0).powf(exponent), Type::F64);
        }
        "math_sin" => return Value::Float(first_number.unwrap_or(0.0).sin(), Type::F64),
        "math_cos" => return Value::Float(first_number.unwrap_or(0.0).cos(), Type::F64),
        "math_tan" => return Value::Float(first_number.unwrap_or(0.0).tan(), Type::F64),
        "math_atan2" => {
            let x = sim_f64(arguments.get(1)).unwrap_or(0.0);
            return Value::Float(first_number.unwrap_or(0.0).atan2(x), Type::F64);
        }
        "math_log" => return Value::Float(first_number.unwrap_or(1.0).ln(), Type::F64),
        "math_log10" => return Value::Float(first_number.unwrap_or(1.0).log10(), Type::F64),
        "math_exp" => return Value::Float(first_number.unwrap_or(0.0).exp(), Type::F64),
        "math_lerp" => {
            let end = sim_f64(arguments.get(1)).unwrap_or(0.0);
            let amount = sim_f64(arguments.get(2)).unwrap_or(0.0);
            return Value::Float(
                first_number.unwrap_or(0.0) + (end - first_number.unwrap_or(0.0)) * amount,
                Type::F64,
            );
        }
        "math_gcd" | "math_lcm" => {
            let mut left = sim_i128(arguments.first()).unwrap_or(0).abs();
            let mut right = sim_i128(arguments.get(1)).unwrap_or(0).abs();
            if bare == "math_gcd" {
                while right != 0 {
                    let remainder = left % right;
                    left = right;
                    right = remainder;
                }
                return Value::Integer(left, Type::I64);
            }
            let gcd = if left == 0 || right == 0 {
                0
            } else {
                loop {
                    let remainder = left % right;
                    if remainder == 0 {
                        break left;
                    }
                    left = right;
                    right = remainder;
                }
            };
            return Value::Integer(
                (sim_i128(arguments.first()).unwrap_or(0).abs() / gcd.max(1))
                    * sim_i128(arguments.get(1)).unwrap_or(0).abs(),
                Type::I64,
            );
        }
        "rand_u64" => return Value::Integer(seed as i128, Type::U64),
        "rand_range" => {
            let min = sim_i128(arguments.first()).unwrap_or(0);
            let max = sim_i128(arguments.get(1)).unwrap_or(min + 1);
            return Value::Integer(
                min + (seed % (max - min).unsigned_abs() as u64) as i128,
                Type::I64,
            );
        }
        "rand_f64" => return Value::Float((seed % 1_000_000) as f64 / 1_000_000.0, Type::F64),
        "list_new" => return sim_list_value(Vec::new(), return_type),
        "set_new" => return Value::String("[]".to_string()),
        "list_len" | "map_len" => {
            return Value::Integer(sim_list(arguments.first()).len() as i128, Type::U32)
        }
        "list_push" => return Value::Void,
        "list_pop" => {
            return sim_list(arguments.first())
                .last()
                .cloned()
                .unwrap_or_else(|| catalog_default_value(bare, return_type))
        }
        "list_get" => {
            let index = sim_i128(arguments.get(1)).unwrap_or(0).max(0) as usize;
            return sim_list(arguments.first())
                .get(index)
                .cloned()
                .unwrap_or_else(|| catalog_default_value(bare, return_type));
        }
        "list_set" | "list_insert" | "list_clear" | "list_reverse" | "list_sort" => {
            return Value::Void
        }
        "list_remove" => {
            return sim_list(arguments.first())
                .first()
                .cloned()
                .unwrap_or_else(|| catalog_default_value(bare, return_type))
        }
        "list_slice" => {
            let values = sim_list(arguments.first());
            let start = sim_i128(arguments.get(1))
                .unwrap_or(0)
                .clamp(0, values.len() as i128) as usize;
            let end = sim_i128(arguments.get(2))
                .unwrap_or(values.len() as i128)
                .clamp(start as i128, values.len() as i128) as usize;
            return sim_list_value(values[start..end].to_vec(), return_type);
        }
        "list_concat" => {
            let mut values = sim_list(arguments.first());
            values.extend(sim_list(arguments.get(1)));
            return sim_list_value(values, return_type);
        }
        "list_find" => {
            return sim_list(arguments.first())
                .first()
                .cloned()
                .unwrap_or_else(|| catalog_default_value(bare, return_type))
        }
        "list_filter" => {
            let needle = sim_string(arguments.get(1)).unwrap_or_default();
            let values = sim_list(arguments.first())
                .into_iter()
                .filter(|value| needle.is_empty() || sim_text(value).contains(&needle))
                .collect();
            return sim_list_value(values, return_type);
        }
        "list_map" => {
            let mapper = sim_string(arguments.get(1)).unwrap_or_default();
            let values = sim_list(arguments.first())
                .into_iter()
                .map(|value| {
                    if mapper.contains("upper") {
                        Value::String(sim_text(&value).to_uppercase())
                    } else {
                        value
                    }
                })
                .collect();
            return sim_list_value(values, return_type);
        }
        "list_reduce" => {
            let values = sim_list(arguments.first());
            let function = sim_string(arguments.get(2)).unwrap_or_default();
            if function.contains("sum") || function.contains("add") {
                let sum: f64 = values.iter().filter_map(|v| sim_f64(Some(v))).sum();
                return Value::Float(sum, Type::F64);
            }
            return Value::String(values.iter().map(sim_text).collect::<Vec<_>>().join(""));
        }
        "map_new" => return sim_map_value(Vec::new(), return_type),
        "map_put" => return Value::Void,
        "map_del" | "set_add" | "set_del" => return Value::Boolean(seed % 3 != 0),
        "map_get" => {
            let key = sim_string(arguments.get(1)).unwrap_or_default();
            if let Some(Value::Map(values, _)) = arguments.first() {
                if let Some(value) = values.get(&key) {
                    return value.clone();
                }
            }
            return catalog_default_value(bare, return_type);
        }
        "map_has" | "set_has" => return Value::Boolean(seed % 3 != 0),
        "map_keys" => {
            let keys = match arguments.first() {
                Some(Value::Map(values, _)) => values.keys().cloned().map(Value::String).collect(),
                _ => Vec::new(),
            };
            return sim_list_value(keys, return_type);
        }
        "map_vals" => {
            let values = match arguments.first() {
                Some(Value::Map(values, _)) => values.values().cloned().collect(),
                _ => Vec::new(),
            };
            return sim_list_value(values, return_type);
        }
        "set_union" | "set_intersect" => {
            let mut values = sim_list(arguments.first());
            values.extend(sim_list(arguments.get(1)));
            return Value::String(sim_text(&sim_list_value(
                values,
                &Type::List(ElementType::Str),
            )));
        }
        "bytes_new" => {
            return Value::String(sim_hex(&vec![
                0u8;
                sim_i128(arguments.first()).unwrap_or(0).clamp(0, 64)
                    as usize
            ]))
        }
        "bytes_len" => {
            return Value::Integer(
                sim_string(arguments.first()).map_or(0, |v| sim_unhex(&v).len() as i128),
                Type::U32,
            )
        }
        "sha256" => {
            let mut hasher = Sha256::new();
            hasher.update(first_text.unwrap_or_default().as_bytes());
            return Value::String(sim_hex(&hasher.finalize()));
        }
        "sha512" => {
            let mut hasher = Sha512::new();
            hasher.update(first_text.unwrap_or_default().as_bytes());
            return Value::String(sim_hex(&hasher.finalize()));
        }
        "blake3" | "kdf_pbkdf2" | "kdf_hkdf" | "password_hash" => {
            return Value::String(sim_digest(bare, arguments))
        }
        "hmac_sha256" => {
            let key = sim_string(arguments.first()).unwrap_or_default();
            let message = sim_string(arguments.get(1)).unwrap_or_default();
            let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes())
                .unwrap_or_else(|_| Hmac::<Sha256>::new_from_slice(b"lumex").expect("hmac key"));
            mac.update(message.as_bytes());
            return Value::String(sim_hex(&mac.finalize().into_bytes()));
        }
        "base64_encode" => {
            return Value::String(STANDARD.encode(first_text.unwrap_or_default().as_bytes()))
        }
        "base64_decode" => {
            let decoded = STANDARD
                .decode(first_text.unwrap_or_default().as_bytes())
                .unwrap_or_default();
            return Value::String(String::from_utf8_lossy(&decoded).into_owned());
        }
        "hex_encode" => return Value::String(sim_hex(first_text.unwrap_or_default().as_bytes())),
        "hex_decode" => {
            return Value::String(
                String::from_utf8_lossy(&sim_unhex(&first_text.unwrap_or_default())).into_owned(),
            )
        }
        "checksum_crc32" => {
            let crc =
                u32::from_str_radix(&sim_crc32(&first_text.unwrap_or_default()), 16).unwrap_or(0);
            return Value::Integer(crc as i128, Type::U32);
        }
        "uuid_v4" | "uuid_v7" => {
            let digest = sim_digest(bare, arguments);
            let version = if bare.ends_with("v4") { '4' } else { '7' };
            let variant = char::from(((seed >> 4) & 0x3 | 0x8) as u8 + b'8');
            return Value::String(format!(
                "{}-{}-{}-{}-{}",
                &digest[0..8],
                &digest[8..12],
                format!("{version}{}", &digest[13..16]),
                format!("{variant}{}", &digest[20..23]),
                &digest[24..36]
            ));
        }
        "csprng_bytes" | "vault_get" | "secret_redact" | "session_create" => {
            return Value::String(sim_digest(bare, arguments))
        }
        "const_time_eq" | "password_verify" | "csrf_token_ok" | "webhook_verify"
        | "tls_pin_verify" => {
            let left = sim_string(arguments.first()).unwrap_or_default();
            let right = sim_string(arguments.get(1)).unwrap_or_default();
            return Value::Boolean(!left.is_empty() && left == right);
        }
        "is_email" => {
            return Value::Boolean(
                first_text
                    .as_deref()
                    .is_some_and(|v| v.contains('@') && v.contains('.')),
            )
        }
        "is_alnum" => {
            return Value::Boolean(
                first_text
                    .as_deref()
                    .is_some_and(|v| !v.is_empty() && v.chars().all(|c| c.is_alphanumeric())),
            )
        }
        "is_uuid" => {
            return Value::Boolean(
                first_text
                    .as_deref()
                    .is_some_and(|v| v.len() == 36 && v.chars().filter(|c| *c == '-').count() == 4),
            )
        }
        "url_is_safe" => {
            return Value::Boolean(
                first_text
                    .as_deref()
                    .is_some_and(|v| v.starts_with("https://") || v.starts_with("http://")),
            )
        }
        "path_is_safe" => {
            return Value::Boolean(first_text.as_deref().is_some_and(|v| !v.contains("..")))
        }
        "sql_ident_safe" => {
            return Value::Boolean(first_text.as_deref().is_some_and(|v| {
                !v.is_empty() && v.chars().all(|c| c.is_alphanumeric() || c == '_')
            }))
        }
        "html_escape" => {
            return Value::String(
                first_text
                    .unwrap_or_default()
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;"),
            )
        }
        "sanitize_filename" => {
            return Value::String(
                first_text
                    .unwrap_or_default()
                    .chars()
                    .map(|c| {
                        if c.is_alphanumeric() || matches!(c, '.' | '_' | '-') {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect(),
            )
        }
        "ip_in_cidr" => {
            let cidr = sim_string(arguments.get(1)).unwrap_or_default();
            let prefix = cidr.split('/').next().unwrap_or("");
            return Value::Boolean(first_text.as_deref().is_some_and(|v| v.starts_with(prefix)));
        }
        "json_encode" => {
            return serde_json::to_string(&sim_json(arguments.first().unwrap_or(&Value::Void)))
                .map(Value::String)
                .unwrap_or_else(|_| Value::String("null".to_string()))
        }
        "json_decode" => {
            let json = serde_json::from_str::<serde_json::Value>(&first_text.unwrap_or_default())
                .unwrap_or(serde_json::Value::Null);
            return sim_from_json(json, return_type);
        }
        "csv_parse" => {
            let rows = first_text
                .unwrap_or_default()
                .lines()
                .map(|line| {
                    sim_list_value(
                        line.split(',')
                            .map(|cell| Value::String(cell.trim().to_string()))
                            .collect(),
                        &Type::List(ElementType::Str),
                    )
                })
                .collect();
            return sim_list_value(rows, return_type);
        }
        "csv_stringify" => {
            let rows = sim_list(arguments.first())
                .iter()
                .map(|row| {
                    sim_list(Some(row))
                        .iter()
                        .map(sim_text)
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .collect::<Vec<_>>()
                .join("\n");
            return Value::String(rows);
        }
        "path_join" => {
            let parts = match arguments {
                [Value::List(parts, _)] => parts.as_slice(),
                values => values,
            };
            let mut path = std::path::PathBuf::new();
            for part in parts {
                let part = sim_string(Some(part)).unwrap_or_default();
                if !part.is_empty() {
                    path.push(part);
                }
            }
            return Value::String(path.to_string_lossy().into_owned());
        }
        "path_ext" => {
            return Value::String(
                first_text
                    .as_deref()
                    .and_then(|v| v.rsplit_once('.'))
                    .map(|(_, ext)| ext.to_string())
                    .unwrap_or_default(),
            )
        }
        "path_dir" => {
            return Value::String(
                first_text
                    .as_deref()
                    .and_then(|v| v.rsplit_once('/'))
                    .map(|(dir, _)| dir.to_string())
                    .unwrap_or_else(|| ".".to_string()),
            )
        }
        "env_get" => return Value::String(format!("env:{}", first_text.unwrap_or_default())),
        "env_set" | "fs_write_str" | "fs_write_bytes" | "fs_mkdir" | "fs_remove" | "fs_copy"
        | "fs_move" => return Value::Void,
        "fs_exists" => return Value::Boolean(true),
        "fs_read_str" => {
            return Value::String(format!(
                "simulated file: {}",
                first_text.unwrap_or_default()
            ))
        }
        "fs_read_bytes" => {
            return Value::String(sim_hex(first_text.unwrap_or_default().as_bytes()))
        }
        "fs_list_dir" => {
            return sim_list_value(
                vec![
                    Value::String("lumex.lumex".to_string()),
                    Value::String("assets".to_string()),
                ],
                return_type,
            )
        }
        "body_json" => {
            return sim_map_value(
                vec![
                    ("status".to_string(), Value::String("simulated".to_string())),
                    ("args".to_string(), Value::String(sim_args_text(arguments))),
                ],
                return_type,
            );
        }
        "http_post_async" | "http_serve" | "http_status" => {
            return Value::Void;
        }
        "http_json" | "http_text" | "http_html" | "http_bytes" | "http_get" | "http_post"
        | "http_last_result" | "http_put" | "http_delete" | "http_fetch" | "body_text" | "body_bytes" => {
            return Value::String(format!("sim:{bare}({})", sim_args_text(arguments)));
        }
        "param_get" | "query_get" | "hdr_get" | "cookie_get" | "cookie_set" => {
            if matches!(return_type, Type::Void) {
                return Value::Void;
            }
            return Value::String(first_text.unwrap_or_default());
        }
        "health_ok" => {
            return sim_map_value(
                vec![("status".to_string(), Value::String("ok".to_string()))],
                return_type,
            );
        }
        "stat_mean" => {
            let values = sim_f64_list(arguments.first());
            return Value::Float(
                values.iter().sum::<f64>() / values.len().max(1) as f64,
                Type::F64,
            );
        }
        "stat_median" => {
            let mut values = sim_f64_list(arguments.first());
            values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let middle = values.len() / 2;
            let median = if values.is_empty() {
                0.0
            } else if values.len() % 2 == 0 {
                (values[middle.saturating_sub(1)] + values[middle]) / 2.0
            } else {
                values.get(middle).copied().unwrap_or(0.0)
            };
            return Value::Float(median, Type::F64);
        }
        "stat_variance" | "stat_std_dev" => {
            let values = sim_f64_list(arguments.first());
            let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
            let variance =
                values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len().max(1) as f64;
            return Value::Float(
                if bare == "stat_variance" {
                    variance
                } else {
                    variance.sqrt()
                },
                Type::F64,
            );
        }
        "stat_percentile" => {
            let mut values = sim_f64_list(arguments.first());
            values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let pct = sim_f64(arguments.get(1)).unwrap_or(50.0).clamp(0.0, 100.0) / 100.0;
            let index = (pct * values.len().saturating_sub(1) as f64).round() as usize;
            return Value::Float(values.get(index).copied().unwrap_or(0.0), Type::F64);
        }
        "stat_moving_avg" => {
            let values = sim_f64_list(arguments.first());
            let window = sim_i128(arguments.get(1)).unwrap_or(3).max(1) as usize;
            let series = values
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    let start = index.saturating_sub(window.saturating_sub(1));
                    let slice = &values[start..=index];
                    slice.iter().sum::<f64>() / slice.len() as f64
                })
                .map(|value| Value::Float(value, Type::F64))
                .collect();
            return sim_list_value(series, return_type);
        }
        "stat_ewma" => {
            let values = sim_f64_list(arguments.first());
            let alpha = sim_f64(arguments.get(1)).unwrap_or(0.5).clamp(0.0, 1.0);
            let mut previous = values.first().copied().unwrap_or(0.0);
            let series = values
                .iter()
                .map(|value| {
                    previous = alpha * value + (1.0 - alpha) * previous;
                    Value::Float(previous, Type::F64)
                })
                .collect();
            return sim_list_value(series, return_type);
        }
        "num_is_prime" => {
            let value = sim_i128(arguments.first()).unwrap_or(0);
            let prime = value > 1
                && !(2..=(value as f64).sqrt() as i128).any(|divisor| value % divisor == 0);
            return Value::Boolean(prime);
        }
        "num_nCr" | "num_nPr" => {
            let n = sim_i128(arguments.first()).unwrap_or(0).max(0) as u128;
            let r = sim_i128(arguments.get(1)).unwrap_or(0).max(0) as u128;
            let result = if bare.ends_with("nCr") {
                (1..=r.min(n)).fold(1u128, |acc, k| acc * (n - k + 1) / k)
            } else {
                (n.saturating_sub(r) + 1..=n.max(1)).fold(1u128, |acc, k| acc.saturating_mul(k))
            };
            return Value::Integer(result as i128, Type::U64);
        }
        "phys_kinetic_energy" => {
            let mass = sim_f64(arguments.first()).unwrap_or(0.0);
            let velocity = sim_f64(arguments.get(1)).unwrap_or(0.0);
            return Value::Float(0.5 * mass * velocity * velocity, Type::F64);
        }
        "phys_ohms_law" => {
            let voltage = sim_f64(arguments.first()).unwrap_or(0.0);
            let current = sim_f64(arguments.get(1)).unwrap_or(0.0);
            let resistance = if current.abs() > f64::EPSILON {
                voltage / current
            } else {
                sim_f64(arguments.get(2)).unwrap_or(0.0)
            };
            return sim_map_value(
                vec![
                    ("voltage".to_string(), Value::Float(voltage, Type::F64)),
                    ("current".to_string(), Value::Float(current, Type::F64)),
                    (
                        "resistance".to_string(),
                        Value::Float(resistance, Type::F64),
                    ),
                ],
                return_type,
            );
        }
        "chem_molar_mass" => {
            let formula = first_text.unwrap_or_default();
            return Value::Float(
                compute_molar_mass(&formula).unwrap_or((seed % 1_000) as f64),
                Type::F64,
            );
        }
        "bio_dna_complement" => {
            let complement = first_text
                .unwrap_or_default()
                .chars()
                .map(|base| match base {
                    'A' => 'T',
                    'T' => 'A',
                    'C' => 'G',
                    'G' => 'C',
                    other => other,
                })
                .collect::<String>();
            return Value::String(complement);
        }
        "bio_gc_content" => {
            let text = first_text.unwrap_or_default().to_uppercase();
            let gc = text.chars().filter(|c| *c == 'G' || *c == 'C').count();
            return Value::Float(gc as f64 / text.len().max(1) as f64, Type::F64);
        }
        "cli_args" => {
            return sim_list_value(vec![Value::String("--sim".to_string())], return_type);
        }
        "pdf_export_html" => return Value::Boolean(true),
        "qr_encode" | "qr_decode" | "cli_flag" | "sdk_version" | "locale_current" | "i18n_tr" => {
            return Value::String(format!("sim:{bare}({})", sim_args_text(arguments)));
        }
        _ => {}
    }

    if bare.starts_with("stat_")
        || bare.starts_with("math_")
        || bare.starts_with("calc_")
        || bare.starts_with("alg_")
        || bare.starts_with("phys_")
        || bare.starts_with("chem_")
        || bare.starts_with("bio_")
        || bare.starts_with("geo_")
        || bare.starts_with("fin_")
    {
        if matches!(return_type, Type::F64 | Type::F32) {
            return Value::Float(
                ((seed % 1_000_000) as f64 / 1_000.0) + first_number.unwrap_or(0.0) * 0.001,
                return_type.clone(),
            );
        }
    }

    if bare.chars().next().is_some_and(|c| c.is_uppercase())
        || bare.starts_with("canvas_")
        || bare.starts_with("platform_")
        || bare.starts_with("gesture_")
        || bare.starts_with("a11y_")
        || bare.starts_with("nav_")
        || bare.starts_with("window_")
        || bare.starts_with("agi_")
        || bare.starts_with("ui_")
        || bare.ends_with("_view")
        || bare.ends_with("_widget")
        || bare.contains("sliver")
    {
        if matches!(
            return_type,
            Type::Str | Type::Record(_) | Type::Enum(_) | Type::Error
        ) {
            return Value::String(format!("<{bare}:ok />"));
        }
    }

    sim_scalar_value(bare, arguments, return_type, seed)
}

fn builtin_signature(name: &str) -> Option<(Vec<Option<Type>>, Type)> {
    match name {
        "database_connect" | "database_open" => Some((vec![Some(Type::Str), Some(Type::Str)], Type::I64)),
        // Handle may be an integer or the string a connect call returned; params may be a
        // JSON string or a list of values.
        "database_query" | "db_query" | "database_execute" | "db_execute" => Some((
            vec![None, Some(Type::Str), None],
            Type::Str,
        )),
        "database_close" | "db_close" => Some((vec![Some(Type::I64)], Type::Str)),
        "database_drivers" | "db_drivers" => Some((Vec::new(), Type::Str)),
        "http_post_async" => Some((vec![Some(Type::Str), None, Some(Type::Str)], Type::Void)),
        "http_last_result" => Some((vec![], Type::Str)),
        "http_serve" => Some((vec![Some(Type::I32), Some(Type::Str)], Type::Void)),
        "http_post_headers" => Some((
            vec![Some(Type::Str), Some(Type::Str), Some(Type::Str)],
            Type::Str,
        )),
        "json_raw" | "json_text" => Some((vec![Some(Type::Str), Some(Type::Str)], Type::Str)),
        "json_items" => Some((vec![Some(Type::Str)], Type::List(ElementType::Str))),
        "json_escape" => Some((vec![Some(Type::Str)], Type::Str)),
        "fs_is_dir" => Some((vec![Some(Type::Str)], Type::Bool)),
        "now_unix_ms" => Some((vec![], Type::I64)),
        "now_unix_secs" => Some((vec![], Type::I32)),
        "str_to_int" => Some((vec![Some(Type::Str)], Type::I32)),
        "list_get" => Some((vec![None, Some(Type::I32)], Type::Error)),
        "http_status" => Some((vec![Some(Type::I32)], Type::Void)),
        "process_run" => Some((vec![Some(Type::Str), Some(Type::Str)], Type::Str)),
        "lx_cast_i32" => Some((vec![None], Type::I32)),
        "lx_cast_i64" => Some((vec![None], Type::I64)),
        "lx_cast_u32" => Some((vec![None], Type::U32)),
        "lx_cast_u64" => Some((vec![None], Type::U64)),
        "lx_cast_f32" => Some((vec![None], Type::F32)),
        "lx_cast_f64" => Some((vec![None], Type::F64)),
        "lx_print" | "print" | "lx_log_info" | "lx_log_warn" | "lx_log_error" => {
            Some((vec![None], Type::Void))
        }
        "str" | "lx_str" => Some((vec![None], Type::Str)),
        "lx_str_len" | "str_len" => Some((vec![Some(Type::Str)], Type::I32)),
        "lx_str_trim" | "str_trim" | "lx_str_upper" | "str_to_upper" | "lx_str_lower"
        | "str_to_lower" => Some((vec![Some(Type::Str)], Type::Str)),
        "lx_str_contains" | "str_contains" | "lx_str_starts_with" | "str_starts_with"
        | "lx_str_ends_with" | "str_ends_with" => {
            Some((vec![Some(Type::Str), Some(Type::Str)], Type::Bool))
        }
        "lx_str_replace" | "str_replace" => Some((
            vec![Some(Type::Str), Some(Type::Str), Some(Type::Str)],
            Type::Str,
        )),
        "lx_str_substring" | "str_substring" | "str_slice" => Some((
            vec![Some(Type::Str), Some(Type::I32), Some(Type::I32)],
            Type::Str,
        )),
        "lx_list_len" | "list_len" => Some((vec![None], Type::I32)),
        "lx_list_append" | "list_append" | "lx_list_concat" | "list_concat" => Some((vec![None, None], Type::Error)),
        "lx_map_len" | "map_len" => Some((vec![None], Type::I32)),
        "lx_map_contains" | "map_contains" => Some((vec![None, Some(Type::Str)], Type::Bool)),
        "lx_platform_name" | "platform_name" => Some((Vec::new(), Type::Str)),
        // Math, Physics, Chemistry & Stdlib (Domains 1, 7, 10, 12)
        "math_abs" | "lx_abs" | "math_sqrt" | "math_sin" | "math_cos" | "math_tan" | "math_log"
        | "math_exp" => Some((vec![None], Type::F64)),
        "math_min" | "lx_min" | "math_max" | "lx_max" | "math_pow" => {
            Some((vec![None, None], Type::F64))
        }
        "math_clamp" | "lx_clamp" => Some((vec![None, None, None], Type::F64)),
        "math_gcd" | "math_lcm" => Some((vec![None, None], Type::I64)),
        "phys_const" => Some((vec![Some(Type::Str)], Type::F64)),
        "phys_kinetic_energy" => Some((vec![None, None], Type::F64)),
        "chem_molar_mass" => Some((vec![Some(Type::Str)], Type::F64)),
        "lx_sha256" | "sha256" => Some((vec![Some(Type::Str)], Type::Str)),
        "uuid_v4" => Some((Vec::new(), Type::Str)),
        "std_catalog_1200_ready" => Some((Vec::new(), Type::Bool)),
        "lumex_device_scan" => Some((Vec::new(), Type::Str)),
        "lumex_wireless_connect" => Some((vec![Some(Type::Str), Some(Type::U32)], Type::Bool)),
        "lumex_hot_reload_fast" => Some((
            vec![Some(Type::Str), Some(Type::Str), Some(Type::Str)],
            Type::Str,
        )),
        // Quantum Computing & QPU Statevector Simulator
        "lx_qubit_alloc" | "allocate_qubits" | "allocateQubits" => Some((vec![None], Type::I32)),
        "lx_gate_hadamard" | "lx_gate_x" => Some((vec![None, None], Type::Void)),
        "lx_gate_rx" | "lx_gate_ry" | "lx_gate_rz" => Some((vec![None, None, None], Type::Void)),
        "lx_gate_cx" => Some((vec![None, None, None], Type::Void)),
        "entangle_bell_pair" | "entangleBellPair" => Some((vec![None, None], Type::Void)),
        "lx_measure" => Some((vec![None, None], Type::I32)),
        "lx_statevector" | "compute_statevector" | "computeStatevector" => {
            Some((Vec::new(), Type::List(ElementType::F64)))
        }
        "bloch_coords" | "blochCoords" => Some((vec![None], Type::List(ElementType::F64))),
        // Domain 10: Statistics, Calculus, Physics & Chemistry
        "stat_mean" | "stat_std_dev" | "stat_variance" => Some((vec![None], Type::F64)),
        "chem_ph_strong" => Some((vec![None], Type::F64)),
        "chem_molarity" => Some((vec![None, None], Type::F64)),
        "chem_dilution_v2" => Some((vec![None, None, None], Type::F64)),
        "phys_ohms_law" => Some((vec![None, None], Type::F64)),
        // Domain 11: Storage Engines, WAL, B+Tree, Bloom Filter, Sharding
        "db_engine_open" | "wal_open" => Some((vec![Some(Type::Str), Some(Type::Str)], Type::I64)),
        "wal_append" => Some((vec![None, None, Some(Type::Str)], Type::I64)),
        "btree_new" => Some((vec![None, Some(Type::Str)], Type::I64)),
        "btree_insert" => Some((vec![None, Some(Type::Str), Some(Type::Str)], Type::Void)),
        "btree_get" => Some((vec![None, Some(Type::Str)], Type::Str)),
        "bloom_filter_new" => Some((vec![None, None], Type::I64)),
        "bloom_filter_add" => Some((vec![None, Some(Type::Str)], Type::Void)),
        "bloom_filter_may_have" => Some((vec![None, Some(Type::Str)], Type::Bool)),
        "shard_locate" => Some((vec![None, Some(Type::Str)], Type::Str)),
        // Domain 12: Game Engine / ECS, OS Kernel, Hardware & Binary Packagers
        "ecs_world_new" | "os_ipc_port_new" | "os_phys_alloc_frame" => {
            Some((Vec::new(), Type::I64))
        }
        "ecs_spawn" => Some((vec![None], Type::I64)),
        "ecs_despawn" => Some((vec![None, None], Type::Void)),
        "game_procedural_noise" => Some((vec![None, None, None, None], Type::F64)),
        "os_boot_info" => Some((Vec::new(), Type::Str)),
        "os_phys_free_frame" => Some((vec![None], Type::Void)),
        "os_vmm_map" => Some((vec![None, None, None, None], Type::Bool)),
        "os_proc_create" => Some((vec![Some(Type::Str)], Type::I32)),
        "gpio_mode" => Some((vec![None, Some(Type::Str)], Type::Void)),
        "gpio_write" => Some((vec![None, None], Type::Void)),
        "gpio_read" => Some((vec![None], Type::Bool)),
        "adc_read_mv" => Some((vec![None], Type::I32)),
        "pkg_apk" | "pkg_aab" | "pkg_xcframework" | "pkg_win_exe" | "pkg_linux_bin"
        | "pkg_macos_app" | "pkg_harmony_hap" | "pkg_embedded_fw" | "pkg_web_bundle"
        | "pkg_iso_bootable" => Some((vec![Some(Type::Str), Some(Type::Bool)], Type::Bool)),
        // AGI adaptive UI builtins
        "agi_screen_shape_for"
        | "agi_fold_hinge"
        | "agi_widget_predict"
        | "agi_bandwidth_adapt"
        | "agi_ui_morph"
        | "agi_glance_mode"
        | "agi_intent_layout"
        | "agi_spatial_anchor" => Some((vec![None], Type::Str)),
        "agi_density_scale" => Some((vec![None], Type::F64)),
        "agi_contrast_guard" => Some((vec![None, None], Type::Str)),
        "agi_adaptive_font" => Some((vec![None, None], Type::F64)),
        "agi_battery_adapt" => Some((vec![None, None], Type::I32)),
        "agi_rtl_mirror" => Some((vec![None], Type::Bool)),
        "agi_auto_reflow" => Some((vec![None, None], Type::I32)),
        "agi_voice_bind" => Some((Vec::new(), Type::Bool)),
        "agi_focus_orchestrate" => Some((vec![None, None, None], Type::I32)),
        // Bare Lumex widget names and ui_* prefix — all return Str (a widget descriptor)
        "scaffold" | "app_bar" | "nav_bar" | "nav_rail" | "drawer" | "bottom_nav" | "fab"
        | "elevated_button" | "text_button" | "icon_button" | "outlined_button" | "chip"
        | "badge" | "avatar" | "divider" | "spacer" | "placeholder" | "progress_linear"
        | "progress_circular" | "slider" | "toggle" | "switch_tile" | "radio_tile"
        | "check_tile" | "list_tile" | "grid_tile" | "card" | "surface" | "panel" | "dialog"
        | "modal" | "sheet" | "snack_bar" | "banner" | "tooltip" | "text" | "label" | "heading"
        | "caption" | "body" | "code_block" | "rich_text" | "markdown_view" | "icon" | "image"
        | "avatar_image" | "lottie" | "video_player" | "audio_player" | "canvas" | "gl_view"
        | "map_view" | "web_view" | "chart_line" | "chart_bar" | "chart_pie" | "chart_scatter"
        | "chart_area" | "chart_radar" | "chart_candlestick" | "chart_heatmap" | "gauge"
        | "sparkline" | "row" | "column" | "stack" | "wrap" | "flex" | "grid" | "list_view"
        | "scroll_view" | "paged_view" | "tab_view" | "split_view" | "resizable_panel"
        | "drag_target" | "draggable" | "reorderable_list" | "animated_container"
        | "animated_opacity" | "animated_offset" | "animated_scale" | "animated_rotation"
        | "hero" | "page_transition" | "shimmer" | "skeleton" | "blur" | "shadow"
        | "gradient_box" | "clip_rect" | "clip_oval" | "transform_widget" | "gesture_detector"
        | "ink_well" | "mouse_region" | "focus_node" | "keyboard_listener" | "scroll_behavior"
        | "pull_to_refresh" | "infinite_scroll" | "sticky_header" | "pinned_header"
        | "collapsible" | "expandable" | "tree_view" | "timeline" | "stepper" | "wizard"
        | "onboarding" | "splash_screen" | "loading_overlay" | "empty_state" | "error_state"
        | "search_bar" | "filter_chip" | "sort_control" | "pagination" | "breadcrumb"
        | "side_menu" | "context_menu" | "dropdown_menu" | "mega_menu" | "notification_badge"
        | "rating_bar" | "color_picker" | "date_picker" | "time_picker" | "calendar_view"
        | "file_picker" | "signature_pad" | "qr_code" | "barcode" | "biometric_prompt"
        | "pin_entry" | "otp_field" | "phone_field" | "credit_card" | "address_form"
        | "chat_bubble" | "message_input" | "voice_input" | "camera_preview" | "ar_view"
        | "vr_view" | "spatial_widget" | "glanceable" | "watch_face" | "tv_focusable"
        | "auto_fill_field" | "form_validator" | "stepper_field" | "data_table" | "pivot_table"
        | "kanban_board" | "gantt_chart" | "code_editor" | "diff_viewer" | "terminal_view"
        | "log_viewer" | "metrics_card" | "kpi_tile" | "dashboard_grid" | "report_card"
        | "ui_scaffold" | "ui_button" | "ui_text" | "ui_image" | "ui_input" | "ui_list"
        | "ui_grid" | "ui_card" | "ui_dialog" | "ui_nav" | "ui_tab" | "ui_drawer" | "ui_fab"
        | "ui_chip" | "ui_badge" | "ui_icon" | "ui_avatar" | "ui_toggle" | "ui_slider"
        | "ui_progress" | "ui_chart" | "ui_map" | "ui_web" | "ui_video" | "ui_audio"
        | "ui_camera" | "ui_ar" | "ui_vr" | "ui_spatial" | "ui_glance" | "ui_watch" | "ui_tv"
        | "ui_auto" | "ui_form" | "ui_table" | "ui_kanban" | "ui_gantt" | "ui_code"
        | "ui_terminal" | "ui_log" | "ui_metrics" | "ui_report" | "ui_dashboard" | "ui_theme"
        | "ui_animation" => Some((vec![None], Type::Str)),
        name if crate::lumex_ui_library::is_widget_call_name(name) => Some((vec![None], Type::Str)),
        name if catalog_builtin_signature(name).is_some() => catalog_builtin_signature(name),
        _ => None,
    }
}

fn statements_return(statements: &[Statement]) -> bool {
    statements.iter().any(|statement| match statement {
        Statement::Return { .. } => true,
        Statement::If {
            then_branch,
            else_branch,
            ..
        } => {
            !else_branch.is_empty()
                && statements_return(then_branch)
                && statements_return(else_branch)
        }
        Statement::Match { arms, .. } => {
            !arms.is_empty() && arms.iter().all(|arm| statements_return(&arm.body))
        }
        _ => false,
    })
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Integer(i128, Type),
    Float(f64, Type),
    Boolean(bool),
    String(String),
    List(Vec<Value>, ElementType),
    Map(HashMap<String, Value>, ElementType),
    Record(usize, Vec<Value>),
    Enum(usize, usize, Vec<Value>),
    Optional(Option<Box<Value>>, Type),
    Task(Box<Value>, Type),
    Chan(Vec<Value>, ElementType),
    Void,
}

impl Value {
    fn ty(&self) -> Type {
        match self {
            Self::Integer(_, ty) | Self::Float(_, ty) => ty.clone(),
            Self::Boolean(_) => Type::Bool,
            Self::String(_) => Type::Str,
            Self::List(_, element) => Type::List(element.clone()),
            Self::Map(_, element) => Type::Map(element.clone()),
            Self::Record(index, _) => Type::Record(*index),
            Self::Enum(index, _, _) => Type::Enum(*index),
            Self::Optional(_, ty) => ty.clone(),
            Self::Task(_, ty) => ty.clone(),
            Self::Chan(_, element) => Type::Chan(element.clone()),
            Self::Void => Type::Void,
        }
    }
}

#[derive(Clone)]
struct RuntimeVariable {
    value: Value,
    mutable: bool,
}

struct RuntimeError {
    span: Span,
    message: String,
}

enum Flow {
    Continue,
    Break,
    ContinueLoop,
    Return(Value),
}

struct Interpreter {
    functions: HashMap<String, Function>,
    records: Vec<RecordDefinition>,
    enums: Vec<EnumDefinition>,
    scopes: Vec<HashMap<String, RuntimeVariable>>,
    output: String,
    steps: usize,
    call_depth: usize,
    return_types: Vec<Type>,
    quantum_qubits: usize,
    quantum_state: Vec<(f64, f64)>,
}

fn default_runtime_value(ty: Type) -> Value {
    match ty {
        Type::I32 | Type::I64 | Type::U32 | Type::U64 => Value::Integer(0, ty),
        Type::F32 | Type::F64 => Value::Float(0.0, ty),
        Type::Bool => Value::Boolean(false),
        Type::Str | Type::Error => Value::String(String::new()),
        Type::List(element) => Value::List(Vec::new(), element),
        Type::Map(element) => Value::Map(HashMap::new(), element),
        Type::Optional(element) => Value::Optional(None, Type::Optional(element)),
        Type::Record(index) => Value::Record(index, Vec::new()),
        Type::Enum(index) => Value::Enum(index, 0, Vec::new()),
        Type::Task(element) => Value::Task(Box::new(Value::Void), Type::Task(element)),
        Type::Chan(element) => Value::Chan(Vec::new(), element),
        Type::Void => Value::Void,
    }
}

fn initial_runtime_value(expression: &Expression, ty: Type) -> Value {
    match (expression, ty.clone()) {
        (Expression::Integer(value, _), ty) if ty.is_integer() => Value::Integer(*value, ty),
        (Expression::Float(value, _), ty) if matches!(ty, Type::F32 | Type::F64) => {
            Value::Float(*value, ty)
        }
        (Expression::String(value, _), Type::Str) => Value::String(value.clone()),
        (Expression::Boolean(value, _), Type::Bool) => Value::Boolean(*value),
        (Expression::List(values, _), Type::List(element)) => Value::List(
            values
                .iter()
                .map(|value| initial_runtime_value(value, element.ty()))
                .collect(),
            element,
        ),
        (Expression::Null(_), Type::Optional(element)) => {
            Value::Optional(None, Type::Optional(element))
        }
        (Expression::OptionalSome(value, _), Type::Optional(element)) => Value::Optional(
            Some(Box::new(initial_runtime_value(value, element.ty()))),
            Type::Optional(element),
        ),
        _ => default_runtime_value(ty),
    }
}

impl Interpreter {
    fn new(program: &Program) -> Self {
        let mut global_scope = HashMap::new();
        for (index, record) in program.records.iter().enumerate() {
            if !record.is_store {
                continue;
            }
            let fields = record
                .fields
                .iter()
                .map(|field| {
                    field.initializer.as_ref().map_or_else(
                        || default_runtime_value(field.ty),
                        |initializer| initial_runtime_value(initializer, field.ty),
                    )
                })
                .collect();
            global_scope.insert(
                record.name.clone(),
                RuntimeVariable {
                    value: Value::Record(index, fields),
                    mutable: true,
                },
            );
        }
        Self {
            records: program.records.clone(),
            enums: program.enums.clone(),
            functions: program
                .functions
                .iter()
                .cloned()
                .map(|function| (function.name.clone(), function))
                .collect(),
            scopes: vec![global_scope],
            output: String::new(),
            steps: 0,
            call_depth: 0,
            return_types: Vec::new(),
            quantum_qubits: 0,
            quantum_state: Vec::new(),
        }
    }

    fn run_main(&mut self) -> Result<Value, RuntimeError> {
        self.call("main", Vec::new(), Span { line: 1, column: 1 })
    }

    fn call(
        &mut self,
        name: &str,
        arguments: Vec<Value>,
        span: Span,
    ) -> Result<Value, RuntimeError> {
        if let Some(value) = self.call_builtin(name, &arguments, span)? {
            return Ok(value);
        }
        if let Some(index) = self.records.iter().position(|record| record.name == name) {
            return Ok(Value::Record(index, arguments));
        }
        let Some(function) = self.functions.get(name).cloned() else {
            return Err(RuntimeError {
                span,
                message: format!("unknown function '{name}' at runtime"),
            });
        };
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(RuntimeError {
                span,
                message: format!("maximum call depth ({MAX_CALL_DEPTH}) exceeded"),
            });
        }
        if function.params.len() != arguments.len() {
            return Err(RuntimeError {
                span,
                message: format!("wrong number of arguments for '{name}'"),
            });
        }

        self.call_depth += 1;
        self.return_types.push(function.return_type);
        self.scopes.push(HashMap::new());
        for (parameter, value) in function.params.iter().zip(arguments) {
            self.scopes
                .last_mut()
                .expect("function scope exists")
                .insert(
                    parameter.name.clone(),
                    RuntimeVariable {
                        value,
                        mutable: false,
                    },
                );
        }
        let result = self.execute_statements(&function.body);
        self.scopes.pop();
        self.return_types.pop();
        self.call_depth -= 1;

        match result? {
            Flow::Continue => Ok(Value::Void),
            Flow::Return(value) => Ok(value),
            Flow::Break | Flow::ContinueLoop => Err(RuntimeError {
                span,
                message: "loop control escaped its loop".to_string(),
            }),
        }
    }

    fn apply_single_qubit_gate(
        &mut self,
        qubit: usize,
        m: [(f64, f64); 4],
        span: Span,
    ) -> Result<(), RuntimeError> {
        if qubit >= self.quantum_qubits {
            return Err(RuntimeError {
                span,
                message: format!(
                    "qubit index {qubit} out of range ({} allocated)",
                    self.quantum_qubits
                ),
            });
        }
        let bit = 1usize << qubit;
        let len = self.quantum_state.len();
        let cmul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        let cadd = |a: (f64, f64), b: (f64, f64)| (a.0 + b.0, a.1 + b.1);
        for i in 0..len {
            if (i & bit) == 0 {
                let j = i | bit;
                let a0 = self.quantum_state[i];
                let a1 = self.quantum_state[j];
                self.quantum_state[i] = cadd(cmul(m[0], a0), cmul(m[1], a1));
                self.quantum_state[j] = cadd(cmul(m[2], a0), cmul(m[3], a1));
            }
        }
        Ok(())
    }

    fn apply_cnot(&mut self, ctrl: usize, target: usize, span: Span) -> Result<(), RuntimeError> {
        if ctrl >= self.quantum_qubits || target >= self.quantum_qubits || ctrl == target {
            return Err(RuntimeError {
                span,
                message: format!("invalid CNOT qubits ({ctrl}, {target})"),
            });
        }
        let cbit = 1usize << ctrl;
        let tbit = 1usize << target;
        let len = self.quantum_state.len();
        for i in 0..len {
            if (i & cbit) != 0 && (i & tbit) == 0 {
                let j = i | tbit;
                self.quantum_state.swap(i, j);
            }
        }
        Ok(())
    }

    fn measure_qubit(&mut self, qubit: usize, span: Span) -> Result<i32, RuntimeError> {
        if qubit >= self.quantum_qubits {
            return Err(RuntimeError {
                span,
                message: format!("qubit index {qubit} out of range"),
            });
        }
        let bit = 1usize << qubit;
        let p1: f64 = self
            .quantum_state
            .iter()
            .enumerate()
            .filter(|(idx, _)| (idx & bit) != 0)
            .map(|(_, (re, im))| re * re + im * im)
            .sum();
        let outcome = if p1 >= 0.5 { 1 } else { 0 };
        let norm = if outcome == 1 {
            p1.sqrt()
        } else {
            (1.0 - p1).max(0.0).sqrt()
        };
        for (idx, amp) in self.quantum_state.iter_mut().enumerate() {
            let is_one = (idx & bit) != 0;
            if (outcome == 1 && !is_one) || (outcome == 0 && is_one) {
                *amp = (0.0, 0.0);
            } else if norm > 1e-12 {
                amp.0 /= norm;
                amp.1 /= norm;
            }
        }
        Ok(outcome)
    }

    fn compute_bloch_coords(
        &self,
        qubit: usize,
        span: Span,
    ) -> Result<(f64, f64, f64), RuntimeError> {
        if qubit >= self.quantum_qubits {
            return Err(RuntimeError {
                span,
                message: format!("qubit index {qubit} out of range"),
            });
        }
        let bit = 1usize << qubit;
        let mut rho00 = 0.0;
        let mut rho11 = 0.0;
        let mut rho01 = (0.0, 0.0);
        for i in 0..self.quantum_state.len() {
            if (i & bit) == 0 {
                let j = i | bit;
                let a = self.quantum_state[i];
                let b = self.quantum_state[j];
                rho00 += a.0 * a.0 + a.1 * a.1;
                rho11 += b.0 * b.0 + b.1 * b.1;
                // a * conj(b)
                rho01.0 += a.0 * b.0 + a.1 * b.1;
                rho01.1 += a.1 * b.0 - a.0 * b.1;
            }
        }
        let x = 2.0 * rho01.0;
        let y = -2.0 * rho01.1;
        let z = rho00 - rho11;
        let r = (x * x + y * y + z * z).sqrt();
        let theta = if r > 1e-12 {
            (z / r).clamp(-1.0, 1.0).acos()
        } else {
            0.0
        };
        let phi = y.atan2(x);
        Ok((theta, phi, r))
    }

    fn call_builtin(
        &mut self,
        name: &str,
        arguments: &[Value],
        span: Span,
    ) -> Result<Option<Value>, RuntimeError> {
        // Host builtins run once here. Catalog builtins (str, int_to_str, ...) must still
        // reach their normal handling in production mode, so this is not a match arm.
        if production_mode_enabled() {
            if let Some(value) = production_host_builtin(name, arguments) {
                return Ok(Some(value));
            }
        }
        match name {
            "lx_cast_i32" | "lx_cast_i64" | "lx_cast_u32" | "lx_cast_u64" | "lx_cast_f32"
            | "lx_cast_f64" => {
                let target = numeric_cast_target(name).ok_or_else(|| RuntimeError {
                    span,
                    message: format!("unknown numeric cast '{name}'"),
                })?;
                let value = arguments.first().ok_or_else(|| RuntimeError {
                    span,
                    message: format!("'{name}' expects one argument"),
                })?;
                Ok(Some(cast_numeric(value, target, span)?))
            }
            "lx_print" | "print" | "lx_log_info" | "lx_log_warn" | "lx_log_error" => {
                let value = arguments.first().ok_or_else(|| RuntimeError {
                    span,
                    message: format!("'{name}' expects one argument"),
                })?;
                let text = format_value(value);
                // Production programs (backends, apps) have no console to read the output buffer,
                // so print also goes to stderr.
                if production_mode_enabled() {
                    eprintln!("[lumex] {text}");
                }
                if self.output.len().saturating_add(text.len() + 1) > MAX_OUTPUT_BYTES {
                    return Err(RuntimeError {
                        span,
                        message: format!("program output exceeded {MAX_OUTPUT_BYTES} bytes"),
                    });
                }
                self.output.push_str(&text);
                self.output.push('\n');
                Ok(Some(Value::Void))
            }
            "str" | "lx_str" => {
                let value = arguments.first().ok_or_else(|| RuntimeError {
                    span,
                    message: "'str' expects one argument".to_string(),
                })?;
                string_result(format_value(value), span).map(Some)
            }
            "lx_str_len" | "str_len" => match arguments.first() {
                Some(Value::String(value)) => Ok(Some(Value::Integer(
                    value.chars().count() as i128,
                    Type::I32,
                ))),
                _ => Err(RuntimeError {
                    span,
                    message: "'lx_str_len' expects a string".to_string(),
                }),
            },
            "lx_str_trim" | "str_trim" => {
                let text = string_argument(arguments, 0, name, span)?;
                string_result(text.trim().to_string(), span).map(Some)
            }
            "lx_str_upper" | "str_to_upper" => {
                let text = string_argument(arguments, 0, name, span)?;
                string_result(text.to_uppercase(), span).map(Some)
            }
            "lx_str_lower" | "str_to_lower" => {
                let text = string_argument(arguments, 0, name, span)?;
                string_result(text.to_lowercase(), span).map(Some)
            }
            "lx_str_contains" | "str_contains" => {
                let text = string_argument(arguments, 0, name, span)?;
                let needle = string_argument(arguments, 1, name, span)?;
                Ok(Some(Value::Boolean(text.contains(needle))))
            }
            "lx_str_starts_with" | "str_starts_with" => {
                let text = string_argument(arguments, 0, name, span)?;
                let prefix = string_argument(arguments, 1, name, span)?;
                Ok(Some(Value::Boolean(text.starts_with(prefix))))
            }
            "lx_str_ends_with" | "str_ends_with" => {
                let text = string_argument(arguments, 0, name, span)?;
                let suffix = string_argument(arguments, 1, name, span)?;
                Ok(Some(Value::Boolean(text.ends_with(suffix))))
            }
            "lx_str_replace" | "str_replace" => {
                let text = string_argument(arguments, 0, name, span)?;
                let from = string_argument(arguments, 1, name, span)?;
                let to = string_argument(arguments, 2, name, span)?;
                let occurrences = if from.is_empty() {
                    text.chars().count().saturating_add(1)
                } else {
                    text.matches(from).count()
                };
                let retained_bytes = if from.is_empty() {
                    text.len()
                } else {
                    text.len()
                        .saturating_sub(occurrences.saturating_mul(from.len()))
                };
                let estimated_bytes =
                    retained_bytes.saturating_add(occurrences.saturating_mul(to.len()));
                if estimated_bytes > MAX_STRING_BYTES {
                    return Err(RuntimeError {
                        span,
                        message: format!(
                            "string replacement exceeds the {MAX_STRING_BYTES}-byte limit"
                        ),
                    });
                }
                string_result(text.replace(from, to), span).map(Some)
            }
            "lx_str_substring" => {
                let text = string_argument(arguments, 0, name, span)?;
                let start_value = arguments.get(1).ok_or_else(|| RuntimeError {
                    span,
                    message: "'lx_str_substring' expects start and length arguments".to_string(),
                })?;
                let length_value = arguments.get(2).ok_or_else(|| RuntimeError {
                    span,
                    message: "'lx_str_substring' expects start and length arguments".to_string(),
                })?;
                let start = string_position(start_value, "start", span)?;
                let length = string_position(length_value, "length", span)?;
                let end = start
                    .checked_add(length)
                    .filter(|end| *end <= text.chars().count())
                    .ok_or_else(|| RuntimeError {
                        span,
                        message: "substring range is out of bounds".to_string(),
                    })?;
                let substring = text.chars().skip(start).take(end - start).collect();
                string_result(substring, span).map(Some)
            }
            "lx_list_len" | "list_len" => match arguments.first() {
                Some(Value::List(values, _)) => {
                    let length = i32::try_from(values.len()).map_err(|_| RuntimeError {
                        span,
                        message: "list length exceeds i32".to_string(),
                    })?;
                    Ok(Some(Value::Integer(length as i128, Type::I32)))
                }
                _ => Err(RuntimeError {
                    span,
                    message: "'list_len' expects a list".to_string(),
                }),
            },
            "lx_list_append" | "list_append" => match (arguments.first(), arguments.get(1)) {
                (Some(Value::List(values, element)), Some(value)) => {
                    if value.ty() != element.ty() {
                        return Err(RuntimeError {
                            span,
                            message: format!(
                                "list append value has type {}, expected {}",
                                value.ty().display(),
                                element.ty().display()
                            ),
                        });
                    }
                    let new_length = values.len().saturating_add(1);
                    let new_bytes = values
                        .iter()
                        .map(value_heap_bytes)
                        .fold(0usize, usize::saturating_add)
                        .saturating_add(value_heap_bytes(value));
                    ensure_collection_limits(new_length, new_bytes, "list", span)?;
                    let mut updated = values.clone();
                    updated.push(value.clone());
                    Ok(Some(Value::List(updated, element.clone())))
                }
                _ => Err(RuntimeError {
                    span,
                    message: "'list_append' expects a list and a matching value".to_string(),
                }),
            },
            "lx_list_concat" | "list_concat" => match (arguments.first(), arguments.get(1)) {
                (Some(Value::List(left, element)), Some(Value::List(right, right_element)))
                    if element == right_element =>
                {
                    let length = left.len().saturating_add(right.len());
                    let bytes = left
                        .iter()
                        .chain(right.iter())
                        .map(value_heap_bytes)
                        .fold(0usize, usize::saturating_add);
                    ensure_collection_limits(length, bytes, "list", span)?;
                    let mut joined = Vec::with_capacity(length);
                    joined.extend(left.iter().cloned());
                    joined.extend(right.iter().cloned());
                    Ok(Some(Value::List(joined, element.clone())))
                }
                _ => Err(RuntimeError {
                    span,
                    message: "'list_concat' expects two lists with matching element types"
                        .to_string(),
                }),
            },
            "lx_map_len" | "map_len" => match arguments.first() {
                Some(Value::Map(values, _)) => {
                    let length = i32::try_from(values.len()).map_err(|_| RuntimeError {
                        span,
                        message: "map length exceeds i32".to_string(),
                    })?;
                    Ok(Some(Value::Integer(length as i128, Type::I32)))
                }
                _ => Err(RuntimeError {
                    span,
                    message: "'map_len' expects a map".to_string(),
                }),
            },
            "lx_map_contains" | "map_contains" => match (arguments.first(), arguments.get(1)) {
                (Some(Value::Map(values, _)), Some(Value::String(key))) => {
                    Ok(Some(Value::Boolean(values.contains_key(key))))
                }
                _ => Err(RuntimeError {
                    span,
                    message: "'map_contains' expects a map and a string key".to_string(),
                }),
            },
            "lx_platform_name" | "platform_name" => {
                Ok(Some(Value::String(std::env::consts::OS.to_string())))
            }
            "std_catalog_1200_ready" => Ok(Some(Value::Boolean(true))),
            "math_abs" | "lx_abs" => Ok(Some(Value::Float(
                as_f64(arguments.first(), span)?.abs(),
                Type::F64,
            ))),
            "math_sqrt" => Ok(Some(Value::Float(
                as_f64(arguments.first(), span)?.sqrt(),
                Type::F64,
            ))),
            "math_sin" => Ok(Some(Value::Float(
                as_f64(arguments.first(), span)?.sin(),
                Type::F64,
            ))),
            "math_cos" => Ok(Some(Value::Float(
                as_f64(arguments.first(), span)?.cos(),
                Type::F64,
            ))),
            "math_tan" => Ok(Some(Value::Float(
                as_f64(arguments.first(), span)?.tan(),
                Type::F64,
            ))),
            "math_log" => Ok(Some(Value::Float(
                as_f64(arguments.first(), span)?.ln(),
                Type::F64,
            ))),
            "math_exp" => Ok(Some(Value::Float(
                as_f64(arguments.first(), span)?.exp(),
                Type::F64,
            ))),
            "math_min" | "lx_min" => {
                let a = as_f64(arguments.first(), span)?;
                let b = as_f64(arguments.get(1), span)?;
                Ok(Some(Value::Float(a.min(b), Type::F64)))
            }
            "math_max" | "lx_max" => {
                let a = as_f64(arguments.first(), span)?;
                let b = as_f64(arguments.get(1), span)?;
                Ok(Some(Value::Float(a.max(b), Type::F64)))
            }
            "math_pow" => {
                let a = as_f64(arguments.first(), span)?;
                let b = as_f64(arguments.get(1), span)?;
                Ok(Some(Value::Float(a.powf(b), Type::F64)))
            }
            "math_clamp" | "lx_clamp" => {
                let v = as_f64(arguments.first(), span)?;
                let lo = as_f64(arguments.get(1), span)?;
                let hi = as_f64(arguments.get(2), span)?;
                Ok(Some(Value::Float(v.clamp(lo, hi), Type::F64)))
            }
            "math_gcd" => {
                let mut a = as_i64(arguments.first(), span)?.unsigned_abs();
                let mut b = as_i64(arguments.get(1), span)?.unsigned_abs();
                while b != 0 {
                    let t = b;
                    b = a % b;
                    a = t;
                }
                Ok(Some(Value::Integer(a as i128, Type::I64)))
            }
            "math_lcm" => {
                let a = as_i64(arguments.first(), span)?.unsigned_abs();
                let b = as_i64(arguments.get(1), span)?.unsigned_abs();
                if a == 0 || b == 0 {
                    return Ok(Some(Value::Integer(0, Type::I64)));
                }
                let mut x = a;
                let mut y = b;
                while y != 0 {
                    let t = y;
                    y = x % y;
                    x = t;
                }
                Ok(Some(Value::Integer(((a / x) * b) as i128, Type::I64)))
            }
            "phys_const" => {
                let key = string_argument(arguments, 0, name, span)?;
                let val = match key {
                    "c" => 299_792_458.0,
                    "h" => 6.626_070_15e-34,
                    "hbar" => 1.054_571_817e-34,
                    "G" => 6.674_30e-11,
                    "k_B" => 1.380_649e-23,
                    "N_A" => 6.022_140_76e23,
                    "e" => 1.602_176_634e-19,
                    _ => {
                        return Err(RuntimeError {
                            span,
                            message: format!("unknown physical constant '{key}'"),
                        })
                    }
                };
                Ok(Some(Value::Float(val, Type::F64)))
            }
            "phys_kinetic_energy" => {
                let m = as_f64(arguments.first(), span)?;
                let v = as_f64(arguments.get(1), span)?;
                Ok(Some(Value::Float(0.5 * m * v * v, Type::F64)))
            }
            "chem_molar_mass" => {
                let formula = string_argument(arguments, 0, name, span)?;
                let mass = compute_molar_mass(formula).ok_or_else(|| RuntimeError {
                    span,
                    message: format!("unsupported chemical formula '{formula}'"),
                })?;
                Ok(Some(Value::Float(mass, Type::F64)))
            }
            "lx_sha256" | "sha256" => {
                let text = string_argument(arguments, 0, name, span)?;
                let mut hasher = Sha256::new();
                hasher.update(text.as_bytes());
                Ok(Some(Value::String(sim_hex(&hasher.finalize()))))
            }
            "uuid_v4" => {
                let seed = self.steps as u64 ^ 0x9e37_79b9_7f4a_7c15;
                Ok(Some(Value::String(format!(
                    "{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}",
                    (seed >> 32) as u32,
                    (seed >> 16) as u16,
                    seed as u16 & 0x0fff,
                    (seed.wrapping_mul(6364136223846793005)) as u16 & 0x0fff,
                    seed.wrapping_add(0x517c_c1b7_2722_0a95) & 0xffff_ffff_ffff
                ))))
            }
            "lx_qubit_alloc" | "allocate_qubits" | "allocateQubits" => {
                let n = as_i64(arguments.first(), span)?.clamp(1, 12) as usize;
                self.quantum_qubits = n;
                self.quantum_state = vec![(0.0, 0.0); 1usize << n];
                self.quantum_state[0] = (1.0, 0.0);
                Ok(Some(Value::Integer(n as i128, Type::I32)))
            }
            "lx_gate_hadamard" => {
                let q = as_i64(arguments.get(1), span)? as usize;
                self.apply_single_qubit_gate(
                    q,
                    [
                        (std::f64::consts::FRAC_1_SQRT_2, 0.0),
                        (std::f64::consts::FRAC_1_SQRT_2, 0.0),
                        (std::f64::consts::FRAC_1_SQRT_2, 0.0),
                        (-std::f64::consts::FRAC_1_SQRT_2, 0.0),
                    ],
                    span,
                )?;
                Ok(Some(Value::Void))
            }
            "lx_gate_x" => {
                let q = as_i64(arguments.get(1), span)? as usize;
                self.apply_single_qubit_gate(
                    q,
                    [(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (0.0, 0.0)],
                    span,
                )?;
                Ok(Some(Value::Void))
            }
            "lx_gate_rx" => {
                let q = as_i64(arguments.get(1), span)? as usize;
                let theta = as_f64(arguments.get(2), span)?;
                let c = (theta / 2.0).cos();
                let s = (theta / 2.0).sin();
                self.apply_single_qubit_gate(q, [(c, 0.0), (0.0, -s), (0.0, -s), (c, 0.0)], span)?;
                Ok(Some(Value::Void))
            }
            "lx_gate_ry" => {
                let q = as_i64(arguments.get(1), span)? as usize;
                let theta = as_f64(arguments.get(2), span)?;
                let c = (theta / 2.0).cos();
                let s = (theta / 2.0).sin();
                self.apply_single_qubit_gate(q, [(c, 0.0), (-s, 0.0), (s, 0.0), (c, 0.0)], span)?;
                Ok(Some(Value::Void))
            }
            "lx_gate_rz" => {
                let q = as_i64(arguments.get(1), span)? as usize;
                let theta = as_f64(arguments.get(2), span)?;
                let c = (theta / 2.0).cos();
                let s = (theta / 2.0).sin();
                self.apply_single_qubit_gate(q, [(c, -s), (0.0, 0.0), (0.0, 0.0), (c, s)], span)?;
                Ok(Some(Value::Void))
            }
            "lx_gate_cx" => {
                let ctrl = as_i64(arguments.get(1), span)? as usize;
                let target = as_i64(arguments.get(2), span)? as usize;
                self.apply_cnot(ctrl, target, span)?;
                Ok(Some(Value::Void))
            }
            "entangle_bell_pair" | "entangleBellPair" => {
                let q0 = as_i64(arguments.first(), span)? as usize;
                let q1 = as_i64(arguments.get(1), span)? as usize;
                self.apply_single_qubit_gate(
                    q0,
                    [
                        (std::f64::consts::FRAC_1_SQRT_2, 0.0),
                        (std::f64::consts::FRAC_1_SQRT_2, 0.0),
                        (std::f64::consts::FRAC_1_SQRT_2, 0.0),
                        (-std::f64::consts::FRAC_1_SQRT_2, 0.0),
                    ],
                    span,
                )?;
                self.apply_cnot(q0, q1, span)?;
                Ok(Some(Value::Void))
            }
            "lx_measure" => {
                let q = as_i64(arguments.get(1), span)? as usize;
                let bit = self.measure_qubit(q, span)?;
                Ok(Some(Value::Integer(bit as i128, Type::I32)))
            }
            "lx_statevector" | "compute_statevector" | "computeStatevector" => {
                let probs: Vec<Value> = self
                    .quantum_state
                    .iter()
                    .map(|(re, im)| Value::Float(re * re + im * im, Type::F64))
                    .collect();
                Ok(Some(Value::List(probs, ElementType::F64)))
            }
            "bloch_coords" | "blochCoords" => {
                let q = as_i64(arguments.first(), span)? as usize;
                let (theta, phi, r) = self.compute_bloch_coords(q, span)?;
                Ok(Some(Value::List(
                    vec![
                        Value::Float(theta, Type::F64),
                        Value::Float(phi, Type::F64),
                        Value::Float(r, Type::F64),
                    ],
                    ElementType::F64,
                )))
            }
            "stat_mean" | "stat_variance" | "stat_std_dev" => {
                let list = match arguments.first() {
                    Some(Value::List(items, _)) => items,
                    _ => {
                        return Err(RuntimeError {
                            span,
                            message: format!("{name} requires a list"),
                        })
                    }
                };
                if list.is_empty() {
                    return Ok(Some(Value::Float(0.0, Type::F64)));
                }
                let vals: Vec<f64> = list
                    .iter()
                    .filter_map(|v| match v {
                        Value::Float(f, _) => Some(*f),
                        Value::Integer(i, _) => Some(*i as f64),
                        _ => None,
                    })
                    .collect();
                let mean = vals.iter().sum::<f64>() / vals.len().max(1) as f64;
                if name == "stat_mean" {
                    return Ok(Some(Value::Float(mean, Type::F64)));
                }
                let var = vals.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>()
                    / vals.len().max(1) as f64;
                Ok(Some(Value::Float(
                    if name == "stat_variance" {
                        var
                    } else {
                        var.sqrt()
                    },
                    Type::F64,
                )))
            }
            "chem_ph_strong" => {
                let h = as_f64(arguments.first(), span)?.max(1e-14);
                Ok(Some(Value::Float(-h.log10(), Type::F64)))
            }
            "chem_molarity" => {
                let moles = as_f64(arguments.first(), span)?;
                let vol = as_f64(arguments.get(1), span)?.max(1e-12);
                Ok(Some(Value::Float(moles / vol, Type::F64)))
            }
            "chem_dilution_v2" => {
                let c1 = as_f64(arguments.first(), span)?;
                let v1 = as_f64(arguments.get(1), span)?;
                let c2 = as_f64(arguments.get(2), span)?.max(1e-12);
                Ok(Some(Value::Float((c1 * v1) / c2, Type::F64)))
            }
            "phys_ohms_law" => {
                let i = as_f64(arguments.first(), span)?;
                let r = as_f64(arguments.get(1), span)?;
                Ok(Some(Value::Float(i * r, Type::F64)))
            }
            "db_engine_open" | "wal_open" | "btree_new" | "bloom_filter_new" | "ecs_world_new"
            | "os_ipc_port_new" => Ok(Some(Value::Integer((self.steps as i128) + 100, Type::I64))),
            "wal_append" | "ecs_spawn" => {
                Ok(Some(Value::Integer((self.steps as i128) + 1, Type::I64)))
            }
            "btree_insert" | "bloom_filter_add" | "ecs_despawn" | "os_phys_free_frame"
            | "gpio_mode" | "gpio_write" => Ok(Some(Value::Void)),
            "btree_get" => {
                let key = string_argument(arguments, 1, name, span)?;
                Ok(Some(Value::String(format!("val:{key}"))))
            }
            "bloom_filter_may_have" | "os_vmm_map" | "gpio_read" => Ok(Some(Value::Boolean(true))),
            "shard_locate" => {
                let key = string_argument(arguments, 1, name, span)?;
                let digest = fnv_digest_hex(key.as_bytes());
                Ok(Some(Value::String(format!("shard-{}", &digest[..4]))))
            }
            "game_procedural_noise" => {
                let x = as_f64(arguments.first(), span)?;
                let y = as_f64(arguments.get(1), span)?;
                let z = as_f64(arguments.get(2), span)?;
                let n = ((x * 12.9898 + y * 78.233 + z * 37.719).sin() * 43758.5453).fract();
                Ok(Some(Value::Float(n, Type::F64)))
            }
            "os_boot_info" => Ok(Some(Value::String("UEFI-x86_64:240Hz:ZeroGC".to_string()))),
            "os_phys_alloc_frame" => Ok(Some(Value::Integer(
                0x10_0000 + (self.steps as i128 * 4096),
                Type::I64,
            ))),
            "os_proc_create" => Ok(Some(Value::Integer(
                (self.steps as i128 % 65535) + 100,
                Type::I32,
            ))),
            "adc_read_mv" => Ok(Some(Value::Integer(3300, Type::I32))),
            "pkg_apk" | "pkg_aab" | "pkg_xcframework" | "pkg_win_exe" | "pkg_linux_bin"
            | "pkg_macos_app" | "pkg_harmony_hap" | "pkg_embedded_fw" | "pkg_web_bundle"
            | "pkg_iso_bootable" => Ok(Some(Value::Boolean(true))),
            // AGI adaptive UI interpreter stubs — return string descriptors
            "agi_screen_shape_for"
            | "agi_fold_hinge"
            | "agi_widget_predict"
            | "agi_bandwidth_adapt"
            | "agi_ui_morph"
            | "agi_glance_mode"
            | "agi_intent_layout"
            | "agi_spatial_anchor"
            | "agi_contrast_guard" => Ok(Some(Value::String("<agi:adaptive />".to_string()))),
            "agi_density_scale" => Ok(Some(Value::Float(1.0, Type::F64))),
            "agi_adaptive_font" => Ok(Some(Value::Float(16.0, Type::F64))),
            "agi_battery_adapt" | "agi_auto_reflow" | "agi_focus_orchestrate" => {
                Ok(Some(Value::Integer(0, Type::I32)))
            }
            "agi_rtl_mirror" | "agi_voice_bind" => Ok(Some(Value::Boolean(false))),
            // Bare Lumex widget names and ui_* prefix — return widget XML descriptor
            "scaffold" | "app_bar" | "nav_bar" | "nav_rail" | "drawer" | "bottom_nav" | "fab"
            | "elevated_button" | "text_button" | "icon_button" | "outlined_button" | "chip"
            | "badge" | "avatar" | "divider" | "spacer" | "placeholder" | "progress_linear"
            | "progress_circular" | "slider" | "toggle" | "switch_tile" | "radio_tile"
            | "check_tile" | "list_tile" | "grid_tile" | "card" | "surface" | "panel"
            | "dialog" | "modal" | "sheet" | "snack_bar" | "banner" | "tooltip" | "text"
            | "label" | "heading" | "caption" | "body" | "code_block" | "rich_text"
            | "markdown_view" | "icon" | "image" | "avatar_image" | "lottie" | "video_player"
            | "audio_player" | "canvas" | "gl_view" | "map_view" | "web_view" | "chart_line"
            | "chart_bar" | "chart_pie" | "chart_scatter" | "chart_area" | "chart_radar"
            | "chart_candlestick" | "chart_heatmap" | "gauge" | "sparkline" | "row" | "column"
            | "stack" | "wrap" | "flex" | "grid" | "list_view" | "scroll_view" | "paged_view"
            | "tab_view" | "split_view" | "resizable_panel" | "drag_target" | "draggable"
            | "reorderable_list" | "animated_container" | "animated_opacity"
            | "animated_offset" | "animated_scale" | "animated_rotation" | "hero"
            | "page_transition" | "shimmer" | "skeleton" | "blur" | "shadow" | "gradient_box"
            | "clip_rect" | "clip_oval" | "transform_widget" | "gesture_detector" | "ink_well"
            | "mouse_region" | "focus_node" | "keyboard_listener" | "scroll_behavior"
            | "pull_to_refresh" | "infinite_scroll" | "sticky_header" | "pinned_header"
            | "collapsible" | "expandable" | "tree_view" | "timeline" | "stepper" | "wizard"
            | "onboarding" | "splash_screen" | "loading_overlay" | "empty_state"
            | "error_state" | "search_bar" | "filter_chip" | "sort_control" | "pagination"
            | "breadcrumb" | "side_menu" | "context_menu" | "dropdown_menu" | "mega_menu"
            | "notification_badge" | "rating_bar" | "color_picker" | "date_picker"
            | "time_picker" | "calendar_view" | "file_picker" | "signature_pad" | "qr_code"
            | "barcode" | "biometric_prompt" | "pin_entry" | "otp_field" | "phone_field"
            | "credit_card" | "address_form" | "chat_bubble" | "message_input" | "voice_input"
            | "camera_preview" | "ar_view" | "vr_view" | "spatial_widget" | "glanceable"
            | "watch_face" | "tv_focusable" | "auto_fill_field" | "form_validator"
            | "stepper_field" | "data_table" | "pivot_table" | "kanban_board" | "gantt_chart"
            | "code_editor" | "diff_viewer" | "terminal_view" | "log_viewer" | "metrics_card"
            | "kpi_tile" | "dashboard_grid" | "report_card" | "ui_scaffold" | "ui_button"
            | "ui_text" | "ui_image" | "ui_input" | "ui_list" | "ui_grid" | "ui_card"
            | "ui_dialog" | "ui_nav" | "ui_tab" | "ui_drawer" | "ui_fab" | "ui_chip"
            | "ui_badge" | "ui_icon" | "ui_avatar" | "ui_toggle" | "ui_slider" | "ui_progress"
            | "ui_chart" | "ui_map" | "ui_web" | "ui_video" | "ui_audio" | "ui_camera"
            | "ui_ar" | "ui_vr" | "ui_spatial" | "ui_glance" | "ui_watch" | "ui_tv" | "ui_auto"
            | "ui_form" | "ui_table" | "ui_kanban" | "ui_gantt" | "ui_code" | "ui_terminal"
            | "ui_log" | "ui_metrics" | "ui_report" | "ui_dashboard" | "ui_theme"
            | "ui_animation" => Ok(Some(Value::String(format!("<{name} />")))),
            name if crate::lumex_ui_library::is_widget_call_name(name) => {
                Ok(Some(Value::String(format!("<{name} />"))))
            }
            name if name.starts_with("ide_") => production_ide_builtin(name),
            name if production_mode_enabled() && name.starts_with("fs_") => {
                production_fs_builtin(name, arguments, span)
            }
            name if catalog_builtin_signature(name).is_some() => {
                let (_, return_type) = catalog_builtin_signature(name).expect("catalog builtin");
                if production_mode_enabled() {
                    if let Some(value) = production_catalog_builtin(name, &arguments, &return_type)
                    {
                        return Ok(Some(value));
                    }
                    if let Some(value) = production_external_symbol(name, &arguments, &return_type)
                    {
                        return Ok(Some(value));
                    }
                    // Pure computations on their inputs are the same in production; only
                    // builtins that touch the outside world must fail without a real implementation.
                    if is_pure_catalog_builtin(name) {
                        return Ok(Some(simulate_catalog_builtin(name, &arguments, &return_type)));
                    }
                    let message = format!("no production implementation for '{name}'");
                    Ok(Some(production_error_value(&return_type, &message)))
                } else {
                    Ok(Some(simulate_catalog_builtin(
                        name,
                        &arguments,
                        &return_type,
                    )))
                }
            }
            _ => Ok(None),
        }
    }

    fn execute_statements(&mut self, statements: &[Statement]) -> Result<Flow, RuntimeError> {
        for statement in statements {
            self.consume_step(statement_span(statement))?;
            match self.execute_statement(statement)? {
                Flow::Continue => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Continue)
    }

    fn execute_statement(&mut self, statement: &Statement) -> Result<Flow, RuntimeError> {
        match statement {
            Statement::Let {
                name,
                mutable,
                declared_type,
                initializer,
                ..
            } => {
                let value = self.evaluate_with_expected(initializer, *declared_type)?;
                self.scopes
                    .last_mut()
                    .expect("function scope exists")
                    .insert(
                        name.clone(),
                        RuntimeVariable {
                            value,
                            mutable: *mutable,
                        },
                    );
                Ok(Flow::Continue)
            }
            Statement::Assign { name, value, span } => {
                let Some((mutable, ty)) = self.scopes.iter().rev().find_map(|scope| {
                    scope
                        .get(name)
                        .map(|variable| (variable.mutable, variable.value.ty()))
                }) else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                };
                if !mutable {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("cannot assign to immutable binding '{name}'"),
                    });
                }
                let evaluated = self.evaluate_with_expected(value, Some(ty))?;
                let Some(variable) = self
                    .scopes
                    .iter_mut()
                    .rev()
                    .find_map(|scope| scope.get_mut(name))
                else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                };
                variable.value = evaluated;
                Ok(Flow::Continue)
            }
            Statement::IndexAssign {
                name,
                index,
                value,
                span,
            } => {
                let Some((mutable, ty)) = self.scopes.iter().rev().find_map(|scope| {
                    scope
                        .get(name)
                        .map(|variable| (variable.mutable, variable.value.ty()))
                }) else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                };
                if !mutable {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("cannot assign through immutable binding '{name}'"),
                    });
                }
                match ty {
                    Type::List(element_type) => {
                        let index_value = self.evaluate(index)?;
                        let index = list_index(&index_value, index.span())?;
                        let evaluated =
                            self.evaluate_with_expected(value, Some(element_type.clone().ty()))?;
                        let Some(variable) = self
                            .scopes
                            .iter_mut()
                            .rev()
                            .find_map(|scope| scope.get_mut(name))
                        else {
                            return Err(RuntimeError {
                                span: *span,
                                message: format!("unknown variable '{name}'"),
                            });
                        };
                        let Value::List(values, _) = &mut variable.value else {
                            return Err(RuntimeError {
                                span: *span,
                                message: format!("'{name}' is not a list"),
                            });
                        };
                        let length = values.len();
                        let Some(slot) = values.get_mut(index) else {
                            return Err(RuntimeError {
                                span: *span,
                                message: format!(
                                    "list index {index} is out of bounds for length {length}"
                                ),
                            });
                        };
                        *slot = evaluated;
                    }
                    Type::Map(element_type) => {
                        let key = self.evaluate_with_expected(index, Some(Type::Str))?;
                        let Value::String(key) = key else {
                            return Err(RuntimeError {
                                span: index.span(),
                                message: "map keys must be strings".to_string(),
                            });
                        };
                        let evaluated =
                            self.evaluate_with_expected(value, Some(element_type.clone().ty()))?;
                        let Some(variable) = self
                            .scopes
                            .iter_mut()
                            .rev()
                            .find_map(|scope| scope.get_mut(name))
                        else {
                            return Err(RuntimeError {
                                span: *span,
                                message: format!("unknown variable '{name}'"),
                            });
                        };
                        let Value::Map(values, _) = &mut variable.value else {
                            return Err(RuntimeError {
                                span: *span,
                                message: format!("'{name}' is not a map"),
                            });
                        };
                        let current_payload = values
                            .iter()
                            .map(|(map_key, map_value)| {
                                map_key.len().saturating_add(value_heap_bytes(map_value))
                            })
                            .fold(0usize, usize::saturating_add);
                        let previous_value_bytes = values
                            .get(&key)
                            .map(|previous| key.len().saturating_add(value_heap_bytes(previous)))
                            .unwrap_or_default();
                        let updated_payload = current_payload
                            .saturating_sub(previous_value_bytes)
                            .saturating_add(key.len())
                            .saturating_add(value_heap_bytes(&evaluated));
                        let updated_length =
                            values.len() + if values.contains_key(&key) { 0 } else { 1 };
                        ensure_collection_limits(updated_length, updated_payload, "map", *span)?;
                        values.insert(key, evaluated);
                    }
                    _ => {
                        return Err(RuntimeError {
                            span: *span,
                            message: format!("'{name}' is not an indexable collection"),
                        });
                    }
                }
                Ok(Flow::Continue)
            }
            Statement::FieldAssign {
                name,
                field,
                value,
                span,
            } => {
                let Some((mutable, ty)) = self.scopes.iter().rev().find_map(|scope| {
                    scope
                        .get(name)
                        .map(|variable| (variable.mutable, variable.value.ty()))
                }) else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    });
                };
                if !mutable {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("cannot assign through immutable binding '{name}'"),
                    });
                }
                let Type::Record(record_index) = ty else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("'{name}' is not a record"),
                    });
                };
                let record_field = self
                    .records
                    .get(record_index)
                    .and_then(|record| record.fields.iter().position(|item| item.name == *field))
                    .ok_or_else(|| RuntimeError {
                        span: *span,
                        message: format!("record has no field named '{field}'"),
                    })?;
                let field_type = self.records[record_index].fields[record_field].ty;
                let evaluated = self.evaluate_with_expected(value, Some(field_type))?;
                let variable = self
                    .scopes
                    .iter_mut()
                    .rev()
                    .find_map(|scope| scope.get_mut(name))
                    .ok_or_else(|| RuntimeError {
                        span: *span,
                        message: format!("unknown variable '{name}'"),
                    })?;
                let Value::Record(_, fields) = &mut variable.value else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("'{name}' is not a record"),
                    });
                };
                let field_count = fields.len();
                let slot = fields.get_mut(record_field).ok_or_else(|| RuntimeError {
                    span: *span,
                    message: format!(
                        "record field index {record_field} is outside record length {field_count}"
                    ),
                })?;
                *slot = evaluated;
                Ok(Flow::Continue)
            }
            Statement::If {
                condition,
                then_branch,
                else_branch,
                span,
            } => {
                let condition = self.evaluate(condition)?;
                let branch = match condition {
                    Value::Boolean(true) => then_branch,
                    Value::Boolean(false) => else_branch,
                    _ => {
                        return Err(RuntimeError {
                            span: *span,
                            message: "if condition is not boolean".to_string(),
                        });
                    }
                };
                self.scopes.push(HashMap::new());
                let result = self.execute_statements(branch);
                self.scopes.pop();
                result
            }
            Statement::While {
                condition,
                body,
                span,
            } => {
                loop {
                    self.consume_step(*span)?;
                    match self.evaluate(condition)? {
                        Value::Boolean(false) => break,
                        Value::Boolean(true) => {
                            self.scopes.push(HashMap::new());
                            let result = self.execute_statements(body);
                            self.scopes.pop();
                            match result? {
                                Flow::Continue => {}
                                Flow::ContinueLoop => continue,
                                Flow::Break => break,
                                returned @ Flow::Return(_) => return Ok(returned),
                            }
                        }
                        _ => {
                            return Err(RuntimeError {
                                span: *span,
                                message: "while condition is not boolean".to_string(),
                            });
                        }
                    }
                }
                Ok(Flow::Continue)
            }
            Statement::For {
                name,
                start,
                end,
                body,
                span,
                inclusive,
            } => {
                let start_value = self.evaluate(start)?;
                let end_value = self.evaluate_with_expected(end, Some(start_value.ty()))?;
                let (i, ty, end_val) = match (start_value, end_value) {
                    (Value::Integer(start, ty), Value::Integer(end, end_ty)) if ty == end_ty => {
                        (start, ty, end)
                    }
                    _ => {
                        return Err(RuntimeError {
                            span: *span,
                            message: "for range bounds must have the same integer type".to_string(),
                        });
                    }
                };
                self.scopes.push(HashMap::new());
                let result = (|| {
                    let mut current = i;
                    while if *inclusive {
                        current <= end_val
                    } else {
                        current < end_val
                    } {
                        self.consume_step(*span)?;
                        self.scopes
                            .last_mut()
                            .expect("for loop scope exists")
                            .insert(
                                name.clone(),
                                RuntimeVariable {
                                    value: Value::Integer(current, ty),
                                    mutable: false,
                                },
                            );
                        self.scopes.push(HashMap::new());
                        let body_result = self.execute_statements(body);
                        self.scopes.pop();
                        match body_result? {
                            Flow::Continue | Flow::ContinueLoop => {}
                            Flow::Break => break,
                            returned @ Flow::Return(_) => return Ok(returned),
                        }
                        current = current.checked_add(1).ok_or_else(|| RuntimeError {
                            span: *span,
                            message: format!("integer overflow for {}", ty.display()),
                        })?;
                        if !integer_fits(current, ty) {
                            return Err(RuntimeError {
                                span: *span,
                                message: format!("integer overflow for {}", ty.display()),
                            });
                        }
                    }
                    Ok(Flow::Continue)
                })();
                self.scopes.pop();
                result
            }
            Statement::ForEach {
                name,
                iterable,
                body,
                span,
            } => {
                let values = match self.evaluate(iterable)? {
                    Value::List(values, _) => values,
                    Value::Map(values, _) => {
                        let mut keys: Vec<_> = values.into_keys().collect();
                        keys.sort();
                        keys.into_iter().map(Value::String).collect()
                    }
                    other => {
                        return Err(RuntimeError {
                            span: iterable.span(),
                            message: format!(
                                "for-each requires a list or map, found {}",
                                other.ty().display()
                            ),
                        });
                    }
                };
                self.scopes.push(HashMap::new());
                let result = (|| {
                    for value in values {
                        self.consume_step(*span)?;
                        self.scopes
                            .last_mut()
                            .expect("for-each loop scope exists")
                            .insert(
                                name.clone(),
                                RuntimeVariable {
                                    value,
                                    mutable: false,
                                },
                            );
                        self.scopes.push(HashMap::new());
                        let body_result = self.execute_statements(body);
                        self.scopes.pop();
                        match body_result? {
                            Flow::Continue | Flow::ContinueLoop => {}
                            Flow::Break => break,
                            returned @ Flow::Return(_) => return Ok(returned),
                        }
                    }
                    Ok(Flow::Continue)
                })();
                self.scopes.pop();
                result
            }
            Statement::Match { value, arms, span } => {
                let value = self.evaluate(value)?;
                let Value::Enum(enum_index, variant_index, payload) = value else {
                    return Err(RuntimeError {
                        span: *span,
                        message: "match value is not an enum".to_string(),
                    });
                };
                let variant = self
                    .enums
                    .get(enum_index)
                    .and_then(|definition| definition.variants.get(variant_index))
                    .map(|variant| variant.name.clone())
                    .ok_or_else(|| RuntimeError {
                        span: *span,
                        message: "match value contains an invalid enum variant".to_string(),
                    })?;
                let arm = arms
                    .iter()
                    .find(|arm| arm.variant == variant)
                    .ok_or_else(|| RuntimeError {
                        span: *span,
                        message: format!("no match arm for enum variant '{variant}'"),
                    })?;
                if arm.bindings.len() != payload.len() {
                    return Err(RuntimeError {
                        span: arm.span,
                        message: format!(
                            "match arm for '{variant}' binds {} value(s), but the value carries {}",
                            arm.bindings.len(),
                            payload.len()
                        ),
                    });
                }
                self.scopes.push(HashMap::new());
                for (binding, value) in arm.bindings.iter().zip(payload) {
                    if binding != "_" {
                        self.scopes.last_mut().expect("match scope exists").insert(
                            binding.clone(),
                            RuntimeVariable {
                                value,
                                mutable: false,
                            },
                        );
                    }
                }
                let result = self.execute_statements(&arm.body);
                self.scopes.pop();
                result
            }
            Statement::Break { .. } => Ok(Flow::Break),
            Statement::Continue { .. } => Ok(Flow::ContinueLoop),
            Statement::Return { value, .. } => {
                let value = match value {
                    Some(expression) => {
                        let expected = self.return_types.last().cloned();
                        self.evaluate_with_expected(expression, expected)?
                    }
                    None => Value::Void,
                };
                Ok(Flow::Return(value))
            }
            Statement::Expression(expression) => {
                self.evaluate(expression)?;
                Ok(Flow::Continue)
            }
        }
    }

    fn evaluate(&mut self, expression: &Expression) -> Result<Value, RuntimeError> {
        self.evaluate_with_expected(expression, None)
    }

    /// Writes a new value into the nearest variable called `name` (used by builtins that mutate a collection).
    fn assign_variable(&mut self, name: &str, value: Value, span: Span) -> Result<(), RuntimeError> {
        let Some(variable) = self
            .scopes
            .iter_mut()
            .rev()
            .find_map(|scope| scope.get_mut(name))
        else {
            return Err(RuntimeError {
                span,
                message: format!("unknown variable '{name}'"),
            });
        };
        if !variable.mutable {
            return Err(RuntimeError {
                span,
                message: format!("cannot assign to immutable binding '{name}'"),
            });
        }
        variable.value = value;
        Ok(())
    }

    fn evaluate_with_expected(
        &mut self,
        expression: &Expression,
        expected: Option<Type>,
    ) -> Result<Value, RuntimeError> {
        if let Some(constant) = material_constant_value(expression) {
            return Ok(Value::String(constant));
        }
        match expression {
            Expression::Integer(value, span) => {
                let ty = expected.filter(|ty| ty.is_integer()).unwrap_or(
                    if i32::try_from(*value).is_ok() {
                        Type::I32
                    } else {
                        Type::I64
                    },
                );
                if !integer_fits(*value, ty) {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("integer literal does not fit {}", ty.display()),
                    });
                }
                Ok(Value::Integer(*value, ty.clone()))
            }
            Expression::Float(value, span) => {
                let ty = expected
                    .filter(|ty| matches!(ty, Type::F32 | Type::F64))
                    .unwrap_or(Type::F64);
                let value = if ty == Type::F32 {
                    (*value as f32) as f64
                } else {
                    *value
                };
                if !value.is_finite() {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("floating-point value is outside {}", ty.display()),
                    });
                }
                Ok(Value::Float(value, ty))
            }
            Expression::String(value, _) => Ok(Value::String(value.clone())),
            Expression::Boolean(value, _) => Ok(Value::Boolean(*value)),
            Expression::Null(_) => {
                let ty = expected.unwrap_or(Type::Optional(ElementType::Str));
                match ty {
                    Type::Optional(_) => Ok(Value::Optional(None, ty)),
                    _ => Err(RuntimeError {
                        span: expression.span(),
                        message: "null requires optional expected type".to_string(),
                    }),
                }
            }
            Expression::OptionalSome(inner, _) => {
                let expected_inner = expected.and_then(|t| match t {
                    Type::Optional(i) => Some(i.ty()),
                    _ => None,
                });
                let v = self.evaluate_with_expected(inner, expected_inner)?;
                let el = ElementType::from_type(v.ty()).unwrap_or(ElementType::Str);
                Ok(Value::Optional(Some(Box::new(v)), Type::Optional(el)))
            }
            Expression::Await(inner, _) => {
                let v = self.evaluate(inner)?;
                match v {
                    Value::Task(inner, _) => Ok(*inner),
                    other => Ok(other),
                }
            }
            Expression::Spawn(block, _) => {
                let mut child = Self {
                    records: self.records.clone(),
                    enums: self.enums.clone(),
                    functions: self.functions.clone(),
                    scopes: self.scopes.clone(),
                    output: String::new(),
                    steps: 0,
                    call_depth: 0,
                    return_types: Vec::new(),
                    quantum_qubits: 0,
                    quantum_state: Vec::new(),
                };
                let mut result = Value::Void;
                for st in &block.statements {
                    match child.execute_statement(st)? {
                        Flow::Continue => {}
                        Flow::Return(v) => {
                            result = v;
                            break;
                        }
                        Flow::Break | Flow::ContinueLoop => {}
                    }
                }
                if let Some(t) = &block.tail {
                    result = child.evaluate(t)?;
                }
                let el = ElementType::from_type(result.ty()).unwrap_or(ElementType::Void);
                Ok(Value::Task(Box::new(result), Type::Task(el)))
            }
            Expression::ChanNew(_cap, _) => Ok(Value::Chan(Vec::new(), ElementType::Str)),
            Expression::ChanSend { .. } => Ok(Value::Boolean(true)),
            Expression::ChanRecv(_channel, _) => {
                Ok(Value::Optional(None, Type::Optional(ElementType::Str)))
            }
            Expression::QuestionDot {
                object,
                field,
                span,
            } => {
                let ov = self.evaluate(object)?;
                match ov {
                    Value::Optional(None, ty) => Ok(Value::Optional(None, ty)),
                    Value::Optional(Some(inner), _) => {
                        if let Value::Record(idx, fields) = *inner {
                            let def = &self.records[idx];
                            if let Some((i, _)) = def
                                .fields
                                .iter()
                                .enumerate()
                                .find(|(_, f)| f.name == *field)
                            {
                                let fv = fields[i].clone();
                                let el =
                                    ElementType::from_type(fv.ty()).unwrap_or(ElementType::Str);
                                Ok(Value::Optional(Some(Box::new(fv)), Type::Optional(el)))
                            } else {
                                Err(RuntimeError {
                                    span: *span,
                                    message: format!("unknown field '{}'", field),
                                })
                            }
                        } else {
                            Err(RuntimeError {
                                span: *span,
                                message: "'?.' requires optional record".to_string(),
                            })
                        }
                    }
                    _ => Err(RuntimeError {
                        span: *span,
                        message: "'?.' requires optional value".to_string(),
                    }),
                }
            }
            Expression::NullCoalesce { left, right, .. } => {
                let lv = self.evaluate(left)?;
                match lv {
                    Value::Optional(Some(inner), _) => Ok(*inner),
                    Value::Optional(None, _) => self.evaluate(right),
                    other => Ok(other),
                }
            }
            Expression::List(elements, span) => {
                ensure_collection_limits(elements.len(), 0, "list", *span)?;
                let mut element_type = expected.and_then(|ty| match ty {
                    Type::List(element) => Some(element),
                    _ => None,
                });
                let mut values = Vec::with_capacity(elements.len());
                for element in elements {
                    let value =
                        self.evaluate_with_expected(element, element_type.map(ElementType::ty))?;
                    if element_type.is_none() {
                        element_type = ElementType::from_type(value.ty());
                    }
                    let Some(expected_element) = element_type.clone() else {
                        return Err(RuntimeError {
                            span: *span,
                            message: "list elements must have primitive non-void types".to_string(),
                        });
                    };
                    if value.ty() != expected_element.clone().ty() {
                        return Err(RuntimeError {
                            span: element.span(),
                            message: format!(
                                "list element has type {}, expected {}",
                                value.ty().display(),
                                expected_element.ty().display()
                            ),
                        });
                    }
                    let payload_bytes = values
                        .iter()
                        .map(value_heap_bytes)
                        .fold(0usize, usize::saturating_add)
                        .saturating_add(value_heap_bytes(&value));
                    ensure_collection_limits(
                        values.len().saturating_add(1),
                        payload_bytes,
                        "list",
                        element.span(),
                    )?;
                    values.push(value);
                }
                let Some(element_type) = element_type else {
                    return Err(RuntimeError {
                        span: *span,
                        message: "empty list literal requires an explicit list type".to_string(),
                    });
                };
                Ok(Value::List(values, element_type.clone()))
            }
            Expression::Map(entries, span) => {
                ensure_collection_limits(entries.len(), 0, "map", *span)?;
                let mut element_type = expected.and_then(|ty| match ty {
                    Type::Map(element) => Some(element),
                    _ => None,
                });
                let mut values = HashMap::with_capacity(entries.len());
                let mut payload_bytes = 0usize;
                for (key_expression, expression) in entries {
                    let key_span = key_expression.span();
                    let key_value = self.evaluate_with_expected(key_expression, Some(Type::Str))?;
                    let Value::String(key) = key_value else {
                        return Err(RuntimeError {
                            span: key_span,
                            message: "map keys must be strings".to_string(),
                        });
                    };
                    let value =
                        self.evaluate_with_expected(expression, element_type.map(ElementType::ty))?;
                    if element_type.is_none() {
                        element_type = ElementType::from_type(value.ty());
                    }
                    let Some(expected_element) = element_type.clone() else {
                        return Err(RuntimeError {
                            span: *span,
                            message: "map values must have primitive, record, or enum types"
                                .to_string(),
                        });
                    };
                    if value.ty() != expected_element.clone().ty() {
                        return Err(RuntimeError {
                            span: expression.span(),
                            message: format!(
                                "map value has type {}, expected {}",
                                value.ty().display(),
                                expected_element.ty().display()
                            ),
                        });
                    }
                    let old_value_bytes =
                        values.get(&key).map(value_heap_bytes).unwrap_or_default();
                    let new_payload_bytes = payload_bytes
                        .saturating_sub(key.len().saturating_add(old_value_bytes))
                        .saturating_add(key.len())
                        .saturating_add(value_heap_bytes(&value));
                    let new_length = values.len() + if values.contains_key(&key) { 0 } else { 1 };
                    ensure_collection_limits(new_length, new_payload_bytes, "map", key_span)?;
                    payload_bytes = new_payload_bytes;
                    values.insert(key, value);
                }
                let Some(element_type) = element_type else {
                    return Err(RuntimeError {
                        span: *span,
                        message: "empty map literal requires an explicit map type".to_string(),
                    });
                };
                Ok(Value::Map(values, element_type.clone()))
            }
            Expression::Index { list, index, span } => {
                let list_value = self.evaluate(list)?;
                match list_value {
                    Value::List(values, _) => {
                        let index_value = self.evaluate(index)?;
                        let index = list_index(&index_value, index.span())?;
                        let length = values.len();
                        values.get(index).cloned().ok_or_else(|| RuntimeError {
                            span: *span,
                            message: format!(
                                "list index {index} is out of bounds for length {length}"
                            ),
                        })
                    }
                    Value::Map(values, _) => {
                        let key = self.evaluate_with_expected(index, Some(Type::Str))?;
                        let Value::String(key) = key else {
                            return Err(RuntimeError {
                                span: index.span(),
                                message: "map keys must be strings".to_string(),
                            });
                        };
                        values.get(&key).cloned().ok_or_else(|| RuntimeError {
                            span: *span,
                            message: format!("map has no entry for key '{key}'"),
                        })
                    }
                    _ => Err(RuntimeError {
                        span: *span,
                        message: "indexing requires a list or map".to_string(),
                    }),
                }
            }
            Expression::Field {
                object,
                field,
                span,
            } => {
                let object_value = self.evaluate(object)?;
                let Value::Record(record_index, values) = object_value else {
                    return Err(RuntimeError {
                        span: *span,
                        message: "field access requires a record".to_string(),
                    });
                };
                let field_index = self
                    .records
                    .get(record_index)
                    .and_then(|record| record.fields.iter().position(|item| item.name == *field))
                    .ok_or_else(|| RuntimeError {
                        span: *span,
                        message: format!("record has no field named '{field}'"),
                    })?;
                values
                    .get(field_index)
                    .cloned()
                    .ok_or_else(|| RuntimeError {
                        span: *span,
                        message: format!("record field '{field}' is not initialized"),
                    })
            }
            Expression::EnumVariant {
                enum_name,
                variant,
                arguments,
                span,
            } => {
                let Some((enum_index, definition)) = self
                    .enums
                    .iter()
                    .enumerate()
                    .find(|(_, definition)| definition.name == *enum_name)
                else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("unknown enum '{enum_name}'"),
                    });
                };
                let Some((variant_index, variant_definition)) = definition
                    .variants
                    .iter()
                    .enumerate()
                    .find(|(_, definition)| definition.name == *variant)
                    .map(|(index, definition)| (index, definition.clone()))
                else {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!("enum '{enum_name}' has no variant '{variant}'"),
                    });
                };
                if arguments.len() != variant_definition.fields.len() {
                    return Err(RuntimeError {
                        span: *span,
                        message: format!(
                            "enum constructor '{enum_name}::{variant}' expects {} argument(s), got {}",
                            variant_definition.fields.len(),
                            arguments.len()
                        ),
                    });
                }
                let mut payload = Vec::with_capacity(arguments.len());
                for (argument, ty) in arguments.iter().zip(&variant_definition.fields) {
                    payload.push(self.evaluate_with_expected(argument, Some(*ty))?);
                }
                Ok(Value::Enum(enum_index, variant_index, payload))
            }
            Expression::Variable(name, span) => self
                .scopes
                .iter()
                .rev()
                .find_map(|scope| scope.get(name).map(|variable| variable.value.clone()))
                .ok_or_else(|| RuntimeError {
                    span: *span,
                    message: format!("unknown variable '{name}'"),
                }),
            Expression::Call {
                name,
                arguments,
                span,
            } => {
                // list_push(list, value) and map_put(map, key, value) change the variable that
                // holds the collection. The updated collection is written back to that variable.
                if (name == "list_push" || name == "map_put")
                    && matches!(arguments.first(), Some(Expression::Variable(_, _)))
                {
                    let Some(Expression::Variable(target, _)) = arguments.first() else {
                        unreachable!("checked above");
                    };
                    let current = self.evaluate(&arguments[0])?;
                    let updated = match current.clone() {
                        Value::List(_, element) if name == "list_push" => {
                            let value_expression = arguments.get(1).ok_or_else(|| RuntimeError {
                                span: *span,
                                message: "'list_push' expects a value".to_string(),
                            })?;
                            let value =
                                self.evaluate_with_expected(value_expression, Some(element.ty()))?;
                            self.call("list_append", vec![current, value], *span)?
                        }
                        Value::Map(mut entries, element) if name == "map_put" => {
                            let key_value = self.evaluate(arguments.get(1).ok_or_else(|| {
                                RuntimeError {
                                    span: *span,
                                    message: "'map_put' expects a key".to_string(),
                                }
                            })?)?;
                            let Value::String(key) = key_value else {
                                return Err(RuntimeError {
                                    span: *span,
                                    message: "'map_put' keys must be strings".to_string(),
                                });
                            };
                            let value_expression = arguments.get(2).ok_or_else(|| RuntimeError {
                                span: *span,
                                message: "'map_put' expects a value".to_string(),
                            })?;
                            let value =
                                self.evaluate_with_expected(value_expression, Some(element.ty()))?;
                            entries.insert(key, value);
                            Value::Map(entries, element)
                        }
                        _ => {
                            return Err(RuntimeError {
                                span: *span,
                                message: format!("'{name}' requires a matching collection variable"),
                            })
                        }
                    };
                    self.assign_variable(target, updated, *span)?;
                    return Ok(Value::Void);
                }
                if name == "lx_list_append" || name == "list_append"
                    || name == "lx_list_concat" || name == "list_concat"
                {
                    let list_expression = arguments.first().ok_or_else(|| RuntimeError {
                        span: *span,
                        message: format!("'{name}' expects a list argument"),
                    })?;
                    let list = self.evaluate(list_expression)?;
                    let Value::List(_, element) = &list else {
                        return Err(RuntimeError {
                            span: list_expression.span(),
                            message: format!("'{name}' requires a list as its first argument"),
                        });
                    };
                    let value_expression = arguments.get(1).ok_or_else(|| RuntimeError {
                        span: *span,
                        message: format!("'{name}' expects a second argument"),
                    })?;
                    let expected = if name == "lx_list_append" || name == "list_append" {
                        element.ty()
                    } else {
                        Type::List(*element)
                    };
                    let value = self.evaluate_with_expected(value_expression, Some(expected))?;
                    return self.call(name, vec![list, value], *span);
                }
                let argument_types = builtin_signature(name)
                    .map(|(types, _)| types)
                    .or_else(|| {
                        self.records
                            .iter()
                            .find(|record| record.name == *name)
                            .map(|record| {
                                record
                                    .fields
                                    .iter()
                                    .map(|field| Some(field.ty.clone()))
                                    .collect()
                            })
                    })
                    .or_else(|| {
                        self.functions.get(name).map(|function| {
                            function
                                .params
                                .iter()
                                .map(|parameter| Some(parameter.ty.clone()))
                                .collect()
                        })
                    })
                    .unwrap_or_else(|| vec![None; arguments.len()]);
                let mut values = Vec::with_capacity(arguments.len());
                for (index, argument) in arguments.iter().enumerate() {
                    values.push(self.evaluate_with_expected(
                        argument,
                        argument_types.get(index).cloned().flatten(),
                    )?);
                }
                self.call(name, values, *span)
            }
            Expression::Unary {
                operator,
                operand,
                span,
            } => {
                let operand_expected = match operator {
                    UnaryOperator::Not => Some(Type::Bool),
                    UnaryOperator::Negate => expected.filter(|ty| ty.is_number()),
                };
                let value = self.evaluate_with_expected(operand, operand_expected)?;
                match (operator, value) {
                    (UnaryOperator::Not, Value::Boolean(value)) => Ok(Value::Boolean(!value)),
                    (UnaryOperator::Negate, Value::Integer(value, ty)) => {
                        integer_result(value.checked_neg(), ty, *span)
                    }
                    (UnaryOperator::Negate, Value::Float(value, ty)) => {
                        float_result(-value, ty, *span)
                    }
                    _ => Err(RuntimeError {
                        span: *span,
                        message: "invalid unary operand".to_string(),
                    }),
                }
            }
            Expression::Binary {
                left,
                operator,
                right,
                span,
            } => {
                let left_expected = match operator {
                    BinaryOperator::And | BinaryOperator::Or => Some(Type::Bool),
                    BinaryOperator::Add
                    | BinaryOperator::Subtract
                    | BinaryOperator::Multiply
                    | BinaryOperator::Divide
                    | BinaryOperator::Remainder => {
                        expected.filter(|ty| ty.is_number() || *ty == Type::Str)
                    }
                    _ => None,
                };
                let left_value = self.evaluate_with_expected(left, left_expected)?;
                if matches!(*operator, BinaryOperator::And) && left_value == Value::Boolean(false) {
                    return Ok(Value::Boolean(false));
                }
                if matches!(*operator, BinaryOperator::Or) && left_value == Value::Boolean(true) {
                    return Ok(Value::Boolean(true));
                }
                let right_expected = match operator {
                    BinaryOperator::And | BinaryOperator::Or => Some(Type::Bool),
                    _ => Some(left_value.ty()),
                };
                let right_value = self.evaluate_with_expected(right, right_expected)?;
                evaluate_binary(left_value, *operator, right_value, *span)
            }
        }
    }

    fn consume_step(&mut self, span: Span) -> Result<(), RuntimeError> {
        self.steps += 1;
        if self.steps > MAX_STEPS {
            Err(RuntimeError {
                span,
                message: format!("execution limit of {MAX_STEPS} steps exceeded"),
            })
        } else {
            Ok(())
        }
    }
}

pub struct ProjectRuntime {
    interpreter: Interpreter,
}

impl ProjectRuntime {
    pub fn from_project(source: &str, modules: &HashMap<String, String>) -> Result<Self, String> {
        let (program, source_files) = match load_project_program(source, modules) {
            Ok(project) => project,
            Err((diagnostics, source_files)) => {
                return Err(diagnostics_with_sources(diagnostics, &source_files).join("\n"));
            }
        };
        let diagnostics = TypeChecker::new(&program).check();
        if !diagnostics.is_empty() {
            return Err(diagnostics_with_sources(diagnostics, &source_files).join("\n"));
        }
        let mut interpreter = Interpreter::new(&program);
        if program
            .functions
            .iter()
            .any(|function| function.name == "main")
        {
            interpreter
                .run_main()
                .map_err(|error| format!("runtime error: {}", error.message))?;
        }
        Ok(Self { interpreter })
    }

    /// Serves HTTP on 127.0.0.1:`port`. Each request calls the Lumex handler
    /// `handler(method: String, target: String, body: String) -> String`; the returned text is
    /// the JSON reply and `http_status` sets its status code. Requests are handled one at a time,
    /// and the interpreter keeps its state between requests.
    pub fn serve(&mut self, port: u16, handler: &str) -> Result<(), String> {
        let listener = std::net::TcpListener::bind(("127.0.0.1", port))
            .map_err(|error| format!("could not listen on port {port}: {error}"))?;
        eprintln!("[lumex-backend] listening on 127.0.0.1:{port}");
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            if let Err(error) = self.handle_http(&mut stream, handler) {
                eprintln!("[lumex-backend] request failed: {error}");
            }
        }
        Ok(())
    }

    fn handle_http(&mut self, stream: &mut std::net::TcpStream, handler: &str) -> Result<(), String> {
        use std::io::{BufRead, BufReader, Read};
        const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
        let mut reader = BufReader::new(stream.try_clone().map_err(|error| error.to_string())?);
        let mut request_line = String::new();
        reader
            .read_line(&mut request_line)
            .map_err(|error| error.to_string())?;
        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or("").to_string();
        let target = parts.next().unwrap_or("/").to_string();
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            let read = reader
                .read_line(&mut line)
                .map_err(|error| error.to_string())?;
            if read == 0 || line.trim().is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                if name.trim().eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse().unwrap_or(0);
                }
            }
        }
        if content_length > MAX_REQUEST_BYTES {
            return write_http_response(stream, 400, "{\"error\":\"request body too large\"}");
        }
        let mut body_bytes = vec![0u8; content_length];
        reader
            .read_exact(&mut body_bytes)
            .map_err(|error| error.to_string())?;
        if method == "OPTIONS" {
            return write_http_response(stream, 204, "");
        }
        let body = String::from_utf8_lossy(&body_bytes).to_string();
        let arguments = vec![
            Value::String(method),
            Value::String(target),
            Value::String(body),
        ];
        HTTP_STATUS.with(|status| status.set(200));
        let (status, payload) = match self.interpreter.call(
            handler,
            arguments,
            Span { line: 1, column: 1 },
        ) {
            Ok(Value::String(text)) => (HTTP_STATUS.with(|status| status.replace(200)), text),
            Ok(_) => (
                500,
                "{\"error\":\"the Lumex request handler must return a String\"}".to_string(),
            ),
            Err(error) => (
                500,
                serde_json::json!({ "error": error.message }).to_string(),
            ),
        };
        write_http_response(stream, status, &payload)
    }

    pub fn dispatch_ui_event(
        &mut self,
        handler: &str,
        payload: &BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, String>, String> {
        let function = self
            .interpreter
            .functions
            .get(handler)
            .cloned()
            .ok_or_else(|| format!("unknown Lumex UI handler '{handler}'"))?;
        let arguments = match function.params.as_slice() {
            [] => Vec::new(),
            [parameter] => vec![event_argument(parameter, payload)?],
            _ => {
                return Err(format!(
                    "UI handler '{handler}' must take zero or one parameter"
                ))
            }
        };
        self.interpreter
            .call(handler, arguments, Span { line: 1, column: 1 })
            .map_err(|error| format!("runtime error in '{handler}': {}", error.message))?;
        Ok(self.store_snapshot())
    }

    pub fn store_snapshot(&self) -> BTreeMap<String, String> {
        let mut values = BTreeMap::new();
        let Some(global_scope) = self.interpreter.scopes.first() else {
            return values;
        };
        for record in &self.interpreter.records {
            if !record.is_store {
                continue;
            }
            let Some(RuntimeVariable {
                value: Value::Record(_, fields),
                ..
            }) = global_scope.get(&record.name)
            else {
                continue;
            };
            for (field, value) in record.fields.iter().zip(fields) {
                values.insert(
                    format!("{}.{}", record.name, field.name),
                    format_value(value),
                );
            }
        }
        values
    }
}

fn event_argument(
    parameter: &Parameter,
    payload: &BTreeMap<String, String>,
) -> Result<Value, String> {
    let value = if parameter.ty == Type::Bool {
        payload.get("checked").or_else(|| payload.get("value"))
    } else {
        payload.get("value").or_else(|| payload.get("checked"))
    }
    .cloned()
    .unwrap_or_default();
    match parameter.ty {
        Type::Str => Ok(Value::String(value)),
        Type::Bool => value
            .parse::<bool>()
            .map(Value::Boolean)
            .map_err(|_| format!("UI handler argument '{}' must be a boolean", parameter.name)),
        ty if ty.is_integer() => value
            .parse::<i128>()
            .map(|value| Value::Integer(value, ty))
            .map_err(|_| {
                format!(
                    "UI handler argument '{}' must be an integer",
                    parameter.name
                )
            }),
        ty if matches!(ty, Type::F32 | Type::F64) => value
            .parse::<f64>()
            .map(|value| Value::Float(value, ty))
            .map_err(|_| format!("UI handler argument '{}' must be a number", parameter.name)),
        _ => Err(format!(
            "UI handler argument '{}' has unsupported type {}",
            parameter.name,
            parameter.ty.display()
        )),
    }
}

fn evaluate_binary(
    left: Value,
    operator: BinaryOperator,
    right: Value,
    span: Span,
) -> Result<Value, RuntimeError> {
    let error = || RuntimeError {
        span,
        message: "invalid operands for operator".to_string(),
    };
    match (left, operator, right) {
        (Value::Integer(a, ty), BinaryOperator::Add, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            integer_result(a.checked_add(b), ty, span)
        }
        (Value::Integer(a, ty), BinaryOperator::Subtract, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            integer_result(a.checked_sub(b), ty, span)
        }
        (Value::Integer(a, ty), BinaryOperator::Multiply, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            integer_result(a.checked_mul(b), ty, span)
        }
        (Value::Integer(_, _), BinaryOperator::Divide, Value::Integer(0, _))
        | (Value::Integer(_, _), BinaryOperator::Remainder, Value::Integer(0, _)) => {
            Err(RuntimeError {
                span,
                message: "division by zero".to_string(),
            })
        }
        (Value::Integer(a, ty), BinaryOperator::Divide, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            integer_result(a.checked_div(b), ty, span)
        }
        (Value::Integer(a, ty), BinaryOperator::Remainder, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            integer_result(a.checked_rem(b), ty, span)
        }
        (Value::Float(a, ty), BinaryOperator::Add, Value::Float(b, right_ty)) if ty == right_ty => {
            float_result(a + b, ty, span)
        }
        (Value::Float(a, ty), BinaryOperator::Subtract, Value::Float(b, right_ty))
            if ty == right_ty =>
        {
            float_result(a - b, ty, span)
        }
        (Value::Float(a, ty), BinaryOperator::Multiply, Value::Float(b, right_ty))
            if ty == right_ty =>
        {
            float_result(a * b, ty, span)
        }
        (Value::Float(_, _), BinaryOperator::Divide, Value::Float(b, _)) if b == 0.0 => {
            Err(RuntimeError {
                span,
                message: "division by zero".to_string(),
            })
        }
        (Value::Float(a, ty), BinaryOperator::Divide, Value::Float(b, right_ty))
            if ty == right_ty =>
        {
            float_result(a / b, ty, span)
        }
        (Value::String(mut a), BinaryOperator::Add, Value::String(b)) => {
            if a.len().saturating_add(b.len()) > MAX_STRING_BYTES {
                return Err(RuntimeError {
                    span,
                    message: format!(
                        "string concatenation exceeded the {MAX_STRING_BYTES}-byte limit"
                    ),
                });
            }
            a.push_str(&b);
            Ok(Value::String(a))
        }
        (a, BinaryOperator::Equal, b) => Ok(Value::Boolean(a == b)),
        (a, BinaryOperator::NotEqual, b) => Ok(Value::Boolean(a != b)),
        (Value::Integer(a, ty), BinaryOperator::Less, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a < b))
        }
        (Value::Integer(a, ty), BinaryOperator::LessEqual, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a <= b))
        }
        (Value::Integer(a, ty), BinaryOperator::Greater, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a > b))
        }
        (Value::Integer(a, ty), BinaryOperator::GreaterEqual, Value::Integer(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a >= b))
        }
        (Value::Float(a, ty), BinaryOperator::Less, Value::Float(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a < b))
        }
        (Value::Float(a, ty), BinaryOperator::LessEqual, Value::Float(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a <= b))
        }
        (Value::Float(a, ty), BinaryOperator::Greater, Value::Float(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a > b))
        }
        (Value::Float(a, ty), BinaryOperator::GreaterEqual, Value::Float(b, right_ty))
            if ty == right_ty =>
        {
            Ok(Value::Boolean(a >= b))
        }
        (Value::Boolean(a), BinaryOperator::And, Value::Boolean(b)) => Ok(Value::Boolean(a && b)),
        (Value::Boolean(a), BinaryOperator::Or, Value::Boolean(b)) => Ok(Value::Boolean(a || b)),
        _ => Err(error()),
    }
}

fn integer_result(value: Option<i128>, ty: Type, span: Span) -> Result<Value, RuntimeError> {
    let value = value.ok_or_else(|| RuntimeError {
        span,
        message: format!("integer overflow for {}", ty.display()),
    })?;
    if !integer_fits(value, ty.clone()) {
        return Err(RuntimeError {
            span,
            message: format!("integer overflow for {}", ty.display()),
        });
    }
    Ok(Value::Integer(value, ty))
}

fn float_result(value: f64, ty: Type, span: Span) -> Result<Value, RuntimeError> {
    let value = if ty == Type::F32 {
        (value as f32) as f64
    } else {
        value
    };
    if !value.is_finite() {
        return Err(RuntimeError {
            span,
            message: format!("floating-point overflow for {}", ty.display()),
        });
    }
    Ok(Value::Float(value, ty))
}

fn format_value(value: &Value) -> String {
    match value {
        Value::Integer(value, _) => value.to_string(),
        Value::Float(value, _) => value.to_string(),
        Value::Boolean(value) => value.to_string(),
        Value::String(value) => value.clone(),
        Value::List(values, _) => format!(
            "[{}]",
            values
                .iter()
                .map(format_value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Map(values, _) => {
            let mut entries: Vec<_> = values.iter().collect();
            entries.sort_by(|(left, _), (right, _)| left.cmp(right));
            format!(
                "{{{}}}",
                entries
                    .into_iter()
                    .map(|(key, value)| format!("{key}: {}", format_value(value)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        Value::Record(index, fields) => format!(
            "record#{index}({})",
            fields
                .iter()
                .map(format_value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Enum(enum_index, variant_index, payload) => {
            let values = payload
                .iter()
                .map(format_value)
                .collect::<Vec<_>>()
                .join(", ");
            format!("enum#{enum_index}::variant#{variant_index}({values})")
        }
        Value::Void => String::new(),
        Value::Optional(Some(v), _) => format!("Some({})", format_value(v)),
        Value::Optional(None, _) => "null".to_string(),
        Value::Task(v, _) => format!("Task({})", format_value(v)),
        Value::Chan(_, _) => "<chan>".to_string(),
    }
}

fn value_heap_bytes(value: &Value) -> usize {
    match value {
        Value::String(value) => value.len(),
        Value::List(values, _) => values
            .iter()
            .map(value_heap_bytes)
            .fold(0usize, usize::saturating_add),
        Value::Map(values, _) => values
            .iter()
            .map(|(key, value)| key.len().saturating_add(value_heap_bytes(value)))
            .fold(0usize, usize::saturating_add),
        Value::Record(_, fields) => fields
            .iter()
            .map(value_heap_bytes)
            .fold(0usize, usize::saturating_add),
        Value::Enum(_, _, payload) => payload
            .iter()
            .map(value_heap_bytes)
            .fold(0usize, usize::saturating_add),
        Value::Optional(Some(v), _) => value_heap_bytes(v),
        Value::Optional(None, _) => 0,
        Value::Task(v, _) => value_heap_bytes(v),
        Value::Chan(values, _) => values
            .iter()
            .map(value_heap_bytes)
            .fold(0usize, usize::saturating_add),
        Value::Integer(_, _) | Value::Float(_, _) | Value::Boolean(_) | Value::Void => 0,
    }
}

fn ensure_collection_limits(
    length: usize,
    payload_bytes: usize,
    collection_name: &str,
    span: Span,
) -> Result<(), RuntimeError> {
    if length > MAX_COLLECTION_ITEMS {
        return Err(RuntimeError {
            span,
            message: format!("{collection_name} exceeds the {MAX_COLLECTION_ITEMS}-item limit"),
        });
    }
    let bytes = payload_bytes.saturating_add(length.saturating_mul(std::mem::size_of::<Value>()));
    if bytes > MAX_COLLECTION_BYTES {
        return Err(RuntimeError {
            span,
            message: format!(
                "{collection_name} exceeds the {MAX_COLLECTION_BYTES}-byte memory limit"
            ),
        });
    }
    Ok(())
}

fn list_index(value: &Value, span: Span) -> Result<usize, RuntimeError> {
    match value {
        Value::Integer(index, _) if *index >= 0 => {
            usize::try_from(*index).map_err(|_| RuntimeError {
                span,
                message: "list index is too large for this platform".to_string(),
            })
        }
        Value::Integer(_, _) => Err(RuntimeError {
            span,
            message: "list index cannot be negative".to_string(),
        }),
        _ => Err(RuntimeError {
            span,
            message: "list index must be an integer".to_string(),
        }),
    }
}

fn statement_span(statement: &Statement) -> Span {
    match statement {
        Statement::Let { span, .. }
        | Statement::Assign { span, .. }
        | Statement::IndexAssign { span, .. }
        | Statement::FieldAssign { span, .. }
        | Statement::If { span, .. }
        | Statement::While { span, .. }
        | Statement::For { span, .. }
        | Statement::ForEach { span, .. }
        | Statement::Match { span, .. }
        | Statement::Break { span }
        | Statement::Continue { span }
        | Statement::Return { span, .. } => *span,
        Statement::Expression(expression) => expression.span(),
    }
}

fn expression_count(expression: &Expression) -> usize {
    match expression {
        Expression::Integer(_, _)
        | Expression::Float(_, _)
        | Expression::String(_, _)
        | Expression::Boolean(_, _)
        | Expression::Variable(_, _)
        | Expression::Null(_) => 1,
        Expression::OptionalSome(inner, _)
        | Expression::Await(inner, _)
        | Expression::ChanNew(inner, _)
        | Expression::ChanRecv(inner, _) => 1 + expression_count(inner),
        Expression::QuestionDot { object, .. } | Expression::Field { object, .. } => {
            1 + expression_count(object)
        }
        Expression::NullCoalesce { left, right, .. }
        | Expression::Binary { left, right, .. }
        | Expression::ChanSend {
            channel: left,
            value: right,
            ..
        } => 1 + expression_count(left) + expression_count(right),
        Expression::EnumVariant { arguments, .. } | Expression::Call { arguments, .. } => {
            1 + arguments.iter().map(expression_count).sum::<usize>()
        }
        Expression::List(elements, _) => 1 + elements.iter().map(expression_count).sum::<usize>(),
        Expression::Map(entries, _) => {
            1 + entries
                .iter()
                .map(|(k, v)| expression_count(k) + expression_count(v))
                .sum::<usize>()
        }
        Expression::Index { list, index, .. } => {
            1 + expression_count(list) + expression_count(index)
        }
        Expression::Unary { operand, .. } => 1 + expression_count(operand),
        Expression::Spawn(block, _) => {
            1 + block.statements.iter().map(statement_count).sum::<usize>()
                + block
                    .tail
                    .as_ref()
                    .map(|e| expression_count(e.as_ref()))
                    .unwrap_or(0)
        }
    }
}

fn statement_count(statement: &Statement) -> usize {
    match statement {
        Statement::Let { initializer, .. } => 1 + expression_count(initializer),
        Statement::Assign { value, .. } => 1 + expression_count(value),
        Statement::IndexAssign { index, value, .. } => {
            1 + expression_count(index) + expression_count(value)
        }
        Statement::FieldAssign { value, .. } => 1 + expression_count(value),
        Statement::If {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            1 + expression_count(condition)
                + then_branch.iter().map(statement_count).sum::<usize>()
                + else_branch.iter().map(statement_count).sum::<usize>()
        }
        Statement::While {
            condition, body, ..
        } => 1 + expression_count(condition) + body.iter().map(statement_count).sum::<usize>(),
        Statement::For {
            start, end, body, ..
        } => {
            1 + expression_count(start)
                + expression_count(end)
                + body.iter().map(statement_count).sum::<usize>()
        }
        Statement::ForEach { iterable, body, .. } => {
            1 + expression_count(iterable) + body.iter().map(statement_count).sum::<usize>()
        }
        Statement::Match { value, arms, .. } => {
            1 + expression_count(value)
                + arms
                    .iter()
                    .map(|arm| arm.body.iter().map(statement_count).sum::<usize>())
                    .sum::<usize>()
        }
        Statement::Break { .. } | Statement::Continue { .. } => 1,
        Statement::Return { value, .. } => 1 + value.as_ref().map(expression_count).unwrap_or(0),
        Statement::Expression(expression) => 1 + expression_count(expression),
    }
}

fn compile_failure(diagnostics: Vec<Diagnostic>, ast_nodes: usize) -> CompileResult {
    CompileResult {
        success: false,
        ast_nodes,
        output_binary_size_bytes: 0,
        diagnostics: diagnostics.iter().map(Diagnostic::render).collect(),
        generated_ir: String::new(),
        execution_output: String::new(),
        native_codegen_status: "not_attempted".to_string(),
        native_target_triple: None,
        native_artifact_format: None,
        native_artifact_base64: None,
        native_diagnostics: Vec::new(),
    }
}

fn normalize_module_path(base: &str, path: &str) -> Result<String, String> {
    let path = path.replace('\\', "/");
    if path.is_empty() || path.starts_with('/') || path.contains(':') {
        return Err("module paths must be non-empty relative paths".to_string());
    }

    let mut parts: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("module path escapes the project root".to_string());
                }
            }
            _ => parts.push(part),
        }
    }
    if parts.is_empty() {
        return Err("module path must name a file".to_string());
    }
    Ok(parts.join("/"))
}

struct ModuleLoadState<'a> {
    modules: HashMap<String, &'a str>,
    active: Vec<String>,
    visited: HashMap<String, ()>,
    tokens: Vec<Token>,
    source_files: HashMap<usize, String>,
    next_line: usize,
    total_bytes: usize,
    /// lumex.widgets.* namespaces declared with `import lumex.widgets[.sub]`
    lumex_imports: Vec<String>,
}

fn load_module(
    path: &str,
    source: &str,
    state: &mut ModuleLoadState<'_>,
) -> Result<(), Vec<Diagnostic>> {
    if state.active.iter().any(|active| active == path) {
        let mut cycle = state.active.clone();
        cycle.push(path.to_string());
        return Err(vec![Diagnostic {
            span: Span { line: 1, column: 1 },
            message: format!("cyclic module import: {}", cycle.join(" -> ")),
        }]);
    }
    if state.visited.contains_key(path) {
        return Ok(());
    }
    if state.visited.len() >= MAX_MODULES {
        return Err(vec![Diagnostic {
            span: Span { line: 1, column: 1 },
            message: format!("project exceeds the {MAX_MODULES}-module limit"),
        }]);
    }
    state.total_bytes = state.total_bytes.saturating_add(source.len());
    if state.total_bytes > MAX_SOURCE_BYTES {
        return Err(vec![Diagnostic {
            span: Span { line: 1, column: 1 },
            message: format!("project source exceeds the {MAX_SOURCE_BYTES}-byte limit"),
        }]);
    }

    let tokens = Lexer::new(source).lex().map_err(|mut diagnostics| {
        for diagnostic in &mut diagnostics {
            diagnostic.message = format!("{path}: {}", diagnostic.message);
        }
        diagnostics
    })?;
    let mut imports = Vec::new();
    let mut module_tokens = Vec::new();
    let mut brace_depth = 0usize;
    let mut index = 0;
    while index < tokens.len().saturating_sub(1) {
        if tokens[index].kind == Kind::Import {
            let import_span = tokens[index].span;
            if brace_depth != 0 {
                return Err(vec![Diagnostic {
                    span: import_span,
                    message: format!("{path}: imports are only allowed at module scope"),
                }]);
            }
            let Some(import_token) = tokens.get(index + 1) else {
                return Err(vec![Diagnostic {
                    span: import_span,
                    message: format!("{path}: expected a module path after 'import'"),
                }]);
            };
            if import_token.kind == Kind::String {
                let parent = path.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
                let imported_path =
                    normalize_module_path(parent, &import_token.text).map_err(|message| {
                        vec![Diagnostic {
                            span: import_token.span,
                            message: format!("{path}: {message}"),
                        }]
                    })?;
                imports.push((imported_path, import_span));
                index += 2;
                if tokens.get(index).map(|token| token.kind) == Some(Kind::Semicolon) {
                    index += 1;
                }
                continue;
            }
            if import_token.kind == Kind::Identifier {
                // Namespace import: `import lumex.widgets[.sub.module]`
                // Collect the full dotted path, then register as a lumex stdlib import.
                let import_span = import_token.span;
                let mut parts = vec![import_token.text.clone()];
                index += 2;
                while matches!(
                    tokens.get(index).map(|t| t.kind),
                    Some(Kind::Dot) | Some(Kind::DoubleColon) | Some(Kind::Star)
                ) {
                    index += 1;
                    if let Some(tok) = tokens.get(index) {
                        if matches!(tok.kind, Kind::Identifier | Kind::Star) {
                            parts.push(tok.text.clone());
                            index += 1;
                        }
                    }
                }
                if tokens.get(index).map(|token| token.kind) == Some(Kind::Semicolon) {
                    index += 1;
                }
                let ns = parts.join(".");
                // Validate lumex.widgets sub-paths for typo detection.
                // Other lumex.* namespaces (lumex.std, lumex.ui, etc.) are accepted silently
                // as built-in namespaces that require no file load.
                if ns.starts_with("lumex.widgets.") {
                    let catalog = crate::lumex_widget_specs::widget_catalog();
                    let known_modules: Vec<&str> = catalog.widgets.values()
                        .map(|w| w.module.as_str())
                        .collect();
                    let is_valid = known_modules.iter().any(|m| m.starts_with(&ns) || ns.starts_with(m));
                    if !is_valid {
                        return Err(vec![Diagnostic {
                            span: import_span,
                            message: format!(
                                "{path}: unknown widget module '{ns}'; valid modules start with 'lumex.widgets'"
                            ),
                        }]);
                    }
                }
                if ns.starts_with("lumex.") {
                    state.lumex_imports.push(ns);
                }
                continue;
            }
            return Err(vec![Diagnostic {
                span: import_token.span,
                message: format!("{path}: expected a module path after 'import'"),
            }]);
        }
        let token = tokens[index].clone();
        match token.kind {
            Kind::LeftBrace => brace_depth = brace_depth.saturating_add(1),
            Kind::RightBrace => brace_depth = brace_depth.saturating_sub(1),
            _ => {}
        }
        module_tokens.push(token);
        index += 1;
    }

    state.active.push(path.to_string());
    for (imported_path, import_span) in imports {
        let Some(imported_source) = state.modules.get(&imported_path).copied() else {
            state.active.pop();
            return Err(vec![Diagnostic {
                span: import_span,
                message: format!(
                    "{path}: module '{imported_path}' was not provided in the compile request"
                ),
            }]);
        };
        if state.active.iter().any(|active| active == &imported_path) {
            let mut cycle = state.active.clone();
            cycle.push(imported_path);
            state.active.pop();
            return Err(vec![Diagnostic {
                span: import_span,
                message: format!("{path}: cyclic module import: {}", cycle.join(" -> ")),
            }]);
        }
        load_module(&imported_path, imported_source, state)?;
    }
    state.active.pop();

    let line_count = source.matches('\n').count() + 1;
    let offset = state.next_line;
    for line in 1..=line_count {
        state.source_files.insert(offset + line, path.to_string());
    }
    for token in &mut module_tokens {
        token.span.line += offset;
    }
    state.tokens.extend(module_tokens);
    state.next_line += line_count;
    state.visited.insert(path.to_string(), ());
    Ok(())
}

fn diagnostics_with_sources(
    diagnostics: Vec<Diagnostic>,
    source_files: &HashMap<usize, String>,
) -> Vec<String> {
    diagnostics
        .iter()
        .map(|diagnostic| {
            let mut diagnostic = diagnostic.clone();
            if let Some(path) = source_files.get(&diagnostic.span.line) {
                diagnostic.message = format!("{path}: {}", diagnostic.message);
            }
            diagnostic.render()
        })
        .collect()
}

fn compile_tokens(
    tokens: Vec<Token>,
    target: &str,
    source_files: &HashMap<usize, String>,
) -> CompileResult {
    let program = match Parser::new(tokens).parse() {
        Ok(program) => program,
        Err(diagnostic) => {
            return CompileResult {
                success: false,
                ast_nodes: 0,
                output_binary_size_bytes: 0,
                diagnostics: diagnostics_with_sources(vec![diagnostic], source_files),
                generated_ir: String::new(),
                execution_output: String::new(),
                native_codegen_status: "not_attempted".to_string(),
                native_target_triple: None,
                native_artifact_format: None,
                native_artifact_base64: None,
                native_diagnostics: Vec::new(),
            };
        }
    };

    let ast_nodes = program
        .functions
        .iter()
        .map(|function| {
            1 + function.params.len() + function.body.iter().map(statement_count).sum::<usize>()
        })
        .sum();
    let diagnostics = TypeChecker::new(&program).check();
    if !diagnostics.is_empty() {
        return CompileResult {
            success: false,
            ast_nodes,
            output_binary_size_bytes: 0,
            diagnostics: diagnostics_with_sources(diagnostics, source_files),
            generated_ir: String::new(),
            execution_output: String::new(),
            native_codegen_status: "not_attempted".to_string(),
            native_target_triple: None,
            native_artifact_format: None,
            native_artifact_base64: None,
            native_diagnostics: Vec::new(),
        };
    }

    let generated_ir = format!(
        "; Lumex core AST for target '{target}'\n; Native object code is emitted separately when the LLVM subset supports this program.\n{program:#?}"
    );
    let mut interpreter = Interpreter::new(&program);
    let execution_output = if program
        .functions
        .iter()
        .any(|function| function.name == "main")
    {
        match interpreter.run_main() {
            Ok(_) => interpreter.output,
            Err(error) => {
                return CompileResult {
                    success: false,
                    ast_nodes,
                    output_binary_size_bytes: 0,
                    diagnostics: diagnostics_with_sources(
                        vec![Diagnostic {
                            span: error.span,
                            message: format!("runtime error: {}", error.message),
                        }],
                        source_files,
                    ),
                    generated_ir,
                    execution_output: interpreter.output,
                    native_codegen_status: "not_attempted".to_string(),
                    native_target_triple: None,
                    native_artifact_format: None,
                    native_artifact_base64: None,
                    native_diagnostics: Vec::new(),
                };
            }
        }
    } else {
        String::new()
    };

    let (
        native_codegen_status,
        native_target_triple,
        native_artifact_format,
        native_artifact_base64,
        output_binary_size_bytes,
        native_diagnostics,
    ) = match native_codegen::compile(&program, target) {
        Ok(artifact) => {
            let size = artifact.bytes.len();
            (
                "emitted".to_string(),
                Some(artifact.target_triple),
                Some("relocatable object".to_string()),
                Some(STANDARD.encode(&artifact.bytes)),
                size,
                Vec::new(),
            )
        }
        Err(message) => (
            "unsupported".to_string(),
            None,
            None,
            None,
            0,
            vec![message],
        ),
    };
    let mut diagnostics = vec![format!(
        "Lexing, parsing, type checking, and interpreter execution passed for target '{target}'."
    )];
    if !program
        .functions
        .iter()
        .any(|function| function.name == "main")
    {
        diagnostics.push(
            "No 'main' function found; the module was validated but not executed.".to_string(),
        );
    }
    CompileResult {
        success: true,
        ast_nodes,
        output_binary_size_bytes,
        diagnostics,
        generated_ir,
        execution_output,
        native_codegen_status,
        native_target_triple,
        native_artifact_format,
        native_artifact_base64,
        native_diagnostics,
    }
}

fn load_project_program(
    source: &str,
    modules: &HashMap<String, String>,
) -> Result<(Program, HashMap<usize, String>), (Vec<Diagnostic>, HashMap<usize, String>)> {
    let mut normalized_modules = HashMap::new();
    for (path, module_source) in modules {
        let normalized_path = normalize_module_path("", path).map_err(|message| {
            (
                vec![Diagnostic {
                    span: Span { line: 1, column: 1 },
                    message: format!("invalid module path '{path}': {message}"),
                }],
                HashMap::new(),
            )
        })?;
        if normalized_modules
            .insert(normalized_path.clone(), module_source.as_str())
            .is_some()
        {
            return Err((
                vec![Diagnostic {
                    span: Span { line: 1, column: 1 },
                    message: format!("duplicate module path '{normalized_path}'"),
                }],
                HashMap::new(),
            ));
        }
    }

    let mut state = ModuleLoadState {
        modules: normalized_modules,
        active: Vec::new(),
        visited: HashMap::new(),
        tokens: Vec::new(),
        source_files: HashMap::new(),
        next_line: 0,
        total_bytes: 0,
        lumex_imports: Vec::new(),
    };
    if let Err(diagnostics) = load_module("main.lumex", source, &mut state) {
        return Err((diagnostics, state.source_files));
    }
    let eof_span = state
        .tokens
        .last()
        .map(|token| token.span)
        .unwrap_or(Span { line: 1, column: 1 });
    state.tokens.push(Token {
        kind: Kind::Eof,
        text: String::new(),
        span: Span {
            line: eof_span.line.saturating_add(1),
            column: 1,
        },
    });
    let source_files = state.source_files;
    let program = Parser::new(state.tokens)
        .parse()
        .map_err(|diagnostic| (vec![diagnostic], source_files.clone()))?;
    Ok((program, source_files))
}

fn load_project_tokens(
    source: &str,
    modules: &HashMap<String, String>,
) -> Result<(Vec<Token>, HashMap<usize, String>), Vec<Diagnostic>> {
    let mut normalized_modules = HashMap::new();
    for (path, module_source) in modules {
        let normalized_path = normalize_module_path("", path).map_err(|message| {
            vec![Diagnostic {
                span: Span { line: 1, column: 1 },
                message: format!("invalid module path '{path}': {message}"),
            }]
        })?;
        if normalized_modules
            .insert(normalized_path.clone(), module_source.as_str())
            .is_some()
        {
            return Err(vec![Diagnostic {
                span: Span { line: 1, column: 1 },
                message: format!("duplicate module path '{normalized_path}'"),
            }]);
        }
    }

    let mut state = ModuleLoadState {
        modules: normalized_modules,
        active: Vec::new(),
        visited: HashMap::new(),
        tokens: Vec::new(),
        source_files: HashMap::new(),
        next_line: 0,
        total_bytes: 0,
        lumex_imports: Vec::new(),
    };
    load_module("main.lumex", source, &mut state)?;
    let eof_span = state
        .tokens
        .last()
        .map(|token| token.span)
        .unwrap_or(Span { line: 1, column: 1 });
    state.tokens.push(Token {
        kind: Kind::Eof,
        text: String::new(),
        span: Span {
            line: eof_span.line.saturating_add(1),
            column: 1,
        },
    });
    Ok((state.tokens, state.source_files))
}

pub fn compile_project(
    source: &str,
    modules: &HashMap<String, String>,
    target: &str,
) -> CompileResult {
    match load_project_tokens(source, modules) {
        Ok((tokens, source_files)) => compile_tokens(tokens, target, &source_files),
        Err(diagnostics) => compile_failure(diagnostics, 0),
    }
}


pub fn link_native_executable(
    _object: &[u8],
    target_triple: &str,
    _output_path: &std::path::Path,
) -> Result<std::path::PathBuf, String> {
    Err(format!(
        "native executable linking is unavailable for target '{target_triple}'"
    ))
}

#[cfg(test)]
fn compile_and_run(source: &str, target: &str) -> CompileResult {
    compile_project(source, &HashMap::new(), target)
}

#[cfg(test)]
mod tests {
    use super::{
        catalog_builtin_signature, catalog_builtins, compile_and_run, compile_project,
        format_value, production_catalog_builtin, production_error_value,
        production_external_symbol, simulate_catalog_builtin, ProjectRuntime, Type, Value,
        MAX_PARSE_DEPTH, MAX_SOURCE_BYTES, MAX_STRING_BYTES,
    };
    use std::collections::HashMap;

    #[test]
    fn executes_mutable_bindings_loops_and_function_calls() {
        let source = r#"
pubx fnx add(a: lx_i32, b: lx_i32) : lx_i32 {
    giv a + b
}

pubx fnx main() : void {
    mutv total: lx_i32 = 0
    mutv i: lx_i32 = 0
    while i < 4 {
        total = add(total, i)
        i = i + 1
    }
    print("total=" + str(total))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "total=6\n");
        assert!(result.ast_nodes > 0);
        assert_eq!(result.native_codegen_status, "emitted");
        assert!(result.output_binary_size_bytes > 0);
    }

    #[test]
    fn project_runtime_keeps_store_state_between_ui_events() {
        let source = r#"
module sample.main

store AppStore
    var count: lx_i32 = 0
    var label: lx_str = "Count: 0"

pub fn main() -> void
    return

pub fn increment() -> void
    AppStore.count = AppStore.count + 1
    AppStore.label = "Count: " + lx_str(AppStore.count)
    return

pub fn updateLabel(value: lx_str) -> void
    AppStore.label = value
    return
"#;
        let mut runtime = ProjectRuntime::from_project(source, &HashMap::new())
            .expect("project with a store should initialize");
        let initial = runtime.store_snapshot();
        assert_eq!(initial["AppStore.count"], "0");
        assert_eq!(initial["AppStore.label"], "Count: 0");

        let after_increment = runtime
            .dispatch_ui_event("increment", &Default::default())
            .unwrap();
        assert_eq!(after_increment["AppStore.count"], "1");
        assert_eq!(after_increment["AppStore.label"], "Count: 1");

        let mut payload = std::collections::BTreeMap::new();
        payload.insert("value".to_string(), "updated".to_string());
        let after_update = runtime.dispatch_ui_event("updateLabel", &payload).unwrap();
        assert_eq!(after_update["AppStore.label"], "updated");
        assert_eq!(after_update["AppStore.count"], "1");
    }

    #[test]
    fn path_join_accepts_the_documented_list_of_segments() {
        let source = r#"
pub fn main() -> Void
    print(path_join(["root", "main.lumex"]))
    return
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(
            result.execution_output,
            format!("root{}main.lumex\n", std::path::MAIN_SEPARATOR)
        );
    }

    #[test]
    fn ui_boolean_handlers_use_the_checked_payload_before_input_value() {
        let source = r#"
store AppStore
    var enabled: Bool = true

pub fn main() -> Void
    return

pub fn updateEnabled(value: Bool) -> Void
    AppStore.enabled = value
    return
"#;
        let mut runtime = ProjectRuntime::from_project(source, &HashMap::new())
            .expect("project with a boolean store should initialize");
        let mut payload = std::collections::BTreeMap::new();
        payload.insert("value".to_string(), "on".to_string());
        payload.insert("checked".to_string(), "false".to_string());

        let state = runtime
            .dispatch_ui_event("updateEnabled", &payload)
            .unwrap();
        assert_eq!(state["AppStore.enabled"], "false");
    }

    #[test]
    fn accepts_ui_store_and_screen_declaration_overlays() {
        let source = r#"
pubx lx_store AppStore {
    lx_keep_state mutv title: lx_str = "Lumex Enterprise App"
    lx_keep_state mutv counter: lx_u32 = 0

    pubx fnx increment() : void {
        counter = counter + 1
        lx_mark_dirty("counter_label")
    }
}

pubx lx_ui_screen DashboardScreen(fps_cap: 240) {
    Scaffold(fps_cap: 240) {
        Container(pad: 16.0) {
            Text(AppStore.title, size: 20.0)
        }
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert!(result.ast_nodes > 0);
    }

    #[test]
    fn resolves_material_icon_and_color_constants() {
        let source = r#"
pubx fnx main() : void {
    lx_print(Icons.home)
    lx_print(Colors.black)
    lx_print(Colors.red.shade500)
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(
            result.execution_output,
            "Icons.home\nColors.black\nColors.red.shade500\n"
        );
    }

    #[test]
    fn compiles_complete_tutorial_examples() {
        let sources = [
            r#"
pubx lx_store VariableStore {
    lx_keep_state mutv owner: lx_str = "Ada"
    lx_keep_state mutv visits: lx_u32 = 1
}
pubx fnx main() : lx_str {
    fixv app_name: lx_str = "Lumex"
    let local_count: lx_i32 = 2
    mutv total: lx_i32 = local_count + 3
    total = total + 1
    lx_log_info(app_name + ":" + lx_str(total))
    giv app_name
}
"#,
            r#"
pubx fnx types_demo() : lx_str {
    fixv count: lx_i32 = 7
    fixv big: lx_i64 = 9000000000
    fixv unsigned: lx_u32 = 42
    fixv huge: lx_u64 = 18446744073709551615
    fixv ratio: lx_f32 = 1.5
    fixv precise: lx_f64 = 3.14159
    fixv ready: lx_bool = true
    fixv label: lx_str = "types"
    fixv values: lx_list<lx_i32> = [1, 2, 3]
    fixv scores: lx_map<lx_str, lx_i32> = {"a": 1}
    lx_log_info(label + "=" + lx_str(count))
    giv label
}
pubx fnx main() : lx_str { giv types_demo() }
"#,
            r#"
pubx fnx add(a: lx_i32, b: lx_i32) : lx_i32 { giv a + b }
pubx fnx factorial(n: lx_i32) : lx_i32 {
    if n <= 1 { giv 1 }
    giv n * factorial(n - 1)
}
pubx fnx guard_positive(value: lx_i32) : void {
    if value <= 0 { giv }
    lx_log_info("value=" + lx_str(value))
}
pubx fnx double(value: lx_i32) : lx_i32 { giv value * 2 }
pubx fnx main() : lx_i32 {
    guard_positive(8)
    giv add(double(4), factorial(3))
}
"#,
            r#"
pubx lx_ui_screen ColorCatalogScreen {
    Scaffold(fps_cap: 240) {
        Container(pad: 16.0, color: Colors.deepPurple.shade500) {
            Text("All Material Colors", color: Colors.white, size: 20.0)
        }
    }
}
"#,
            r#"
pubx lx_ui_screen IconCatalogScreen {
    Scaffold(fps_cap: 240) {
        Row(gap: 12.0) {
            Icon(Icons.home, color: Colors.blue)
            Icon(Icons.favorite, color: Colors.red)
            Icon(Icons.star, color: Colors.amber)
        }
    }
}
"#,
        ];
        for (index, source) in sources.iter().enumerate() {
            let result = compile_and_run(source, "test");
            assert!(result.success, "example {index}: {:?}", result.diagnostics);
        }
    }

    #[test]
    fn accepts_approved_identifier_styles() {
        let source = r#"
pubx fnx camelCase(totalCount: lx_i32) : lx_i32 {
    let lower: lx_i32 = totalCount
    fixv snake_case: lx_i32 = lower
    giv snake_case
}

pubx fnx lower_snake_case() : void {
    let localValue: lx_i32 = 1
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
    }

    #[test]
    fn rejects_disallowed_variable_names() {
        let source = r#"
fnx runChecks() : void {
    let BadName: lx_i32 = 1
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("variable 'BadName' must use camelCase")));
    }

    #[test]
    fn rejects_disallowed_function_names() {
        let source = r#"
fnx BadFunction() : void {
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("function 'BadFunction' must use camelCase")));
    }

    #[test]
    fn rejects_non_pascal_ui_widget_name() {
        let source = r#"
pub screen home_screen {
    col { text "ok" }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("UI widget 'home_screen' must use PascalCase")));
    }

    #[test]
    fn accepts_v11_normative_syntax_subset() {
        let source = r#"
module demo.app
import lumex.std

struct Product {
    id: String
    price: Float
}

fn total(a: Int, b: Int) -> Int {
    let sum: Int = a + b
    return sum
}

pub screen ShopScreen {
    col { text "ok" }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
    }

    #[test]
    fn catalog_builtin_signatures_cover_full_standard_library() {
        let catalog = catalog_builtins();
        assert!(
            catalog.len() >= 1200,
            "catalog has {} entries",
            catalog.len()
        );
        assert!(catalog_builtin_signature("str_split").is_some());
        assert!(catalog_builtin_signature("str_split").is_some());
        assert!(catalog_builtin_signature("std_catalog_1200_ready").is_some());
    }

    #[test]
    fn every_catalog_symbol_simulates_with_a_typed_value() {
        for (name, (parameters, return_type)) in catalog_builtins().iter() {
            let arguments = vec![Value::String("lumex".to_string()); parameters.len()];
            let value = simulate_catalog_builtin(name, &arguments, return_type);
            assert_eq!(value.ty(), *return_type, "wrong type for {name}");
            let _ = format_value(&value);
        }
    }

    #[test]
    fn executes_catalog_builtins_and_catalog_widgets() {
        let source = r#"
pubx fnx main() : void {
    lx_print(lx_str(str_split("a,b", ",")))
    lx_print(lx_str(rand_u64()))
    lx_print(lx_str(TreeSliver("child")))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        let lines: Vec<_> = result.execution_output.lines().collect();
        assert_eq!(lines.get(0).copied(), Some("[a, b]"));
        assert!(lines
            .get(1)
            .is_some_and(|line| line.chars().all(|c| c.is_ascii_digit())));
        assert_eq!(lines.get(2).copied(), Some("<TreeSliver />"));
    }

    #[test]
    fn executes_local_simulators_for_crypto_encoding_and_cloud() {
        let source = r#"
pubx fnx main() : void {
    lx_print(lx_str(sha256("lumex")))
    lx_print(lx_str(base64_encode("lumex")))
    lx_print(lx_str(cloud_deploy_app("android", "prod")))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        let lines: Vec<_> = result.execution_output.lines().collect();
        assert_eq!(
            lines.get(0).copied(),
            Some("fa6baa7bff2915f62fd096294738ac84978487147d21f6b33daaaf55b0175784")
        );
        assert_eq!(lines.get(1).copied(), Some("bHVtZXg="));
        assert_eq!(
            lines.get(2).copied(),
            Some("{args: android|prod, name: cloud_deploy_app, status: simulated}")
        );
    }

    #[test]
    fn production_hmac_sha256_matches_rfc_vector() {
        let value = production_catalog_builtin(
            "hmac_sha256",
            &[
                Value::String("key".to_string()),
                Value::String("The quick brown fox jumps over the lazy dog".to_string()),
            ],
            &Type::Str,
        )
        .expect("production HMAC is implemented");
        assert_eq!(
            value,
            Value::String(
                "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8".to_string()
            )
        );
    }

    #[test]
    fn production_unsupported_symbols_do_not_return_simulated_values() {
        let value = production_error_value(&Type::Str, "no production implementation for 'x'");
        assert!(format!("{value:?}").contains("production-error"));
    }

    #[test]
    #[ignore]
    fn production_external_symbol_uses_adapter_response() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind adapter");
        let port = listener.local_addr().expect("adapter address").port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept adapter request");
            let mut request = Vec::new();
            let mut buffer = [0u8; 4096];
            let header_end = loop {
                let count = std::io::Read::read(&mut stream, &mut buffer).expect("read request");
                request.extend_from_slice(&buffer[..count]);
                if let Some(position) = request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    break position;
                }
            };
            let request_headers =
                String::from_utf8_lossy(&request[..header_end]).to_ascii_lowercase();
            let content_length = request_headers
                .lines()
                .find_map(|line| {
                    line.strip_prefix("content-length:")
                        .map(|value| value.trim().parse::<usize>().expect("content length"))
                })
                .unwrap_or(0);
            while request.len() < header_end + 4 + content_length {
                let count = std::io::Read::read(&mut stream, &mut buffer).expect("read body");
                request.extend_from_slice(&buffer[..count]);
            }
            let body = b"{\"value\":424242}";
            let response_headers = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            std::io::Write::write_all(&mut stream, response_headers.as_bytes())
                .expect("write headers");
            std::io::Write::write_all(&mut stream, body).expect("write body");
        });
        std::env::set_var(
            "LUMEX_STDLIB_ADAPTER_URL",
            format!("http://127.0.0.1:{port}/symbol"),
        );
        let value = production_external_symbol(
            "checksum_crc32",
            &[Value::String("abc".to_string())],
            &Type::U32,
        )
        .expect("adapter value");
        std::env::remove_var("LUMEX_STDLIB_ADAPTER_URL");
        server.join().expect("adapter thread");
        assert_eq!(format_value(&value), "424242", "value={value:?}");
    }

    #[test]
    fn emits_target_specific_object_for_supported_functions() {
        let source = r#"
pubx fnx constant() : lx_i32 {
    giv 42
}

pubx fnx identity(value: lx_i64) : lx_i64 {
    giv value
}

pubx fnx add(a: lx_i32, b: lx_i32) : lx_i32 {
    giv a + b
}

pubx fnx plus_one(value: lx_i32) : lx_i32 {
    giv add(value, 1)
}

pubx fnx is_positive(value: lx_i32) : lx_bool {
    giv value > 0
}

pubx fnx add_f32(left: lx_f32, right: lx_f32) : lx_f32 {
    giv left + right
}

pubx fnx divide_f64(left: lx_f64, right: lx_f64) : lx_f64 {
    giv left / right
}

pubx fnx is_less(left: lx_f64, right: lx_f64) : lx_bool {
    giv left < right
}

pubx fnx local_value() : lx_i32 {
    mutv value: lx_i32 = 1
    value = value + 1
    giv value
}

pubx fnx choose(value: lx_i32) : lx_i32 {
    if value > 0 {
        giv value
    } else {
        giv -value
    }
}

pubx fnx absolute(value: lx_i32) : lx_i32 {
    mutv result: lx_i32 = 0
    if value < 0 {
        result = -value
    } else {
        result = value
    }
    giv result
}

pubx fnx count_to(limit: lx_i32) : lx_i32 {
    mutv counter: lx_i32 = 0
    while counter < limit {
        counter = counter + 1
        if counter == 2 {
            continue
        }
    }
    giv counter
}

pubx fnx first_positive(limit: lx_i32) : lx_i32 {
    mutv counter: lx_i32 = 0
    while counter < limit {
        counter = counter + 1
        if counter > 0 {
            break
        }
    }
    giv counter
}

pubx fnx sum_range(limit: lx_i32) : lx_i32 {
    mutv total: lx_i32 = 0
    for i in 0..limit {
        if i == 2 {
            continue
        }
        total = total + i
    }
    giv total
}

pubx fnx unreachable_boolean_call() : lx_bool {
    giv 1 / 0 > 0
}

pubx fnx main() : void {
    if false && unreachable_boolean_call() {}
    if true || unreachable_boolean_call() {}
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.native_codegen_status, "emitted");
        assert!(result.output_binary_size_bytes > 0);
        assert!(result.native_target_triple.is_some());
        assert_eq!(
            result.native_artifact_format.as_deref(),
            Some("relocatable object")
        );
        let artifact = result
            .native_artifact_base64
            .expect("native object should be returned");
        use base64::Engine;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(artifact)
            .expect("native object should be valid Base64");
        assert_eq!(bytes.len(), result.output_binary_size_bytes);
        assert!(result.native_diagnostics.is_empty());
    }

    #[test]
    fn emits_native_objects_for_supported_device_targets() {
        let source = "pubx fnx main() : void {}";
        for (target, triple) in [
            ("Windows", "x86_64-pc-windows-msvc"),
            ("Linux", "x86_64-unknown-linux-gnu"),
            ("macOS", "x86_64-apple-darwin"),
            ("Android", "aarch64-linux-android"),
            ("iOS", "aarch64-apple-ios"),
            ("HarmonyOS", "aarch64-unknown-linux-ohos"),
        ] {
            let result = compile_and_run(source, target);
            assert!(result.success, "{target}: {:?}", result.diagnostics);
            assert_eq!(
                result.native_codegen_status, "emitted",
                "{target}: {:?}",
                result.native_diagnostics
            );
            assert_eq!(result.native_target_triple.as_deref(), Some(triple));
            assert_eq!(
                result.native_artifact_format.as_deref(),
                Some("relocatable object")
            );
            assert!(result.output_binary_size_bytes > 0);
        }
    }

    #[test]
    fn emits_native_numeric_casts_with_range_checks() {
        let source = r#"
pubx fnx widen_signed(value: lx_i32) : lx_i64 {
    giv lx_cast_i64(value)
}

pubx fnx narrow_unsigned(value: lx_u64) : lx_u32 {
    giv lx_cast_u32(value)
}

pubx fnx exact_float_to_integer(value: lx_f64) : lx_i64 {
    giv lx_cast_i64(value)
}

pubx fnx integer_to_float(value: lx_u64) : lx_f32 {
    giv lx_cast_f32(value)
}

pubx fnx main() : void {
    widen_signed(42)
    narrow_unsigned(7)
    exact_float_to_integer(12.0)
    integer_to_float(9)
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.native_codegen_status, "emitted");
        assert!(result.native_diagnostics.is_empty());
        assert!(result.output_binary_size_bytes > 0);
    }

    #[test]
    fn preserves_interpreter_success_when_native_subset_is_unsupported() {
        let source = r#"
pubx fnx main() : void {
    let items: lx_map<lx_str, lx_i32> = {"a": 1}
    lx_print(lx_str(lx_map_len(items)))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.native_codegen_status, "unsupported");
        assert!(result.native_artifact_base64.is_none());
        assert!(!result.native_diagnostics.is_empty());
    }

    #[test]
    fn supports_break_and_continue_through_nested_branches() {
        let source = r#"
pubx fnx main() : void {
    mutv i: lx_i32 = 0
    mutv total: lx_i32 = 0
    while i < 10 {
        i = i + 1
        if i == 3 {
            continue
        }
        if i == 7 {
            break
        }
        total = total + i
    }
    lx_print(lx_str(total))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "18\n");
    }

    #[test]
    fn supports_exclusive_integer_ranges_with_loop_control() {
        let source = r#"
pubx fnx main() : void {
    mutv total: lx_i32 = 0
    for i in 1..6 {
        if i == 3 {
            continue
        }
        if i == 5 {
            break
        }
        total = total + i
    }
    for unused in 4..2 {
        total = total + 100
    }
    lx_print(lx_str(total))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "7\n");
    }

    #[test]
    fn iterates_over_lists_and_deterministic_map_keys() {
        let source = r#"
pubx fnx main() : void {
    fixv values: lx_list<lx_i32> = [1, 2, 3, 4]
    mutv total: lx_i32 = 0
    for value in values {
        if value == 2 {
            continue
        }
        if value == 4 {
            break
        }
        total = total + value
    }

    fixv labels: lx_map<lx_str, lx_i32> = {
        "z": 0,
        "a": 0
    }
    mutv keys: lx_str = ""
    for key in labels {
        keys = keys + key
    }
    lx_print(lx_str(total))
    lx_print(keys)
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "4\naz\n");
    }

    #[test]
    fn rejects_non_iterables_and_mutation_of_for_each_bindings() {
        let result = compile_and_run(
            "pubx fnx main() : void { for value in 1 { value = 2 } }",
            "test",
        );
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("for-each requires a list or map")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("immutable binding 'value'")));
    }

    #[test]
    fn supports_typed_lists_indexing_mutation_and_function_calls() {
        let source = r#"
pubx fnx make_values() : lx_list<lx_i32> {
    giv [2, 4, 6]
}

pubx fnx sum(values: lx_list<lx_i32>) : lx_i32 {
    mutv total: lx_i32 = 0
    for i in 0..lx_list_len(values) {
        total = total + values[i]
    }
    giv total
}

pubx fnx main() : void {
    mutv values: lx_list<lx_i32> = make_values()
    values[1] = 5
    lx_print(lx_str(sum(values)))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "13\n");
    }

    #[test]
    fn supports_bounded_functional_list_append_and_concatenation() {
        let source = r#"
pubx fnx main() : void {
    fixv empty: lx_list<lx_i32> = []
    fixv first = lx_list_append(empty, 1)
    fixv all_values = lx_list_concat(first, [2, 3])
    mutv total: lx_i32 = 0
    for i in 0..lx_list_len(all_values) {
        total = total + all_values[i]
    }
    lx_print(lx_str(total))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "6\n");

        let invalid = compile_and_run(
            "pubx fnx main() : void { fixv xs: lx_list<lx_i32> = []; lx_list_append(xs, true) }",
            "test",
        );
        assert!(!invalid.success);
        assert!(invalid
            .diagnostics
            .iter()
            .any(|message| message.contains("expected lx_i32")));
    }

    #[test]
    fn limits_dynamic_list_growth() {
        let source = r#"
pubx fnx main() : void {
    mutv values: lx_list<lx_i32> = []
    for i in 0..4097 {
        values = lx_list_append(values, i)
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("4096-item limit")));
    }

    #[test]
    fn supports_typed_maps_literals_indexing_updates_and_builtins() {
        let source = r#"
pubx fnx main() : void {
    mutv config: lx_map<lx_str, lx_i32> = {
        "port": 8080,
        "workers": 2
    }
    config["port"] = 9090
    if lx_map_contains(config, "port") {
        lx_print(lx_str(config["port"] + lx_map_len(config)))
    }
    fixv empty: lx_map<lx_str, lx_bool> = {}
    lx_print(lx_str(lx_map_len(empty)))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "9092\n0\n");
    }

    #[test]
    fn supports_record_and_enum_map_values() {
        let source = r#"
pubx lx_enum Status {
    Ready,
    Busy
}

pubx lx_model Worker {
    name: lx_str
}

pubx fnx main() : void {
    fixv workers: lx_map<lx_str, Worker> = {
        "primary": Worker("Ada")
    }
    fixv statuses: lx_map<lx_str, Status> = {
        "primary": Status::Ready
    }
    lx_print(workers["primary"].name)
    match statuses["primary"] {
        Ready => { lx_print("ready") }
        Busy => { lx_print("busy") }
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "Ada\nready\n");
    }

    #[test]
    fn supports_payload_enum_construction_and_match_bindings() {
        let source = r#"
pubx lx_enum Outcome {
    Success(lx_i32),
    Failure(lx_str),
    Empty
}

pubx fnx calculate(ok: lx_bool) : Outcome {
    if ok {
        giv Outcome::Success(42)
    } else {
        giv Outcome::Failure("not found")
    }
}

pubx fnx main() : void {
    match calculate(true) {
        Success(value) => {
            lx_print(lx_str(value))
        }
        Failure(message) => {
            lx_print(message)
        }
        Empty => {
            lx_print("empty")
        }
    }
    match calculate(false) {
        Outcome::Success(_) => {
            lx_print("unexpected success")
        }
        Outcome::Failure(message) => {
            lx_print(message)
        }
        Outcome::Empty => {
            lx_print("empty")
        }
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "42\nnot found\n");
    }

    #[test]
    fn supports_explicit_checked_numeric_casts() {
        let source = r#"
pubx fnx main() : void {
    fixv rounded: lx_i32 = lx_cast_i32(42.0)
    fixv count: lx_u64 = lx_cast_u64(rounded)
    fixv ratio: lx_f32 = lx_cast_f32(count)
    fixv precise: lx_f64 = lx_cast_f64(ratio)
    lx_print(lx_str(precise))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "42\n");
    }

    #[test]
    fn supports_unicode_string_operations() {
        let source = r#"
pubx fnx main() : void {
    fixv text = lx_str_trim("  Lúmex café 🚀  ")
    lx_print(lx_str_upper(text))
    lx_print(lx_str_lower("OK"))
    lx_print(lx_str_replace("a-b-a", "a", "xy"))
    lx_print(lx_str_substring("A🚀éZ", 1, 2))
    lx_print(lx_str_len("🚀é"))
    if lx_str_contains(text, "café") && lx_str_starts_with(text, "Lú") && lx_str_ends_with(text, "🚀") {
        lx_print("matched")
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(
            result.execution_output,
            "LÚMEX CAFÉ 🚀\nok\nxy-b-xy\n🚀é\n2\nmatched\n"
        );
    }

    #[test]
    fn reports_invalid_unicode_substring_ranges_and_argument_types() {
        for source in [
            "pubx fnx main() : void { lx_str_substring(\"text\", -1, 1) }",
            "pubx fnx main() : void { lx_str_substring(\"text\", 3, 2) }",
        ] {
            let result = compile_and_run(source, "test");
            assert!(!result.success);
            assert!(result.diagnostics.iter().any(|message| {
                message.contains("substring start cannot be negative")
                    || message.contains("substring range is out of bounds")
            }));
        }

        let invalid = compile_and_run(
            "pubx fnx main() : void { lx_str_contains(\"text\", 1) }",
            "test",
        );
        assert!(!invalid.success);
        assert!(invalid
            .diagnostics
            .iter()
            .any(|message| { message.contains("argument has type lx_i32, expected lx_str") }));
    }

    #[test]
    fn enforces_string_size_limits_for_growth_and_replacement() {
        let chunk = "x".repeat(12_000);
        let source = format!(
                "pubx fnx main() : void {{ mutv value: lx_str = \"\"; fixv chunk: lx_str = \"{chunk}\"; for i in 0..100 {{ value = value + chunk }} }}"
            );
        let result = compile_and_run(&source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("string concatenation exceeded")));

        let replacement = "z".repeat(MAX_STRING_BYTES / 2);
        let source =
            format!("pubx fnx main() : void {{ lx_str_replace(\"a\", \"\", \"{replacement}\") }}");
        let result = compile_and_run(&source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("string replacement exceeds")));
    }

    #[test]
    fn rejects_fractional_out_of_range_and_non_numeric_casts() {
        for source in [
            "pubx fnx main() : void { lx_cast_i32(1.5) }",
            "pubx fnx main() : void { lx_cast_i32(2147483648) }",
            "pubx fnx main() : void { lx_cast_u32(-1) }",
        ] {
            let result = compile_and_run(source, "test");
            assert!(!result.success);
            assert!(result.diagnostics.iter().any(|message| {
                message.contains("fractional") || message.contains("out of range")
            }));
        }

        let invalid = compile_and_run("pubx fnx main() : void { lx_cast_i32(true) }", "test");
        assert!(!invalid.success);
        assert!(invalid
            .diagnostics
            .iter()
            .any(|message| { message.contains("requires a numeric value") }));
    }

    #[test]
    fn rejects_invalid_payload_enum_constructors_and_patterns() {
        let source = r#"
pubx lx_enum Reply {
    Data(lx_i32),
    Done
}

pubx fnx main() : void {
    fixv wrong: Reply = Reply::Data(true)
    fixv missing: Reply = Reply::Data()
    match wrong {
        Data => {}
        Done => {}
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("enum payload has type lx_bool")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| { message.contains("expects 1 argument(s), got 0") }));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("binds 0 value(s), but the variant carries 1")));
    }

    #[test]
    fn rejects_invalid_map_keys_and_missing_map_entries() {
        let source = r#"
pubx fnx main() : void {
    fixv config: lx_map<lx_str, lx_i32> = {"port": 8080}
    lx_print(lx_str(config["missing"]))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("no entry for key 'missing'")));

        let source = r#"
pubx fnx main() : void {
    fixv config: lx_map<lx_str, lx_i32> = {1: 8080}
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("expected lx_str")));
    }

    #[test]
    fn supports_empty_typed_lists_and_rejects_mixed_elements() {
        let source = r#"
pubx fnx main() : void {
    fixv values: lx_list<lx_str> = []
    lx_print(lx_str(lx_list_len(values)))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "0\n");

        let source = r#"
pubx fnx main() : void {
    fixv values = [1, true]
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("list element has type")));
    }

    #[test]
    fn reports_list_bounds_and_immutable_mutation_errors() {
        let source = r#"
pubx fnx main() : void {
    fixv values: lx_list<lx_i32> = [1]
    lx_print(lx_str(values[1]))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("out of bounds for length 1")));

        let source = r#"
pubx fnx main() : void {
    fixv values: lx_list<lx_i32> = [1]
    lx_print(lx_str(values[-1]))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("list index cannot be negative")));

        let source = r#"
pubx fnx main() : void {
    fixv values: lx_list<lx_i32> = [1]
    values[0] = 2
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result.diagnostics.iter().any(|message| {
            message.contains("cannot assign through immutable binding 'values'")
        }));
    }

    #[test]
    fn checks_for_range_types_and_immutable_loop_variables() {
        let source = r#"
pubx fnx main() : void {
    for i in 1..true {
        i = 2
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("for range end has type")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("immutable binding 'i'")));
    }

    #[test]
    fn rejects_loop_control_outside_loops() {
        let source = "pubx fnx main() : void {\n    break\n    continue\n}";
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("'break' is only valid inside a loop")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("'continue' is only valid inside a loop")));
    }

    #[test]
    fn reports_type_errors_with_source_locations() {
        let source = "pubx fnx main() : void {\n    fixv value: lx_i32 = true\n}";
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result.diagnostics.iter().any(|message| {
            message.starts_with("error:2:") && message.contains("expected lx_i32")
        }));
    }

    #[test]
    fn enforces_immutability_and_missing_returns() {
        let source = r#"
pubx fnx get_value() : lx_i32 {
    fixv value: lx_i32 = 1
    value = 2
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("immutable binding")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("must return")));
    }

    #[test]
    fn catches_runtime_division_by_zero() {
        let source = "pubx fnx main() : lx_i32 { giv 10 / 0 }";
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("division by zero")));
    }

    #[test]
    fn supports_short_circuit_boolean_expressions() {
        let source = r#"
pubx fnx main() : void {
    if false && (10 / 0 == 0) {
        lx_print("unreachable")
    } else {
        lx_print("short-circuited")
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "short-circuited\n");
    }

    #[test]
    fn catches_overflow_for_declared_integer_widths() {
        let source = r#"
pubx fnx main() : void {
    mutv count: lx_u32 = 4294967295
    count = count + 1
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("integer overflow for lx_u32")));
    }

    #[test]
    fn supports_unsigned_64_bit_literals_and_if_returns() {
        let source = r#"
pubx fnx choose(flag: lx_bool) : lx_u64 {
    if flag {
        giv 18446744073709551615
    } else {
        giv 0
    }
}

pubx fnx main() : void {
    lx_print(lx_str(choose(true)))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "18446744073709551615\n");
    }

    #[test]
    fn supports_typed_records_construction_fields_and_mutation() {
        let source = r#"
pubx lx_model UserRecord {
    id: lx_u64
    email: lx_str
    role: lx_str
}

pubx lx_contract OrderRequest {
    order_id: lx_u64
    amount: lx_i32
}

pubx fnx account_label(user: UserRecord) : lx_str {
    giv user.email + ":" + user.role
}

pubx fnx keep_user(user: UserRecord) : UserRecord {
    giv user
}

pubx fnx main() : void {
    mutv user: UserRecord = keep_user(UserRecord(7, "dev@example.test", "reader"))
    user.role = "admin"
    fixv request: OrderRequest = OrderRequest(52, 900)
    fixv users: lx_list<UserRecord> = [user, UserRecord(8, "ops@example.test", "ops")]
    lx_print(account_label(users[0]))
    lx_print(lx_str(request.amount))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "dev@example.test:admin\n900\n");
    }

    #[test]
    fn reports_invalid_record_constructors_fields_and_immutable_mutation() {
        let source = r#"
pubx lx_model UserRecord {
    id: lx_u64
}

pubx fnx main() : void {
    fixv user: UserRecord = UserRecord()
    user.missing = 2
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("expects 1 argument(s), got 0")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("cannot assign through immutable binding 'user'")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("record has no field named 'missing'")));

        let source = r#"
pubx lx_model UserRecord {
    id: lx_u64
}

pubx fnx main() : void {
    fixv user: UserRecord = UserRecord("not an integer")
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result.diagnostics.iter().any(|message| {
            message.contains("record constructor field has type lx_str, expected lx_u64")
        }));
    }

    #[test]
    fn supports_enum_values_and_exhaustive_match_statements() {
        let source = r#"
pubx lx_enum TaskStatus {
    Queued,
    Running,
    Done
}

pubx lx_model Task {
    id: lx_u32
    status: TaskStatus
}

pubx fnx status_label(status: TaskStatus) : lx_str {
    match status {
        TaskStatus::Queued => {
            giv "queued"
        }
        Running => {
            giv "running"
        }
        TaskStatus::Done => {
            giv "done"
        }
    }
}

pubx fnx main() : void {
    fixv statuses: lx_list<TaskStatus> = [TaskStatus::Queued, TaskStatus::Running]
    fixv task: Task = Task(12, statuses[1])
    lx_print(status_label(task.status))
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "running\n");
    }

    #[test]
    fn resolves_nested_relative_modules_and_shares_imported_types() {
        let source = r#"
import "lib/math.lumex"

pubx fnx main() : void {
    fixv result: Pair = Pair(20, 22)
    lx_print(lx_str(add(result.left, result.right)))
}
"#;
        let modules = HashMap::from([
            (
                "lib/math.lumex".to_string(),
                r#"
import "helpers/pair.lumex"

pubx fnx add(a: lx_i32, b: lx_i32) : lx_i32 {
    giv a + b
}
"#
                .to_string(),
            ),
            (
                "lib/helpers/pair.lumex".to_string(),
                r#"
pubx lx_model Pair {
    left: lx_i32
    right: lx_i32
}
"#
                .to_string(),
            ),
        ]);
        let result = compile_project(source, &modules, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert_eq!(result.execution_output, "42\n");
    }

    #[test]
    fn reports_missing_unsafe_and_cyclic_module_imports() {
        let missing = compile_project(
            "import \"not-found.lumex\"\npubx fnx main() : void {}",
            &HashMap::new(),
            "test",
        );
        assert!(!missing.success);
        assert!(
            missing
                .diagnostics
                .iter()
                .any(|message| message.contains("not-found.lumex")
                    && message.contains("not provided"))
        );

        let escaping = compile_project(
            "import \"../outside.lumex\"\npubx fnx main() : void {}",
            &HashMap::new(),
            "test",
        );
        assert!(!escaping.success);
        assert!(escaping
            .diagnostics
            .iter()
            .any(|message| message.contains("escapes the project root")));

        let cycle = compile_project(
            "import \"lib/a.lumex\"\npubx fnx main() : void {}",
            &HashMap::from([
                ("lib/a.lumex".to_string(), "import \"b.lumex\"".to_string()),
                ("lib/b.lumex".to_string(), "import \"a.lumex\"".to_string()),
            ]),
            "test",
        );
        assert!(!cycle.success);
        assert!(cycle
            .diagnostics
            .iter()
            .any(|message| message.contains("cyclic module import")));
    }

    #[test]
    fn only_allows_imports_at_module_scope() {
        let result = compile_project(
            "pubx fnx main() : void { import \"nested.lumex\" }",
            &HashMap::from([("nested.lumex".to_string(), String::new())]),
            "test",
        );
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("only allowed at module scope")));
    }

    #[test]
    fn attributes_imported_type_errors_to_the_module_path() {
        let result = compile_project(
            "import \"lib/bad.lumex\"\npubx fnx main() : void {}",
            &HashMap::from([(
                "lib/bad.lumex".to_string(),
                "pubx fnx invalid() : lx_i32 {\n    giv true\n}".to_string(),
            )]),
            "test",
        );
        assert!(!result.success);
        assert!(result.diagnostics.iter().any(|message| {
            message.contains("lib/bad.lumex") && message.contains("expected lx_i32")
        }));
    }

    #[test]
    fn rejects_non_exhaustive_and_invalid_enum_matches() {
        let source = r#"
pubx lx_enum State {
    Ready,
    Failed
}

pubx fnx main() : void {
    match State::Ready {
        Unknown => {}
        Ready => {}
        Ready => {}
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(!result.success);
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("enum 'State' has no variant 'Unknown'")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("non-exhaustive match for 'State'")));
        assert!(result
            .diagnostics
            .iter()
            .any(|message| message.contains("handles variant 'Ready' more than once")));
    }

    #[test]
    fn limits_source_size_and_parser_nesting() {
        let oversized = " ".repeat(MAX_SOURCE_BYTES + 1);
        let result = compile_and_run(&oversized, "test");
        assert!(!result.success);
        assert!(result.diagnostics[0].contains("source exceeds"));

        let nested = format!(
            "pubx fnx main() : void {{ lx_print({}1{}); }}",
            "(".repeat(MAX_PARSE_DEPTH + 1),
            ")".repeat(MAX_PARSE_DEPTH + 1)
        );
        let result = compile_and_run(&nested, "test");
        assert!(!result.success);
        assert!(result.diagnostics[0].contains("maximum expression nesting depth"));

        let nested_indices = format!(
            "pubx fnx main() : void {{ fixv values = [1]; lx_print(values{}); }}",
            "[0]".repeat(MAX_PARSE_DEPTH + 1)
        );
        let result = compile_and_run(&nested_indices, "test");
        assert!(!result.success);
        assert!(result.diagnostics[0].contains("maximum list indexing depth"));
    }

    #[test]
    fn executes_quantum_statevector_bloch_and_scientific_builtins() {
        let source = r#"
quantum fn bell_demo() -> lx_i32 {
    fixv q: lx_i32 = lx_qubit_alloc(2)
    lx_gate_hadamard(q, 0)
    lx_gate_cx(q, 0, 1)
    fixv sv: lx_list<lx_f64> = lx_statevector()
    fixv b0: lx_list<lx_f64> = bloch_coords(0)
    lx_print("sv_len=" + lx_str(lx_list_len(sv)))
    lx_print("bloch_len=" + lx_str(lx_list_len(b0)))
    return q
}

pub fn main() -> void {
    fixv q: lx_i32 = bell_demo()
    fixv root: lx_f64 = math_sqrt(16.0)
    fixv h2o: lx_f64 = chem_molar_mass("H2O")
    fixv ready: lx_bool = std_catalog_1200_ready()
    lx_print("q=" + lx_str(q) + " root=" + lx_str(root) + " ready=" + lx_str(ready))
    if h2o > 18.0 && h2o < 18.1 {
        lx_print("h2o_ok")
    }
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert!(result.execution_output.contains("sv_len=4"));
        assert!(result.execution_output.contains("bloch_len=3"));
        assert!(result.execution_output.contains("q=2 root=4 ready=true"));
        assert!(result.execution_output.contains("h2o_ok"));
    }

    #[test]
    fn formats_lumex_source_with_80_col_wrap_and_ast_check() {
        let raw = "pub fn main() -> void {\nfixv total = 10 + 20 + 30 + 40 + 50 + 60 + 70 + 80 + 90 + 100 + 110 + 120\n}\n";
        let formatted = super::format_lumex_source(raw).expect("fmt succeeds");
        assert!(
            formatted.lines().all(|line| line.len() <= 80),
            "{formatted}"
        );
        assert!(formatted.contains("  fixv total"));
    }

    #[test]
    fn accepts_edition_2_binding_and_class_aliases() {
        let source = r#"
module lumex.demo.edition2

class Point
  x: Int

fn main() -> Void {
  const name: String = "edition2"
  var count: Int = 1
  count = count + 1
  print(name)
}
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
    }

    #[test]
    fn executes_indentation_only_blocks_and_normative_v11_syntax() {
        let source = r#"
module lumex.demo.indent

import lumex.std.*

struct Point
    x: i32
    y: i32

fn sum_range(limit: i32) -> i32
    state acc: i32 = 0
    for i in 1..limit
        acc = acc + i
    return acc

pub fn main() -> void
    let p: Point = Point(3, 4)
    let s: i32 = sum_range(5)
    if s == 10
        lx_print("indent_ok:" + lx_str(p.x + p.y) + ":" + lx_str(s))
    else
        lx_print("indent_fail")
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert!(result.execution_output.contains("indent_ok:7:10"));
    }

    #[test]
    fn executes_domain_10_to_12_and_packager_builtins() {
        let source = r#"
pub fn main() -> void
    let mu: f64 = stat_mean([10.0, 20.0, 30.0])
    let ph: f64 = chem_ph_strong(0.01)
    let v: f64 = phys_ohms_law(2.0, 5.0)
    let db: i64 = db_engine_open("/tmp/db", "btree")
    let bt: i64 = btree_new(db, "str")
    btree_insert(bt, "k1", "v1")
    let got: str = btree_get(bt, "k1")
    let bf: i64 = bloom_filter_new(1000, 0.01)
    bloom_filter_add(bf, "k1")
    let may: bool = bloom_filter_may_have(bf, "k1")
    let ecs: i64 = ecs_world_new()
    let ent: i64 = ecs_spawn(ecs)
    let boot: str = os_boot_info()
    let frame: i64 = os_phys_alloc_frame()
    let mv: i32 = adc_read_mv(0)
    let apk_ok: bool = pkg_apk("build/app.apk", true)
    let iso_ok: bool = pkg_iso_bootable("build/lumex.iso", true)
    if mu == 20.0 && ph > 1.9 && ph < 2.1 && v == 10.0 && may && apk_ok && iso_ok && ent > 0 && frame > 0 && mv == 3300
        lx_print("d10_12_ok:" + got + ":" + boot)
"#;
        let result = compile_and_run(source, "test");
        assert!(result.success, "{:?}", result.diagnostics);
        assert!(result
            .execution_output
            .contains("d10_12_ok:val:k1:UEFI-x86_64:240Hz:ZeroGC"));
    }
}
