use crate::{LiteralKind, StrPrefix, Token, TokenKind};
use std::str::Chars;

/// Return iterator of tokens from input
pub fn tokenize(input: &str) -> impl Iterator<Item = Token> {
    let mut cursor = Cursor::new(input);
    return std::iter::from_fn(move || {
        let token = cursor.advance_token();
        if token.kind == TokenKind::Eof {
            None
        } else {
            Some(token)
        }
    });
}

/// True if `c` is considered a whitespace according to Rust language definition.
/// See [Rust language reference](https://doc.rust-lang.org/reference/whitespace.html)
/// for definitions of these classes.
pub fn is_whitespace(c: char) -> bool {
    // This is Pattern_White_Space.
    //
    // Note that this set is stable (ie, it doesn't change with different
    // Unicode versions), so it's ok to just hard-code the values.

    matches!(
        c,
        // End-of-line characters
        | '\u{000A}' // line feed (\n)
        | '\u{000B}' // vertical tab
        | '\u{000C}' // form feed
        | '\u{000D}' // carriage return (\r)
        | '\u{0085}' // next line (from latin1)
        | '\u{2028}' // LINE SEPARATOR
        | '\u{2029}' // PARAGRAPH SEPARATOR

        // `Default_Ignorable_Code_Point` characters
        | '\u{200E}' // LEFT-TO-RIGHT MARK
        | '\u{200F}' // RIGHT-TO-LEFT MARK

        // Horizontal space characters
        | '\u{0009}' // tab (\t)
        | '\u{0020}' // space
    )
}

/// Using for build tokens from input
pub struct Cursor<'a> {
    chars: Chars<'a>,
    /// Current token length
    pos: u32,
}

