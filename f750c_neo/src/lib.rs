use crate::diagnostic::DiagnosticContext;

pub mod lexer;
mod util;
mod atoms;
pub mod source;
mod types;
mod constants;
pub mod diagnostic;

#[derive(Debug, Clone)]
pub struct CompilerContext {
    pub diagnostics: DiagnosticContext,
}

impl CompilerContext {
    pub fn new() -> Self {
        Self {
            diagnostics: DiagnosticContext::new(),
        }
    }
}