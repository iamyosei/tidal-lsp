//! Diagnostics for TidalCycles
//!
//! Provides error detection and suggestions:
//! - Syntax errors in mini-notation
//! - Unknown samples
//! - Typos in function/effect names
//! - Bracket matching issues

use serde::{Deserialize, Serialize};
use tidal_analysis::db::ParsedDocument;
use tidal_analysis::AnalysisDatabase;
use tidal_syntax::ast::{ErrorSeverity, MiniNotationKind};
use tidal_syntax::Span;

/// Diagnostic severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

impl From<ErrorSeverity> for DiagnosticSeverity {
    fn from(severity: ErrorSeverity) -> Self {
        match severity {
            ErrorSeverity::Error => DiagnosticSeverity::Error,
            ErrorSeverity::Warning => DiagnosticSeverity::Warning,
            ErrorSeverity::Hint => DiagnosticSeverity::Hint,
        }
    }
}

/// A diagnostic message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    /// The diagnostic message
    pub message: String,
    /// Location of the issue
    pub span: Span,
    /// Severity level
    pub severity: DiagnosticSeverity,
    /// Diagnostic code (for documentation links)
    pub code: Option<String>,
    /// Related information
    pub related: Vec<RelatedInfo>,
    /// Suggested fixes
    pub suggestions: Vec<Suggestion>,
}

/// Related diagnostic information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedInfo {
    pub message: String,
    pub span: Span,
}

/// A suggested fix
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    /// Description of the fix
    pub message: String,
    /// Text to replace
    pub new_text: String,
    /// Span to replace
    pub span: Span,
}

impl Diagnostic {
    /// Create an error diagnostic
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
            severity: DiagnosticSeverity::Error,
            code: None,
            related: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    /// Create a warning diagnostic
    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
            severity: DiagnosticSeverity::Warning,
            code: None,
            related: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    /// Create a hint diagnostic
    pub fn hint(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
            severity: DiagnosticSeverity::Hint,
            code: None,
            related: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    /// Add a diagnostic code
    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Add a suggestion
    pub fn with_suggestion(mut self, message: impl Into<String>, new_text: impl Into<String>, span: Span) -> Self {
        self.suggestions.push(Suggestion {
            message: message.into(),
            new_text: new_text.into(),
            span,
        });
        self
    }
}

/// Generate diagnostics for a document
pub fn diagnose(db: &AnalysisDatabase, uri: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let parsed = match db.parsed(uri) {
        Some(p) => p,
        None => return diagnostics,
    };

    // Collect mini-notation errors
    collect_mini_notation_errors(&parsed, &mut diagnostics);

    // Check for unknown samples
    check_unknown_samples(db, &parsed, &mut diagnostics);

    // Check for typos in functions (would need to analyze Haskell AST more deeply)
    // This is a simplified version

    diagnostics
}

/// Collect errors from mini-notation parsing
fn collect_mini_notation_errors(parsed: &ParsedDocument, diagnostics: &mut Vec<Diagnostic>) {
    for mini in &parsed.mini_notations {
        for error in &mini.errors {
            diagnostics.push(Diagnostic {
                message: error.message.clone(),
                span: error.span,
                severity: error.severity.into(),
                code: Some("mini-notation".into()),
                related: Vec::new(),
                suggestions: Vec::new(),
            });
        }
    }
}

/// Check for unknown sample names
fn check_unknown_samples(db: &AnalysisDatabase, parsed: &ParsedDocument, diagnostics: &mut Vec<Diagnostic>) {
    for mini in &parsed.mini_notations {
        check_samples_in_node(db, &mini.ast, diagnostics);
    }
}

fn check_samples_in_node(
    db: &AnalysisDatabase,
    node: &tidal_syntax::ast::MiniNotationNode,
    diagnostics: &mut Vec<Diagnostic>,
) {

    if let MiniNotationKind::Sample { name, variant } = &node.kind {
        // Check if sample exists
        if !db.samples.exists(name) {
            // Try to find similar names for suggestion
            let similar: Vec<_> = db.samples
                .all()
                .filter(|s| levenshtein_distance(&s.name, name) <= 2)
                .take(3)
                .collect();

            let mut diag = Diagnostic::warning(
                format!("Unknown sample '{}'", name),
                node.span,
            ).with_code("unknown-sample");

            // Add suggestions
            for sample in similar {
                diag = diag.with_suggestion(
                    format!("Did you mean '{}'?", sample.name),
                    sample.name.clone(),
                    node.span,
                );
            }

            diagnostics.push(diag);
        } else if let Some(v) = variant {
            // Check if variant exists
            if !db.samples.variant_exists(name, *v as usize) {
                if let Some(sample) = db.samples.get(name) {
                    diagnostics.push(Diagnostic::warning(
                        format!(
                            "Sample '{}' only has {} variants (0-{})",
                            name,
                            sample.variants,
                            sample.variants.saturating_sub(1)
                        ),
                        node.span,
                    ).with_code("invalid-variant"));
                }
            }
        }
    }

    // Recurse into children
    for child in &node.children {
        check_samples_in_node(db, child, diagnostics);
    }
}

/// Calculate Levenshtein distance between two strings
fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let a_len = a_chars.len();
    let b_len = b_chars.len();

    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }

    let mut matrix = vec![vec![0; b_len + 1]; a_len + 1];

    for i in 0..=a_len {
        matrix[i][0] = i;
    }
    for j in 0..=b_len {
        matrix[0][j] = j;
    }

    for i in 1..=a_len {
        for j in 1..=b_len {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            matrix[i][j] = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
        }
    }

    matrix[a_len][b_len]
}

