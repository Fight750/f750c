use std::fmt::Display;
use std::str::FromStr;
use log::debug;
use strum::IntoEnumIterator;
use thiserror::Error;
use crate::{atoms, CompilerContext};
use crate::atoms::{Keyword, NumberRadix, Operator, Punctuation, ATOM_DOT};
use crate::diagnostic::Diagnostic;
use crate::source::{SourceId, SourceSpan};
use crate::types::{PrimitiveType, Type};
use crate::util::TokenStream;

#[derive(Debug, Clone, Error)]
pub enum LexerError {
    #[error("Invalid radix prefix: {0}")]
    InvalidRadixPrefix(char),
    #[error("Unexpected character: {0}")]
    UnexpectedCharacter(char),
    #[error("Invalid number literal")]
    InvalidNumberLiteral,
    #[error("Numeric overflow")]
    NumericOverflow,
    #[error("Unexpected end of file")]
    UnexpectedEOF,
    #[error("Unterminated string literal")]
    UnterminatedStringLiteral,
    #[error("Unterminated character literal")]
    UnterminatedCharLiteral,
}
pub type LexerResult<T> = Result<T, LexerError>;

impl LexerError {
    pub fn with_span(self, span: SourceSpan) -> LexerErrorSpanned {
        LexerErrorSpanned {
            err: self,
            span,
        }
    }

    pub fn get_diagnostic(self, span: SourceSpan) -> Diagnostic {
        match self {
            LexerError::InvalidRadixPrefix(c) => Diagnostic::error(format!("Invalid radix specifier '{c}', accepted values are 'b', 'o', 'd', 'x'"))
                .with_span(span),
            LexerError::UnexpectedCharacter(c) => Diagnostic::error(format!("Unexpected character '{c}'.")).with_span(span),
            LexerError::InvalidNumberLiteral => Diagnostic::error("Invalid number literal.").with_span(span),
            LexerError::NumericOverflow => Diagnostic::error("Numeric overflow.").with_span(span),
            LexerError::UnexpectedEOF => Diagnostic::error("Unexpected end of file.").with_span(span),
            LexerError::UnterminatedStringLiteral => Diagnostic::error("Unterminated string literal.").with_span(span),
            LexerError::UnterminatedCharLiteral => Diagnostic::error("Unterminated character literal.").with_span(span),
        }
    }
}

#[derive(Debug, Clone, Error)]
pub struct LexerErrorSpanned {
    pub err: LexerError,
    pub span: SourceSpan,
}
pub type LexerResultSpanned<T> = Result<T, LexerErrorSpanned>;

impl From<LexerErrorSpanned> for Diagnostic {
    fn from(value: LexerErrorSpanned) -> Self {
        value.err.get_diagnostic(value.span)
    }
}

impl Display for LexerErrorSpanned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}", self.err, self.span)
    }
}

#[derive(Debug, Clone)]
pub struct LexerToken {
    pub kind: TokenKind,
    pub span: SourceSpan,
}

