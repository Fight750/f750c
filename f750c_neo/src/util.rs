use std::fmt::Debug;
use crate::atoms;
use crate::lexer::LexerSourceToken;

#[derive(Debug, Clone)]
pub struct TokenStream<T: Sized + Debug + Clone> {
    tokens: Vec<T>,
    pub cur: usize,
}

impl<T: Sized + Debug + Clone> TokenStream<T> {
    pub fn new(tokens: Vec<T>) -> Self {
        Self {
            tokens,
            cur: 0,
        }
    }

    pub fn from_slice(tokens: &[T]) -> Self {
        Self {
            tokens: tokens.to_vec(),
            cur: 0,
        }
    }

    pub fn peek(&self) -> Option<&T> {
        self.tokens.get(self.cur)
    }

    pub fn peek_or_panic(&self) -> &T {
        self.peek().expect("peek_expect failed: no more tokens")
    }

    pub fn next(&mut self) -> Option<&T> {
        let token = self.tokens.get(self.cur);
        if token.is_some() {
            self.cur += 1;
        }
        token
    }

    pub fn next_or_panic(&mut self) -> &T {
        self.next().expect("next_expect failed: no more tokens")
    }

    pub fn expect(&mut self, pred: impl FnOnce(&T) -> bool) {
        if !self.consume(pred) {
            panic!("expect failed");
        }
    }

    pub fn consume(&mut self, pred: impl FnOnce(&T) -> bool) -> bool {
        if let Some(token) = self.peek() {
            if pred(token) {
                self.next();
                return true;
            }
        }
        false
    }

    pub fn consume_or_panic(&mut self, pred: impl FnOnce(&T) -> bool) {
        if !self.consume(pred) {
            panic!("consume_or_panic panicked");
        }
    }

    pub fn has_more(&self) -> bool {
        self.cur < self.tokens.len()
    }
}

impl TokenStream<LexerSourceToken> {
    pub fn peek_n(&self, n: usize) -> Option<String> {
        let mut ret = String::new();
        for i in 0..n {
            let Some(token) = self.tokens.get(self.cur + i) else {
                return None;
            };
            ret.push(token.1);
        }

        Some(ret)
    }

    pub fn expect_char_or_panic(&mut self, ch: char) {
        if !self.consume(|token| token.1 == ch) {
            panic!("expect_char_or_panic failed: expected '{}'", ch);
        }
    }

    pub fn consume_char(&mut self, ch: char) -> bool {
        self.consume(|token| token.1 == ch)
    }

    pub fn consume_multi(&mut self, pat: &str) -> bool {
        let Some(peeked) = self.peek_n(pat.len()) else {
            return false;
        };

        if peeked == pat {
            for _ in 0..pat.len() {
                self.next();
            }
            return true;
        }

        false
    }

    pub fn expect_multi(&mut self, pat: &str) {
        if !self.consume_multi(pat) {
            panic!("expect_multi failed: expected '{}'", pat);
        }
    }

    pub fn next_word(&mut self) -> Option<String> {
        if !self.has_more() {
            return None;
        }

        let mut ret = String::new();
        while self.has_more() {
            let ch = *self.peek_or_panic();
            if ch.1.is_alphabetic() || ch.1 == atoms::ATOM_UNDERSCORE {
                ret.push(ch.1);
                self.next();
            }
            else {
                break;
            }
        }

        Some(ret)
    }

    pub fn next_non_whitespace(&mut self) -> Option<LexerSourceToken> {
        while let Some(token) = self.next() {
            if !token.1.is_whitespace() {
                return Some(*token);
            }
        }
        None
    }

    pub fn next_non_whitespace_or_panic(&mut self) -> LexerSourceToken {
        self.next_non_whitespace().expect("next_non_whitespace_or_panic failed: no more tokens")
    }

    pub fn peek_non_whitespace_or_panic(&self) -> LexerSourceToken {
        let mut cur = self.cur;
        while let Some(token) = self.tokens.get(cur) {
            if !token.1.is_whitespace() {
                return *token;
            }
            cur += 1;
        }
        panic!("peek_non_whitespace_or_panic failed: no more tokens");
    }

    pub fn peek_excluding_whitespace(&self) -> Option<LexerSourceToken> {
        let Some(ret) = self.peek() else {
            return None;
        };

        if ret.1.is_whitespace() {
            return None;
        }

        Some(*ret)
    }

    pub fn skip_whitespace(&mut self) {
        while let Some(&(i, c)) = self.peek() {
            if c.is_whitespace() {
                self.next();
            } else {
                break;
            }
        }
    }

    pub fn skip_until_eol(&mut self) {
        while let Some(&(i, c)) = self.peek() {
            if c == '\n' {
                break;
            }
            self.next();
        }
    }
}