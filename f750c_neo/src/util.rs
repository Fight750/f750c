use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct TokenStream<T: Sized + Debug + Clone> {
    tokens: Vec<T>,
    cur: usize,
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
}