impl LexerToken {
    pub fn new(kind: TokenKind, span: SourceSpan) -> Self {
        Self {
            kind,
            span
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    EOF,
    Invalid,
    Ident(String),
    Primitive(PrimitiveType),
    Keyword(Keyword),
    Op(Operator),
    Punct(Punctuation),
    IntLiteral(u64),
    FloatLiteral(f32),
    DoubleLiteral(f64),
    StringLiteral(String),
    CharLiteral(char),
    Error,
}
pub type LexerTokenStream = TokenStream<LexerToken>;
pub type LexerSourceToken = (usize, char);

pub fn lex_source(content: &str, src: SourceId, line_offset: usize, ctx: &mut CompilerContext) -> LexerResultSpanned<Vec<LexerToken>> {
    let mut stream: TokenStream<LexerSourceToken> = TokenStream::new(content.char_indices().into_iter().collect());
    let mut ret = Vec::new();

    while stream.has_more() {
        // skip whitespace
        stream.skip_whitespace();

        try_consume_comments(&mut stream);

        let first = stream.peek_non_whitespace_or_panic();
        let start = first.0;
        let res: LexerResult<TokenKind> = match first {
            // number literals
            ch if ch.1.is_digit(10) => {
                lex_number_literal(&mut stream)
            }
            // string literals
            ch if ch.1 == atoms::ATOM_DOUBLE_QUOTE => {
                lex_string_literal(&mut stream)
                    .map(|c| TokenKind::StringLiteral(c))
            }
            // char literals
            ch if ch.1 == atoms::ATOM_SINGLE_QUOTE => {
                lex_char_literal(&mut stream)
                    .map(|c| TokenKind::CharLiteral(c))
            }
            // names
            ch if ch.1.is_alphabetic() || ch.1 == atoms::ATOM_UNDERSCORE => {
                lex_word(&mut stream)
            }
            ch => lex_fallback(&mut stream)
        };

        let end = stream.peek()
            .map(|c| c.0)
            .unwrap_or(content.len());
        let span = SourceSpan::new(src, line_offset + start, line_offset + end);

        match res {
            Ok(t) => {
                ret.push(LexerToken::new(t, span));
            }
            Err(e) => {
                let diag = e.get_diagnostic(span);
                ctx.diagnostics.emit(diag);
                ret.push(LexerToken::new(TokenKind::Error, span));
            }
        }
    }

    Ok(ret)
}

fn try_consume_comments(stream: &mut TokenStream<LexerSourceToken>) {
    // comments
    if stream.consume_multi(atoms::SINGLE_LINE_COMMENT_START) {
        stream.skip_until_eol();
        return;
    }

    if stream.consume_multi(atoms::MULTI_LINE_COMMENT_START) {
        while stream.has_more() {
            if stream.consume_multi(atoms::MULTI_LINE_COMMENT_END) {
                break;
            }
            stream.next();
        }
    }
}

fn lex_word(stream: &mut TokenStream<LexerSourceToken>) -> LexerResult<TokenKind> {
    let Some(word) = stream.next_word() else {
        return Err(LexerError::UnexpectedEOF);
    };

    // keywords
    if let Ok(kw) = Keyword::from_str(&word) {
        return Ok(TokenKind::Keyword(kw));
    };

    if let Ok(t) = PrimitiveType::from_str(&word) {
        return Ok(TokenKind::Primitive(t));
    }

    Ok(TokenKind::Ident(word))
}

fn lex_string_literal(stream: &mut TokenStream<LexerSourceToken>) -> LexerResult<String> {
    let mut ret = String::new();

    // consume the opening quote
    stream.expect_multi(&atoms::ATOM_DOUBLE_QUOTE.to_string());

    while stream.has_more() {
        let ch = *stream.next()
            .ok_or(LexerError::UnterminatedStringLiteral)?;

        match ch.1 {
            atoms::ATOM_DOUBLE_QUOTE => {
                return Ok(ret);
            }
            '\\' => {
                let next = stream.next()
                    .ok_or(LexerError::UnterminatedStringLiteral)?;

                match next.1 {
                    'n' => ret.push('\n'),
                    'r' => ret.push('\r'),
                    't' => ret.push('\t'),
                    '\\' => ret.push('\\'),
                    '"' => ret.push('"'),
                    _ => return Err(LexerError::UnexpectedCharacter(next.1)),
                }
            }
            _ => {
                ret.push(ch.1);
            }
        }
    }

    Err(LexerError::UnterminatedStringLiteral)
}

fn lex_char_literal(stream: &mut TokenStream<LexerSourceToken>) -> LexerResult<char> {
    // consume the opening quote
    stream.expect_char_or_panic(atoms::ATOM_SINGLE_QUOTE);

    let ch = *stream.next()
        .ok_or(LexerError::UnterminatedCharLiteral)?;
    let ret = match ch.1 {
        '\\' => {
            let next = stream.next()
                .ok_or(LexerError::UnterminatedCharLiteral)?;
            match next.1 {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '\\' => '\\',
                '\'' => '\'',
                _ => return Err(LexerError::UnexpectedCharacter(next.1)),
            }
        }
        _ => ch.1,
    };

    // consume the closing quote
    if !stream.consume_char(atoms::ATOM_SINGLE_QUOTE) {
        return Err(LexerError::UnterminatedCharLiteral);
    }

    Ok(ret)
}

fn lex_number_literal(stream: &mut TokenStream<LexerSourceToken>) -> LexerResult<TokenKind> {
    let mut radix = NumberRadix::Decimal;
    let mut chars = String::new();
    let mut float_mode = false;
    let mut use_float_type = false;

    let first = stream.next_non_whitespace_or_panic();
    chars.push(first.1);

    if first.1 == '0' {
        if let Some(next) = stream.peek() {
            if let Ok(radix_prefix) = NumberRadix::from_str(&next.1.to_string()) {
                radix = radix_prefix;
                stream.next();
                chars.clear();
            }
        }
    }

    let is_decimal = radix.radix() == 10;

    while let Some(next) = stream.peek() {
        let ch = next.1;

        match ch {
            // Consume a digit of the current radix.
            ch if ch.is_digit(radix.radix()) => {
                chars.push(ch);
                stream.next();
            }

            // Consume the decimal point.
            '.' if is_decimal && !float_mode => {
                float_mode = true;
                chars.push(ch);
                stream.next();
            }

            // Consume the floating-point suffix.
            atoms::FLOAT_SUFFIX if is_decimal => {
                use_float_type = true;
                stream.next();
                break;
            }

            atoms::DOUBLE_SUFFIX if is_decimal => {
                float_mode = true;
                stream.next();
                break;
            }

            // Reject invalid digits and numeric suffixes.
            ch if ch.is_ascii_alphanumeric() || ch == '_' => {
                return Err(LexerError::UnexpectedCharacter(ch));
            }

            // The character belongs to the next token.
            _ => break,
        }
    }

    // A radix prefix must be followed by at least one digit.
    if chars.is_empty() {
        return Err(LexerError::InvalidNumberLiteral);
    }

    // Reject invalid characters following a floating-point suffix.
    if let Some(next) = stream.peek() {
        if next.1.is_ascii_alphanumeric() || next.1 == '_' {
            return Err(LexerError::UnexpectedCharacter(next.1));
        }
    }

    // Explicit single-precision floating-point literal.
    if use_float_type {
        let value = chars.parse::<f32>()
            .map_err(|_| LexerError::InvalidNumberLiteral)?;

        if !value.is_finite() {
            return Err(LexerError::NumericOverflow);
        }

        return Ok(TokenKind::FloatLiteral(value));
    }

    // Implicit double-precision floating-point literal.
    if float_mode {
        let value = chars.parse::<f64>()
            .map_err(|_| LexerError::InvalidNumberLiteral)?;

        if !value.is_finite() {
            return Err(LexerError::NumericOverflow);
        }

        return Ok(TokenKind::DoubleLiteral(value));
    }

    // Integer literal.
    let value = u64::from_str_radix(&chars, radix.radix())
        .map_err(|err| match err.kind() {
            std::num::IntErrorKind::PosOverflow => LexerError::NumericOverflow,
            _ => LexerError::InvalidNumberLiteral,
        })?;

    Ok(TokenKind::IntLiteral(value))
}

fn lex_fallback(stream: &mut TokenStream<LexerSourceToken>) -> LexerResult<TokenKind> {
    // operators
    for op in Operator::LENGTH_SORTED.iter() {
        if stream.consume_multi(op.as_ref()) {
            return Ok(TokenKind::Op(*op));
        }
    }

    let first = stream.next_non_whitespace_or_panic();

    // punct
    if let Ok(punct) = Punctuation::from_str(&first.1.to_string()) {
        return Ok(TokenKind::Punct(punct));
    }

    Err(LexerError::UnexpectedCharacter(first.1))
}