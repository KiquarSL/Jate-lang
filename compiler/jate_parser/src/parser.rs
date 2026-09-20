use jate_ast::{Expr, ExprKind, Stmt, expr, pos};
use jate_error::{Diagnostic, diag, span, errcodes::ErrCode};
use jate_lexer::{LiteralKind, StrPrefix, Token, TokenKind};
use jate_session::SourceFile;

pub type StmtItem = Option<Result<Stmt, Vec<Diagnostic>>>;
pub type ExprItem = Option<Result<Expr, Diagnostic>>;
pub type TokenItem = Option<Result<Token, Diagnostic>>;

pub fn parse(
    stream: Box<dyn Iterator<Item = Token>>,
    source: &SourceFile,
) -> impl Iterator<Item = StmtItem> {
    let mut cursor = AstCursor::new(source, stream);
    return std::iter::from_fn(move || cursor.advance_stmt());
}

pub(crate) struct AstCursor<'a> {
    pub source: &'a SourceFile,
    stream: Box<dyn Iterator<Item = Token>>,
    next_token: Option<TokenItem>,
    pos: u32,
}

impl<'a> AstCursor<'a> {
    pub fn new(source: &'a SourceFile, stream: Box<dyn Iterator<Item = Token>>) -> AstCursor<'a> {
        let mut ascu = AstCursor {
            source, stream, pos: 0, next_token: None,
        };
        ascu.advance();
        return ascu;
    }

    /// See current token
    pub fn current(&mut self) -> TokenItem {
        todo!()
    }

    /// Lazy get token item or error if invalid token
    pub fn advance(&mut self) -> TokenItem {
        todo!()
    }

    pub fn advance_stmt(&mut self) -> Option<StmtItem> {
        todo!()
    }

    pub fn advance_expr(&mut self) -> ExprItem {
        todo!()
    }

    /// Parse ident as vector of segments, e.g., `path::to::some`
    pub(crate) fn parse_ident(&mut self, start: u32) -> Result<Expr, Diagnostic> {
        todo!()
    }

    /// Check token
    /// Return token if success
    /// Return Diagnostic if failure
    fn check(&self, token: Token) -> Result<Token, Diagnostic> {
        todo!()
    }
}

/// Block methods for statements
impl<'a> AstCursor<'a> {
    fn stmt(&mut self) -> StmtItem {
        todo!()
    }
}

/// Block methods for expressions
impl<'a> AstCursor<'a> {
    fn expr(&mut self) -> ExprItem {
        todo!()
    }

    /// Handle logical operators
    /// `&&` - And
    /// `||` - Or
    fn logical(&mut self) -> ExprItem {
        todo!()
    }

    /// Handle comparison operators
    /// `>` - Greater
    /// `>=` - Greater equal
    /// `<` - Less
    /// `<=` - Less equal
    /// `==` - Equals
    /// `!=` - Not equals
    fn comparison(&mut self) -> ExprItem {
        todo!()
    }

    /// Handle `+` - add and `-` - subtract operators
    fn additive(&mut self) -> ExprItem {
        todo!()
    }

    /// Handle `*` - multiply and `/` - divide operators
    fn multiplicative(&mut self) -> ExprItem {
        todo!()
    }

    /// Handle unary operators
    /// Supported operators: `!` - not, `-` - negative
    fn unary(&mut self) -> ExprItem {
        todo!()
    }

    /// Handle posifix operators
    /// Supported operators: `!?` - unwrap
    pub(crate) fn postfix(&mut self) -> ExprItem {
        todo!()
    }

    /// Parse source value
    pub(crate) fn primary(&mut self) -> ExprItem {
        todo!()
    }
}

/// Transform integer loteral from text
/// Return expression if successful
/// Return diagnostic if failed
pub(crate) fn word_to_int(s: &str, token: Token, pos: u32) -> Result<Expr, Diagnostic> {
    match s.parse::<i64>() {
        Ok(num) => Ok(expr!(ExprKind::Int(num), pos!(pos, token.len))),
        Err(err) => Err(diag!(
            ErrCode::FailedParseValue,
            span!(pos, token.len),
            "Failed to get int from source: {err}"
        )),
    }
}

/// Transform float literal from text
/// Return expression if successful
/// Return diagnostic if failed
pub(crate) fn word_to_float(s: &str, token: Token) -> Result<Expr, Diagnostic> {
    match s.parse::<f64>() {
        Ok(num) => Ok(expr!(ExprKind::Float(num), span!(token.pos, token.len))),
        Err(err) => Err(diag!(
            ErrCode::FailedParseValue,
            span!(token.pos, token.len),
            "Failed to get float from source: {err}"
        )),
    }
}

/// Transform escape symbol to non-escape char
pub(crate) fn escape_symbol(s: &str, pos: u32, len: u32) -> Result<char, Diagnostic> {
    Ok(match s {
        "\\t" => '\t',
        "\\n" => '\n',
        "\\r" => '\r',
        "\\0" => '\0',
        "\\\\" => '\\',
        "\\\'" => '\'',
        "\\\"" => '\"',
        // TODO: add handle for ANSII escapes
        _ => return Err(diag!(ErrCode::UnknownEscapeSequence, span!(pos, len), "Unknown escape sequence")),
    })
}

/// Transform char literal from text
/// Return expression if successful
/// Return diagnostic if failed
pub(crate) fn word_to_char(s: &str, token: Token) -> Result<Expr, Diagnostic> {
    let inner = &s[1..token.len as usize - 1];
    if inner.len() >= 2 {
        let escape = escape_symbol(inner, token.pos, token.len)?;
        return Ok(expr!(ExprKind::Char(escape), pos!(token.pos, token.len)));
    }
    match inner.chars().next() {
        Some(c) => Ok(expr!(ExprKind::Char(c), pos!(token.pos, token.len))),
        None => Err(diag!(
            ErrCode::FailedParseValue,
            span!(token.pos, token.len),
            "Empty character literal"
        )),
    }
}

/// Transform string literal from text
/// Return expression if successful
/// Return diagnostic if failed
pub(crate) fn word_to_string(
    s: &str,
    token: Token,
    pref: StrPrefix,
) -> Result<Expr, Diagnostic> {
    let start = match pref {
        StrPrefix::Format | StrPrefix::Raw => 2,
        StrPrefix::No => 1,
    };
    let end = token.len as usize - 1;
    let s = &s[start..end];
    Ok(expr!(ExprKind::String(s.into()), pos!(token.pos, token.len)))
}