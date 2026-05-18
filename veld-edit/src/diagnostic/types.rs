//! Diagnostic — a single diagnostic message attached to a text range.

use crate::decoration::TextRange;
use crate::diagnostic::Severity;

/// A diagnostic message (error, warning, etc.) at a specific location.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    range: TextRange,
    severity: Severity,
    message: String,
    source: String,
    code: Option<String>,
}

impl Diagnostic {
    pub fn new(range: TextRange, severity: Severity, message: &str) -> Self {
        Self {
            range,
            severity,
            message: message.to_owned(),
            source: String::new(),
            code: None,
        }
    }

    pub fn with_source(mut self, source: &str) -> Self {
        self.source = source.to_owned();
        self
    }

    pub fn with_code(mut self, code: &str) -> Self {
        self.code = Some(code.to_owned());
        self
    }

    pub fn range(&self) -> &TextRange {
        &self.range
    }
    pub fn severity(&self) -> Severity {
        self.severity
    }
    pub fn message(&self) -> &str {
        &self.message
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }
}
