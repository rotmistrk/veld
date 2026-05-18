//! Tests for diagnostic model.

#[cfg(test)]
mod tests {
    use crate::decoration::TextRange;
    use crate::diagnostic::{decorations_from_diagnostics, Diagnostic, DiagnosticSet, Severity};

    #[test]
    fn severity_ordering() {
        assert!(Severity::Hint < Severity::Info);
        assert!(Severity::Info < Severity::Warning);
        assert!(Severity::Warning < Severity::Error);
    }

    #[test]
    fn diagnostic_construction() {
        let range = TextRange::single_line(5, 0, 10);
        let d = Diagnostic::new(range, Severity::Error, "undefined variable")
            .with_source("rustc")
            .with_code("E0425");
        assert_eq!(d.severity(), Severity::Error);
        assert_eq!(d.message(), "undefined variable");
        assert_eq!(d.source(), "rustc");
        assert_eq!(d.code(), Some("E0425"));
        assert_eq!(d.range().start_line(), 5);
    }

    #[test]
    fn diagnostic_set_add_and_query() {
        let mut set = DiagnosticSet::new();
        set.add(Diagnostic::new(TextRange::single_line(1, 0, 5), Severity::Error, "err").with_source("a"));
        set.add(Diagnostic::new(TextRange::single_line(1, 6, 10), Severity::Warning, "warn").with_source("b"));
        set.add(Diagnostic::new(TextRange::single_line(3, 0, 2), Severity::Hint, "hint").with_source("a"));

        assert_eq!(set.len(), 3);
        assert_eq!(set.error_count(), 1);
        assert_eq!(set.warning_count(), 1);
        assert_eq!(set.by_line(1).len(), 2);
        assert_eq!(set.by_line(3).len(), 1);
        assert_eq!(set.by_severity(Severity::Hint).len(), 1);
    }

    #[test]
    fn diagnostic_set_clear_source() {
        let mut set = DiagnosticSet::new();
        set.add(Diagnostic::new(TextRange::single_line(0, 0, 1), Severity::Error, "e1").with_source("rustc"));
        set.add(Diagnostic::new(TextRange::single_line(1, 0, 1), Severity::Warning, "w1").with_source("clippy"));
        set.add(Diagnostic::new(TextRange::single_line(2, 0, 1), Severity::Error, "e2").with_source("rustc"));

        set.clear_source("rustc");
        assert_eq!(set.len(), 1);
        assert_eq!(set.all()[0].source(), "clippy");
    }

    #[test]
    fn diagnostic_set_empty() {
        let set = DiagnosticSet::new();
        assert!(set.is_empty());
        assert_eq!(set.error_count(), 0);
        assert_eq!(set.by_line(0).len(), 0);
    }

    #[test]
    fn decorations_from_diagnostics_produces_pairs() {
        let mut set = DiagnosticSet::new();
        set.add(Diagnostic::new(
            TextRange::single_line(2, 5, 10),
            Severity::Error,
            "err",
        ));
        set.add(Diagnostic::new(
            TextRange::single_line(4, 0, 3),
            Severity::Warning,
            "warn",
        ));

        let decs = decorations_from_diagnostics(&set, 1000);
        // 2 diagnostics → 2 underlines + 2 gutter markers = 4 decorations
        assert_eq!(decs.len(), 4);
        // First is underline for error
        assert_eq!(decs[0].range().start_line(), 2);
        assert_eq!(decs[0].source(), "diagnostics");
    }
}
