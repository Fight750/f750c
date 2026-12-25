use thiserror::Error;
use crate::types::Type;
use crate::util::TokenStream;

#[derive(Debug, Error)]
pub enum LexerError {

}
pub type LexerResult<T> = Result<T, LexerError>;

#[derive(Debug, Clone, PartialEq)]
pub enum LexerToken {
    EOF,
    Invalid,

    // Identifiers and important values
    Ident(String),
    Type(Type),

    // Keywords
    KeywordUse,
    KeywordStruct,
    KeywordStatic,
    KeywordVar,
    KeywordIf,
    KeywordElse,
    KeywordWhile,
    KeywordReturn,
    KeywordNull,
    KeywordThisInstance,
    KeywordThisType,

    // Operators
    OpAssign,
    OpPlus,
    OpMinus,
    OpAsterisk,
    OpSlash,
    OpPercent,
    OpEqual,
    OpNotEqual,
    OpLessThan,
    OpGreaterThan,
    OpLessThanOrEqual,
    OpGreaterThanOrEqual,
    OpLogicalNot,
    OpLogicalAnd,
    OpLogicalOr,
    OpAmpersand,
    OpPipe,

    // Punctuation
    PuncLeftParen,
    PuncRightParen,
    PuncLeftBrace,
    PuncRightBrace,
    PuncLeftBracket,
    PuncRightBracket,
    PuncDot,
    PuncComma,
    PuncColon,
    PuncSemicolon,
    PuncQuestionMark
}
pub type LexerTokenStream = TokenStream<LexerToken>;

pub fn lex_line(line: &str) -> LexerResult<Vec<LexerToken>> {
    let line = line.trim_start()
        .trim_end();

    let mut stream = TokenStream::new(line.chars().into_iter().collect());

    todo!()
}