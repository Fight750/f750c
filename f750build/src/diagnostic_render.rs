use codespan_reporting::diagnostic::{
    Diagnostic as CsDiagnostic, Label as CsLabel, Severity as CsSeverity,
};
use codespan_reporting::files;
use codespan_reporting::files::SimpleFiles;
use codespan_reporting::term::Config;
use codespan_reporting::term::termcolor::{ColorChoice, StandardStream};
use f750c_neo::diagnostic::{Diagnostic, DiagnosticContext, DiagnosticLabel, Severity};
use f750c_neo::source::SourceMap;

#[derive(Debug)]
pub struct DiagnosticRenderer {
    config: Config,
    writer: StandardStream,
}

impl DiagnosticRenderer {
    pub fn new() -> Self {
        Self {
            config: Config::default(),
            writer: StandardStream::stderr(ColorChoice::Auto),
        }
    }

    pub fn render(&self, sources: &SourceMap, diagnostic: &Diagnostic) -> Result<(), files::Error> {
        let diagnostic = to_cs_diagnostic(diagnostic);
        let mut writer = self.writer.lock();
        let files = get_simple_files(sources);

        codespan_reporting::term::emit_to_write_style(&mut writer, &self.config, &files, &diagnostic)
    }

    pub fn render_all(&self, sources: &SourceMap, diagnostics: &DiagnosticContext) -> Result<(), files::Error> {
        for diagnostic in &diagnostics.diagnostics {
            self.render(sources, diagnostic)?;
        }

        Ok(())
    }
}
pub fn to_cs_severity(severity: Severity) -> CsSeverity {
    match severity {
        Severity::Fatal => CsSeverity::Error,
        Severity::Error => CsSeverity::Error,
        Severity::Warn => CsSeverity::Warning,
        Severity::Note => CsSeverity::Note,
        Severity::Help => CsSeverity::Help,
    }
}

pub fn to_cs_label(label: &DiagnosticLabel) -> CsLabel<usize> {
    let file = label.span.file.0;
    let range = label.span.start..label.span.end;
    CsLabel::primary(file, range).with_message(label.message.clone().unwrap_or_default())
}

pub fn to_cs_diagnostic(diagnostic: &Diagnostic) -> CsDiagnostic<usize> {
    CsDiagnostic::new(to_cs_severity(diagnostic.severity))
        .with_message(diagnostic.message.clone())
        .with_labels(diagnostic.labels.iter().map(to_cs_label).collect())
        .with_notes(diagnostic.notes.clone())
}

fn get_simple_files(sources: &SourceMap) -> SimpleFiles<String, String> {
    let mut simple_files = SimpleFiles::new();
    for (id, source_file) in &sources.map {
        simple_files.add(source_file.path.to_string(), source_file.content.clone());
    }
    simple_files
}