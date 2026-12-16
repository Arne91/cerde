use std::str::Chars;

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub len: usize,
}

impl Token {
    pub fn new(kind: TokenKind, len: usize) -> Token {
        Token { kind, len }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// A whitespace character sequence.
    Whitespace,
    LineComment,
    BlockComment {
        terminated: bool,
    },
    /// An identifier or keyword, e.g. `ident` or `continue`.
    Ident,
    /// Literal tokens retain illegal numeric suffixes for diagnostics.
    Literals {
        kind: LiteralKind,
        /// Byte offset from the token start, or the token length if absent.
        suffix_start: usize,
    },
    /// `;`
    Semi,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `(`
    OpenParen,
    /// `)`
    CloseParen,
    /// `{`
    OpenBrace,
    /// `}`
    CloseBrace,
    /// `[`
    OpenBracket,
    /// `]`
    CloseBracket,
    /// `@`
    At,
    /// `#`
    Pound,
    /// `~`
    Tilde,
    /// `?`
    Question,
    /// `$`
    Dollar,
    /// `!`
    Bang,
    /// `:`
    Colon,
    /// `=`
    Eq,
    /// `<`
    Lt,
    /// `>`
    Gt,
    /// `-`
    Minus,
    /// `+`
    Plus,
    /// `&`
    And,
    /// `|`
    Or,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `^`
    Caret,
    /// `%`
    Percent,

    /// Unrecognized scalar
    Unknown,

    /// End of file
    Eof,
}

/// Representing the literal types supported by the lexer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiteralKind {
    /// Integers such as `42` and `0xFF`.
    Int { base: Base, empty_int: bool },
    /// Decimal floats such as `1.234` and `1e3`.
    Float { base: Base, empty_exponent: bool },
    /// Character literals such as `'a'`.
    Char { terminated: bool },
    /// `"abc"`
    Str { terminated: bool },
}

/// Base of numeric literal encoding according to its prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Base {
    /// Literal starts with "0b".
    Binary = 2,
    /// Literal starts with "0o".
    Octal = 8,
    /// Literal doesn't contain a prefix.
    Decimal = 10,
    /// Literal starts with "0x"
    Hexadecimal = 16,
}

pub fn tokenize(input: &str) -> impl Iterator<Item = Token> {
    let mut cursor = Cursor::new(input);
    std::iter::from_fn(move || {
        let token = cursor.advance_token();
        if token.kind != TokenKind::Eof {
            Some(token)
        } else {
            None
        }
    })
}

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
        | '\u{0009}'   // tab (\t)
        | '\u{0020}' // space
    )
}

pub fn is_horizontal_whitespace(c: char) -> bool {
    // This is the horizontal space subset of `Pattern_White_Space` as
    // categorized by UAX #31, Section 4.1.
    //
    // Note that this set is stable (ie, it doesn't change with different
    // Unicode versions), so it's ok to just hard-code the values.

    matches!(
        c,
        // Horizontal space characters
        '\u{0009}'   // tab (\t)
        | '\u{0020}' // space
    )
}

pub fn is_id_start(c: char) -> bool {
    c == '_' || unicode_ident::is_xid_start(c)
}

pub fn is_id_continue(c: char) -> bool {
    unicode_ident::is_xid_continue(c)
}

pub fn is_ident(string: &str) -> bool {
    let mut chars = string.chars();
    if let Some(start) = chars.next() {
        is_id_start(start) && chars.all(is_id_continue)
    } else {
        false
    }
}

pub struct Cursor<'a> {
    len_remaining: usize,
    chars: Chars<'a>,
    #[cfg(debug_assertions)]
    prev: char,
}

const EOF_CHAR: char = '\0';

impl<'a> Cursor<'a> {
    pub fn new(input: &'a str) -> Self {
        Cursor {
            len_remaining: input.len(),
            chars: input.chars(),
            #[cfg(debug_assertions)]
            prev: EOF_CHAR,
        }
    }

