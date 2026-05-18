//! Diagnostics — errors, warnings, and hints attached to text ranges.

mod diagnostic_set;
mod severity;
#[cfg(test)]
mod tests;
mod types;

pub use diagnostic_set::DiagnosticSet;
pub use severity::Severity;
pub use types::Diagnostic;
