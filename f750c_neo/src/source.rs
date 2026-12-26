use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::{fmt, io};
use std::path::{Path, PathBuf};
use thiserror::Error;
use crate::constants;

#[derive(Debug, Error)]
pub enum SourceProcessingError {
    #[error("Invalid path segment: {0}")]
    InvalidPathSegment(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}
pub type SourceProcessingResult<T> = Result<T, SourceProcessingError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceId(pub usize);

#[derive(Debug, Clone)]
pub struct SourceMap {
    pub map: HashMap<SourceId, SourceFile>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn add_source_file(&mut self, source_file: SourceFile) -> SourceId {
        let id = SourceId(self.map.len());
        self.map.insert(id, source_file);
        id
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PathIdentifier {
    pub components: Vec<String>,
}

impl PathIdentifier {
    pub fn from_path(path: &Path) -> SourceProcessingResult<Self> {
        let components = path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();

        let ident_regex = constants::ident_regex();
        for comp in &components {
            let comp: &String = comp;
            if !ident_regex.is_match(comp) {
                return Err(SourceProcessingError::InvalidPathSegment(comp.clone()));
            }
        }

        let ret = Self {
            components
        };

        Ok(ret)
    }

    pub fn to_string(&self) -> String {
        self.components.join(".")
    }
}

impl Display for PathIdentifier {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathIdentifier,
    pub content: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    pub fn new(path: PathIdentifier, content: String) -> Self {
        let line_starts = content
            .lines()
            .scan(0, |state, line| {
                let start = *state;
                *state += line.len() + 1; // +1 for the newline character
                Some(start)
            })
            .collect();

        Self {
            path,
            content,
            line_starts,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceSpan {
    pub file: SourceId,
    pub start: usize,
    pub end: usize,
}

impl SourceSpan {
    pub fn new(file: SourceId, start: usize, end: usize) -> Self {
        Self {
            file,
            start,
            end,
        }
    }
}

impl Display for SourceSpan {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}