    pub fn as_str(&self) -> &'a str {
        self.chars.as_str()
    }

    pub(crate) fn prev(&self) -> char {
        #[cfg(debug_assertions)]
        {
            self.prev
        }

        #[cfg(not(debug_assertions))]
        {
            EOF_CHAR
        }
    }

    pub fn first(&self) -> char {
        self.chars.clone().next().unwrap_or(EOF_CHAR)
    }

    pub(crate) fn second(&self) -> char {
        // `.next()` optimizes better than `.nth(1)`
        let mut iter = self.chars.clone();
        iter.next();
        iter.next().unwrap_or(EOF_CHAR)
    }

    pub fn third(&self) -> char {
        // `.next()` optimizes better than `.nth(2)`
        let mut iter = self.chars.clone();
        iter.next();
        iter.next();
        iter.next().unwrap_or(EOF_CHAR)
    }

    pub(crate) fn is_eof(&self) -> bool {
        self.chars.as_str().is_empty()
    }

    pub(crate) fn pos_within_token(&self) -> usize {
        self.len_remaining - self.chars.as_str().len()
    }

    pub(crate) fn reset_pos_within_token(&mut self) {
        self.len_remaining = self.chars.as_str().len();
    }

    pub(crate) fn bump(&mut self) -> Option<char> {
        let c = self.chars.next()?;

        #[cfg(debug_assertions)]
        {
            self.prev = c;
        }

        Some(c)
    }

    pub(crate) fn bump_bytes(&mut self, n: usize) {
        self.chars = self.as_str()[n..].chars();
    }

    pub(crate) fn eat_while(&mut self, mut predicate: impl FnMut(char) -> bool) {
        while predicate(self.first()) && !self.is_eof() {
            self.bump();
        }
    }

    pub fn advance_token(&mut self) -> Token {
        use TokenKind::*;
        let Some(first) = self.bump() else {
            return Token::new(Eof, 0);
        };
        let kind = match first {
            c if is_whitespace(c) => {
                self.eat_while(is_whitespace);
                Whitespace
            }
            c if is_id_start(c) => {
                self.eat_while(is_id_continue);
                Ident
            }
            '0'..='9' => {
                let kind = self.number(first);
                let suffix_start = self.pos_within_token();
                if is_id_start(self.first()) {
                    self.bump();
                    self.eat_while(is_id_continue);
                }
                Literals { kind, suffix_start }
            }
            '"' | '\'' => {
                let terminated = self.quoted(first);
                let kind = if first == '"' {
                    LiteralKind::Str { terminated }
                } else {
                    LiteralKind::Char { terminated }
                };
                Literals {
                    kind,
                    suffix_start: self.pos_within_token(),
                }
            }
            '/' if self.first() == '/' => {
                let rest = self.as_str();
                self.bump_bytes(
                    memchr::memchr2(b'\r', b'\n', rest.as_bytes()).unwrap_or(rest.len()),
                );
                LineComment
            }
            '/' if self.first() == '*' => {
                self.bump();
                let terminated = self.block_comment();
                BlockComment { terminated }
            }
            '/' => Slash,
            ';' => Semi,
            ',' => Comma,
            '.' => Dot,
            '(' => OpenParen,
            ')' => CloseParen,
            '{' => OpenBrace,
            '}' => CloseBrace,
            '[' => OpenBracket,
            ']' => CloseBracket,
            '@' => At,
            '#' => Pound,
            '~' => Tilde,
            '?' => Question,
            '$' => Dollar,
            '!' => Bang,
            ':' => Colon,
            '=' => Eq,
            '<' => Lt,
            '>' => Gt,
            '-' => Minus,
            '+' => Plus,
            '&' => And,
            '|' => Or,
            '*' => Star,
            '^' => Caret,
            '%' => Percent,
            _ => Unknown,
        };
        let len = self.pos_within_token();
        self.reset_pos_within_token();
        Token::new(kind, len)
    }

    fn block_comment(&mut self) -> bool {
        let mut depth = 1usize;
        while let Some(c) = self.bump() {
            match (c, self.first()) {
                ('/', '*') => {
                    self.bump();
                    depth += 1;
                }
                ('*', '/') => {
                    self.bump();
                    depth -= 1;
                    if depth == 0 {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn quoted(&mut self, quote: char) -> bool {
        debug_assert_eq!(self.prev(), quote);
        while !matches!(self.first(), '\r' | '\n') {
            match self.bump() {
                None => break,
                Some(c) if c == quote => return true,
                Some('\\') if !matches!(self.first(), '\r' | '\n') => {
                    self.bump();
                }
                _ => {}
            }
        }
        false
    }

    // Consume out-of-base decimal digits and misplaced separators for recovery.
    fn digits(&mut self, base: Base) -> bool {
        let mut has_digit = false;
        self.eat_while(|c| {
            has_digit |= c.is_digit(base as u32);
            c == '_' || c.is_ascii_digit() || (base == Base::Hexadecimal && c.is_ascii_hexdigit())
        });
        has_digit
    }

    fn number(&mut self, first: char) -> LiteralKind {
        use Base::*;
        let base = match (first, self.first()) {
            ('0', 'b') => Binary,
            ('0', 'o') => Octal,
            ('0', 'x') => Hexadecimal,
            _ => Decimal,
        };
        if base != Decimal {
            self.bump();
            return LiteralKind::Int {
                base,
                empty_int: !self.digits(base),
            };
        }

        self.digits(base);
        let fraction = self.first() == '.' && self.second().is_ascii_digit();
        if fraction {
            self.bump();
            self.digits(base);
        }
        if matches!(self.first(), 'e' | 'E') {
            self.bump();
            if matches!(self.first(), '+' | '-') {
                self.bump();
            }
            return LiteralKind::Float {
                base,
                empty_exponent: !self.digits(base),
            };
        }
        if fraction {
            LiteralKind::Float {
                base,
                empty_exponent: false,
            }
        } else {
            LiteralKind::Int {
                base,
                empty_int: false,
            }
        }
    }
}
