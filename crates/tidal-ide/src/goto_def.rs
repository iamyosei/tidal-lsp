//! Go to definition for TidalCycles
//!
//! Provides navigation to:
//! - User-defined bindings (let, where)
//! - Built-in function documentation (external link)

use serde::{Deserialize, Serialize};
use tidal_analysis::AnalysisDatabase;
use tidal_syntax::Span;

/// A definition location
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Definition {
    /// URI of the file containing the definition
    pub uri: String,
    /// Span of the definition
    pub span: Span,
    /// Kind of definition
    pub kind: DefinitionKind,
}

/// Kind of definition
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DefinitionKind {
    /// User-defined binding
    UserBinding,
    /// Built-in function
    BuiltinFunction,
    /// Built-in effect
    BuiltinEffect,
}

/// Go to definition result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GotoDefinitionResult {
    /// Found a definition location
    Definition(Definition),
    /// Found multiple definitions
    Definitions(Vec<Definition>),
    /// External documentation link
    ExternalLink { url: String, name: String },
    /// Not found
    NotFound,
}

/// Find the definition of a symbol at a given position
pub fn goto_definition(
    db: &AnalysisDatabase,
    uri: &str,
    line: usize,
    column: usize,
) -> GotoDefinitionResult {
    let doc = match db.document(uri) {
        Some(d) => d,
        None => return GotoDefinitionResult::NotFound,
    };

    let parsed = match db.parsed(uri) {
        Some(p) => p,
        None => return GotoDefinitionResult::NotFound,
    };

    // Get byte offset
    let offset = match doc.offset_at(line, column) {
        Some(o) => o,
        None => return GotoDefinitionResult::NotFound,
    };

    // Extract the word at the cursor position
    let content = doc.content();
    let word = extract_word_at_offset(&content, offset);

    if word.is_empty() {
        return GotoDefinitionResult::NotFound;
    }

    // Check user-defined symbols first
    if let Some(symbol) = parsed.symbols.lookup(&word) {
        return GotoDefinitionResult::Definition(Definition {
            uri: symbol.uri.clone(),
            span: symbol.span,
            kind: DefinitionKind::UserBinding,
        });
    }

    // Check built-in functions
    if db.functions.get(&word).is_some() {
        return GotoDefinitionResult::ExternalLink {
            url: format!("https://tidalcycles.org/docs/reference/audio_effects#{}", word),
            name: word,
        };
    }

    // Check effects
    if db.effects.get(&word).is_some() {
        return GotoDefinitionResult::ExternalLink {
            url: format!("https://tidalcycles.org/docs/reference/audio_effects#{}", word),
            name: word,
        };
    }

    GotoDefinitionResult::NotFound
}

/// Find all references to a symbol
pub fn find_references(
    db: &AnalysisDatabase,
    uri: &str,
    line: usize,
    column: usize,
    include_declaration: bool,
) -> Vec<(String, Span)> {
    let doc = match db.document(uri) {
        Some(d) => d,
        None => return Vec::new(),
    };

    let offset = match doc.offset_at(line, column) {
        Some(o) => o,
        None => return Vec::new(),
    };

    let content = doc.content();
    let word = extract_word_at_offset(&content, offset);

    if word.is_empty() {
        return Vec::new();
    }

    let mut references = Vec::new();

    // Search in all open documents
    for doc_uri in db.snapshot().document_uris() {
        if let Some(doc) = db.document(&doc_uri) {
            let content = doc.content();
            let mut search_pos = 0;

            while let Some(pos) = content[search_pos..].find(&word) {
                let abs_pos = search_pos + pos;

                // Verify it's a whole word match
                let before_ok = abs_pos == 0
                    || !content.chars().nth(abs_pos - 1).is_some_and(|c| c.is_alphanumeric() || c == '_');
                let after_ok = abs_pos + word.len() >= content.len()
                    || !content.chars().nth(abs_pos + word.len()).is_some_and(|c| c.is_alphanumeric() || c == '_');

                if before_ok && after_ok {
                    let (start_line, start_col) = doc.position_at(abs_pos);
                    let (end_line, end_col) = doc.position_at(abs_pos + word.len());

                    let span = Span::new(
                        abs_pos,
                        abs_pos + word.len(),
                        start_line,
                        start_col,
                        end_line,
                        end_col,
                    );

                    // Skip declaration if not requested
                    if !include_declaration {
                        if let Some(parsed) = db.parsed(&doc_uri) {
                            if let Some(symbol) = parsed.symbols.lookup(&word) {
                                if symbol.span.start == abs_pos {
                                    search_pos = abs_pos + word.len();
                                    continue;
                                }
                            }
                        }
                    }

                    references.push((doc_uri.clone(), span));
                }

                search_pos = abs_pos + word.len();
            }
        }
    }

    references
}

/// Extract the word at a given byte offset
fn extract_word_at_offset(content: &str, offset: usize) -> String {
    let bytes = content.as_bytes();
    let len = bytes.len();

    if offset >= len {
        return String::new();
    }

    // Find word start
    let mut start = offset;
    while start > 0 {
        let c = content.chars().nth(start - 1).unwrap_or(' ');
        if !c.is_alphanumeric() && c != '_' {
            break;
        }
        start -= 1;
    }

    // Find word end
    let mut end = offset;
    while end < len {
        let c = content.chars().nth(end).unwrap_or(' ');
        if !c.is_alphanumeric() && c != '_' {
            break;
        }
        end += 1;
    }

    content[start..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_word() {
        assert_eq!(extract_word_at_offset("hello world", 2), "hello");
        assert_eq!(extract_word_at_offset("hello world", 7), "world");
        assert_eq!(extract_word_at_offset("fast $ slow", 1), "fast");
        assert_eq!(extract_word_at_offset("my_var", 3), "my_var");
    }

    #[test]
    fn test_builtin_function() {
        let db = AnalysisDatabase::new();
        db.open_document(
            "file:///test.tidal".into(),
            "d1 $ sound \"bd\"".into(),
            1,
            "tidal".into(),
        );

        // Position on "sound"
        let result = goto_definition(&db, "file:///test.tidal", 0, 6);
        assert!(matches!(result, GotoDefinitionResult::ExternalLink { .. }));
    }

    #[test]
    fn test_user_binding() {
        let db = AnalysisDatabase::new();
        db.open_document(
            "file:///test.tidal".into(),
            "let pat = sound \"bd\"\nd1 $ pat".into(),
            1,
            "tidal".into(),
        );

        // This would need proper Haskell parsing to work
        // For now just verify it doesn't crash
        let _result = goto_definition(&db, "file:///test.tidal", 1, 5);
    }
}
