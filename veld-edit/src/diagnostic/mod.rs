//! Diagnostics — errors, warnings, and hints attached to text ranges.

mod decorations;
mod diagnostic_set;
mod severity;
#[cfg(test)]
mod tests;
mod types;

pub use decorations::decorations_from_diagnostics;
pub use decorations::{STYLE_ERROR, STYLE_HINT, STYLE_INFO, STYLE_WARNING};
pub use diagnostic_set::DiagnosticSet;
pub use severity::Severity;
pub use types::Diagnostic;
