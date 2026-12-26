use std::sync::LazyLock;
use strum::{AsRefStr, EnumIter, EnumString, IntoEnumIterator};

pub const ATOM_WHITESPACE: char = ' ';
pub const ATOM_DOT: char = '.';
pub const ATOM_UNDERSCORE: char = '_';
pub const ATOM_DOUBLE_QUOTE: char = '"';
pub const ATOM_SINGLE_QUOTE: char = '\'';

pub const FLOAT_SUFFIX: char = 'f';
pub const DOUBLE_SUFFIX: char = 'd';
pub const SINGLE_LINE_COMMENT_START: &str = "//";
pub const MULTI_LINE_COMMENT_START: &str = "/*";
pub const MULTI_LINE_COMMENT_END: &str = "*/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, EnumString)]
pub enum Keyword {
    #[strum(serialize = "use")]
    Use,
    #[strum(serialize = "const")]
    Const,
    #[strum(serialize = "static")]
    Static,
    #[strum(serialize = "var")]
    Var,
    #[strum(serialize = "struct")]
    Struct,
    #[strum(serialize = "enum")]
    Enum,
    #[strum(serialize = "if")]
    If,
    #[strum(serialize = "else")]
    Else,
    #[strum(serialize = "while")]
    While,
    #[strum(serialize = "return")]
    Return,
    #[strum(serialize = "null")]
    Null,
    #[strum(serialize = "this")]
    ThisInstance,
    #[strum(serialize = "This")]
    ThisType,
    #[strum(serialize = "for")]
    For,
    #[strum(serialize = "break")]
    Break,
    #[strum(serialize = "continue")]
    Continue,
    #[strum(serialize = "defer")]
    Defer,
    #[strum(serialize = "f750")]
    F750Embed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, EnumString, EnumIter)]
pub enum Operator {
    #[strum(serialize = "=")]
    Assign,
    #[strum(serialize = "+")]
    Plus,
    #[strum(serialize = "-")]
    Minus,
    #[strum(serialize = "*")]
    Asterisk,
    #[strum(serialize = "/")]
    Slash,
    #[strum(serialize = "%")]
    Percent,
    #[strum(serialize = "==")]
    Equal,
    #[strum(serialize = "!=")]
    NotEqual,
    #[strum(serialize = "<")]
    LessThan,
    #[strum(serialize = ">")]
    GreaterThan,
    #[strum(serialize = "<=")]
    LessThanOrEqual,
    #[strum(serialize = ">=")]
    GreaterThanOrEqual,
    #[strum(serialize = "!")]
    LogicalNot,
    #[strum(serialize = "&&")]
    LogicalAnd,
    #[strum(serialize = "||")]
    LogicalOr,
    #[strum(serialize = "&")]
    Ampersand,
    #[strum(serialize = "|")]
    Pipe,
    #[strum(serialize = "@")]
    At,
    #[strum(serialize = "$")]
    Dollar,
}

impl Operator {
    pub const LENGTH_SORTED: LazyLock<Vec<Operator>> = LazyLock::new(|| {
        let mut ops: Vec<Operator> = Operator::iter().collect();
        ops.sort_by(|a, b| b.as_ref().len().cmp(&a.as_ref().len()));
        ops
    });

    pub fn max_length() -> usize {
        Self::iter()
            .map(|c| c.as_ref().chars().count())
            .max()
            .unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, EnumString)]
pub enum Punctuation {
    #[strum(serialize = ".")]
    Dot,
    #[strum(serialize = ",")]
    Comma,
    #[strum(serialize = ";")]
    Semicolon,
    #[strum(serialize = ":")]
    Colon,
    #[strum(serialize = "(")]
    OpenParen,
    #[strum(serialize = ")")]
    CloseParen,
    #[strum(serialize = "{")]
    OpenBrace,
    #[strum(serialize = "}")]
    CloseBrace,
    #[strum(serialize = "[")]
    OpenBracket,
    #[strum(serialize = "]")]
    CloseBracket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, EnumString)]
pub enum NumberRadix {
    #[strum(serialize = "b")]
    Binary,
    #[strum(serialize = "o")]
    Octal,
    #[strum(serialize = "d")]
    Decimal,
    #[strum(serialize = "x")]
    Hexadecimal,
}

impl NumberRadix {
    pub fn radix(&self) -> u32 {
        match self {
            NumberRadix::Binary => 2,
            NumberRadix::Octal => 8,
            NumberRadix::Decimal => 10,
            NumberRadix::Hexadecimal => 16,
        }
    }
}