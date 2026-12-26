use crate::source::SourceSpan;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Fatal,
    Error,
    Warn,
    Note,
    Help,
}

impl Severity {
    pub fn is_error(&self) -> bool {
        matches!(self, Severity::Fatal | Severity::Error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
pub enum DiagnosticCode {
    F000Unknown,

    E010InvalidRadixPrefix,
}

impl DiagnosticCode {
    pub fn get_severity(&self) -> Severity {
        let num = *self as u64;
        if num <= 10 {
            Severity::Fatal
        }
        else if num <= 10000 {
            Severity::Error
        }
        else if num <= 100000 {
            Severity::Warn
        }
        else if num <= 1000000 {
            Severity::Note
        }
        else {
            Severity::Help
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticLabel {
    pub message: Option<String>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub labels: Vec<DiagnosticLabel>,
    pub notes: Vec<String>,
}

impl Diagnostic {
    pub fn new(severity: Severity, message: impl Into<String>) -> Self {
        Self {
            severity,
            message: message.into(),
            labels: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self::new(Severity::Error, message)
    }

    pub fn with_label(mut self, span: SourceSpan, message: impl Into<String>) -> Self {
        self.labels.push(DiagnosticLabel {
            span,
            message: Some(message.into()),
        });

        self
    }

    pub fn with_span(mut self, span: SourceSpan) -> Self {
        self.labels.push(DiagnosticLabel {
            span,
            message: None,
        });

        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct DiagnosticContext {
    pub diagnostics: Vec<Diagnostic>,
}

impl DiagnosticContext {
    pub fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
        }
    }

    pub fn emit(&mut self, diagnostic: impl Into<Diagnostic>) {
        self.diagnostics.push(diagnostic.into());
    }

    pub fn has_error(&self) -> bool {
        self.diagnostics.iter()
            .any(|d| d.severity.is_error())
    }
}