/// Check for function typos
pub fn check_function_typos(db: &AnalysisDatabase, name: &str, span: Span) -> Option<Diagnostic> {
    // Check if it's a valid function
    if db.functions.get(name).is_some() {
        return None;
    }

    // Find similar function names
    let similar = db.functions.find_similar(name, 2);
    if similar.is_empty() {
        return None;
    }

    let mut diag = Diagnostic::warning(
        format!("Unknown function '{}'", name),
        span,
    ).with_code("unknown-function");

    for func in similar.iter().take(3) {
        diag = diag.with_suggestion(
            format!("Did you mean '{}'?", func.name),
            func.name.clone(),
            span,
        );
    }

    Some(diag)
}

/// Check for effect typos
pub fn check_effect_typos(db: &AnalysisDatabase, name: &str, span: Span) -> Option<Diagnostic> {
    // Check if it's a valid effect
    if db.effects.get(name).is_some() {
        return None;
    }

    // Find similar effect names
    let similar: Vec<_> = db.effects
        .all()
        .filter(|e| levenshtein_distance(&e.name, name) <= 2)
        .take(3)
        .collect();

    if similar.is_empty() {
        return None;
    }

    let mut diag = Diagnostic::warning(
        format!("Unknown effect '{}'", name),
        span,
    ).with_code("unknown-effect");

    for effect in similar {
        diag = diag.with_suggestion(
            format!("Did you mean '{}'?", effect.name),
            effect.name.clone(),
            span,
        );
    }

    Some(diag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levenshtein() {
        assert_eq!(levenshtein_distance("fast", "fastt"), 1);
        assert_eq!(levenshtein_distance("fast", "fat"), 1);
        assert_eq!(levenshtein_distance("fast", "slow"), 4);
        assert_eq!(levenshtein_distance("fast", "fast"), 0);
    }

    #[test]
    fn test_function_typo() {
        let db = AnalysisDatabase::new();
        let span = Span::from_bytes(0, 5);

        // Valid function - no diagnostic
        assert!(check_function_typos(&db, "fast", span).is_none());

        // Typo - should suggest
        let diag = check_function_typos(&db, "fastt", span);
        assert!(diag.is_some());
        assert!(diag.unwrap().suggestions.iter().any(|s| s.new_text == "fast"));
    }

    #[test]
    fn test_effect_typo() {
        let db = AnalysisDatabase::new();
        let span = Span::from_bytes(0, 4);

        // Valid effect - no diagnostic
        assert!(check_effect_typos(&db, "gain", span).is_none());

        // Typo - should suggest
        let diag = check_effect_typos(&db, "gian", span);
        assert!(diag.is_some());
        assert!(diag.unwrap().suggestions.iter().any(|s| s.new_text == "gain"));
    }
}