impl<'a> Cursor<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars(),
            pos: 0,
        }
    }

    pub fn advance_token(&mut self) -> Token {
        let pos = self.pos;
        let Some(first) = self.bump() else {
            return Token::new(TokenKind::Eof, 0, 0);
        };

        if is_whitespace(first) {
            return self.whitespace(pos);
        }

        let kind = match first {
            '+' => (1, TokenKind::Plus),
            '*' => (1, TokenKind::Star),
            '(' => (1, TokenKind::LParen),
            ')' => (1, TokenKind::RParen),
            '{' => (1, TokenKind::LBrace),
            '}' => (1, TokenKind::RBrace),
            '[' => (1, TokenKind::LBracket),
            ']' => (1, TokenKind::RBracket),
            '^' => (1, TokenKind::Caret),
            ';' => (1, TokenKind::Semi),
            '?' => (1, TokenKind::Question),
            '-' => self.minus(),
            '>' => self.gt(),
            '<' => self.lt(),
            '|' => self.pipe(),
            '&' => self.amp(),
            '/' => self.slash(pos),
            '!' => self.bang(),
            '.' => self.dot(),
            ':' => self.colon(),
            '=' => self.assign(),
            '\'' => self.char_lit(pos),
            '"' => self.string(pos),
            'a'..='z' | 'A'..='Z' => self.ident(pos),
            '0'..='9' => self.number(pos),
            _ => (1, TokenKind::Invalid),
        };
        return Token::new(kind.1, pos, kind.0);
    }

    fn bump(&mut self) -> Option<char> {
        self.pos += 1;
        self.chars.next()
    }

    fn first(&self) -> Option<char> {
        // next() better optimized then nth(0)
        self.chars.clone().next()
    }

    /// Skip all types whitespaces
    fn whitespace(&mut self, start: u32) -> Token {
        while let Some(first) = self.first() {
            if !is_whitespace(first) {
                break;
            }
            self.bump();
        }
        return Token::new(TokenKind::Whitespace, start, self.pos - start);
    }

    /// `!` `!?` `!=`
    fn bang(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Bang);
        };
        match first {
            '?' => {
                self.bump();
                return (2, TokenKind::Unwrap);
            }
            '=' => {
                self.bump();
                return (2, TokenKind::Ne);
            }
            _ => (1, TokenKind::Bang),
        }
    }

    /// `'c'`
    fn char_lit(&mut self, start: u32) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (0, TokenKind::Literal(LiteralKind::InvalidChar));
        };
        if first == '\\' {
            self.bump();
            self.bump();
        } else {
            self.bump();
        }
        if let Some(first) = self.bump() {
            if first != '\'' {
                return (
                    self.pos - start,
                    TokenKind::Literal(LiteralKind::UnterminatedChar),
                );
            }
            return (self.pos - start, TokenKind::Literal(LiteralKind::Char));
        } else {
            return (
                self.pos - start,
                TokenKind::Literal(LiteralKind::InvalidChar),
            );
        }
    }

    /// `.` `..` `..=
    fn dot(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Dot);
        };
        if first == '.' {
            self.bump();
            let Some(second) = self.first() else {
                return (2, TokenKind::Range);
            };
            match second {
                '=' => {
                    self.bump();
                    return (3, TokenKind::RangeInclude);
                }
                _ => (2, TokenKind::Range),
            }
        } else {
            return (1, TokenKind::Dot);
        }
    }

    /// `/` `//` `/*`
    fn slash(&mut self, start: u32) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Slash);
        };
        match first {
            '/' => {
                self.bump();
                while let Some(current) = self.first() {
                    if current == '\n' {
                        break;
                    }
                    self.bump();
                }
                return (self.pos - start, TokenKind::LineComment);
            }
            '*' => {
                self.bump();
                let mut last = ' ';
                loop {
                    let Some(first) = self.bump() else {
                        break;
                    };
                    if last == '*' && first == '/' {
                        break;
                    }
                    last = first;
                }
                return (self.pos - start, TokenKind::BlockComment);
            }
            _ => (1, TokenKind::Slash),
        }
    }

    /// `:` `:=` `::`
    fn colon(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Colon);
        };
        match first {
            '=' => {
                self.bump();
                return (2, TokenKind::Declare);
            }
            ':' => {
                self.bump();
                return (2, TokenKind::Path);
            }
            _ => (1, TokenKind::Colon),
        }
    }

    /// `=` `==`
    fn assign(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Assign);
        };
        if first == '=' {
            self.bump();
            return (2, TokenKind::Eq);
        } else {
            return (1, TokenKind::Assign);
        }
    }

    /// `-` `->`
    fn minus(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Minus);
        };
        if first == '>' {
            self.bump();
            return (2, TokenKind::Arrow);
        } else {
            return (1, TokenKind::Minus);
        }
    }

    /// `"..."`
    fn string(&mut self, start: u32) -> (u32, TokenKind) {
        let mut found_close = false;
        while let Some(current) = self.bump() {
            if current == '\\' {
                // Skip `\` and symbol after it
                self.bump();
            } else if current == '"' {
                found_close = true;
                break;
            }
        }
        let literal_kind = if found_close {
            LiteralKind::String(StrPrefix::No)
        } else {
            LiteralKind::UnterminatedString
        };
        return (self.pos - start, TokenKind::Literal(literal_kind));
    }

    /// `123` `123.45`
    fn number(&mut self, start: u32) -> (u32, TokenKind) {
        let mut has_dot = false;
        let mut is_invalid = false;
        while let Some(current) = self.first() {
            if current == '.' {
                if has_dot {
                    is_invalid = true;
                } else {
                    has_dot = true;
                }
            } else if current < '0' || current > '9' {
                break;
            }
            self.bump();
        }
        let lit_kind = if has_dot {
            if is_invalid {
                LiteralKind::InvalidFloat
            } else {
                LiteralKind::Float
            }
        } else {
            LiteralKind::Int
        };
        return (self.pos - start, TokenKind::Literal(lit_kind));
    }

    /// Identifier, keyword or prefix with value, e.g., `continue`, `myVar` or prefix with string `f"format string"`
    fn ident(&mut self, start: u32) -> (u32, TokenKind) {
        while let Some(current) = self.first() {
            match current {
                'a'..='z' | 'A'..='Z' | '_' => {
                    let Some(first) = self.bump() else {
                        continue;
                    };
                    if current == 'f' && first == '"' {
                        self.string(0); // Skips string
                        return (
                            self.pos - start,
                            TokenKind::Literal(LiteralKind::String(StrPrefix::Format)),
                        );
                    } else if current == 'r' && first == '"' {
                        self.string(0); // Skips string
                        return (
                            self.pos - start,
                            TokenKind::Literal(LiteralKind::String(StrPrefix::Raw)),
                        );
                    }
                    continue;
                }
                _ => break,
            }
        }
        return (self.pos - start, TokenKind::Ident);
    }

    /// `>` `>=`
    fn gt(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Gt);
        };
        match first {
            '=' => {
                self.bump();
                return (2, TokenKind::Ge);
            }
            _ => (1, TokenKind::Gt),
        }
    }

    /// `<` `<=`
    fn lt(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Lt);
        };
        match first {
            '=' => {
                self.bump();
                return (2, TokenKind::Le);
            }
            _ => (1, TokenKind::Lt),
        }
    }

    /// `&` `&&`
    fn amp(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Amp);
        };
        match first {
            '&' => {
                self.bump();
                return (2, TokenKind::And);
            }
            _ => (1, TokenKind::Amp),
        }
    }

    /// `|` `||`
    fn pipe(&mut self) -> (u32, TokenKind) {
        let Some(first) = self.first() else {
            return (1, TokenKind::Pipe);
        };
        match first {
            '|' => {
                self.bump();
                return (2, TokenKind::Or);
            }
            _ => (1, TokenKind::Pipe),
        }
    }
}
