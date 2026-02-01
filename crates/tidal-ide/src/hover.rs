//! Hover information for TidalCycles
//!
//! Provides documentation on hover for:
//! - Functions
//! - Effects
//! - Samples
//! - User-defined bindings

use serde::{Deserialize, Serialize};
use tidal_analysis::AnalysisDatabase;
use tidal_syntax::Span;

/// Hover information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoverInfo {
    /// Markdown content
    pub contents: String,
    /// Range to highlight
    pub range: Option<Span>,
}

impl HoverInfo {
    /// Create new hover info
    pub fn new(contents: impl Into<String>) -> Self {
        Self {
            contents: contents.into(),
            range: None,
        }
    }

    /// Set the highlight range
    pub fn with_range(mut self, range: Span) -> Self {
        self.range = Some(range);
        self
    }
}

/// Get hover information at a position
pub fn hover(
    db: &AnalysisDatabase,
    uri: &str,
    line: usize,
    column: usize,
) -> Option<HoverInfo> {
    let doc = db.document(uri)?;
    let content = doc.content();
    let offset = doc.offset_at(line, column)?;

    // Extract the word at cursor
    let word = extract_word_at_offset(&content, offset);
    if word.is_empty() {
        return None;
    }

    // Calculate word span for highlighting
    let word_start = find_word_start(&content, offset);
    let word_end = word_start + word.len();
    let (start_line, start_col) = doc.position_at(word_start);
    let (end_line, end_col) = doc.position_at(word_end);
    let word_span = Span::new(word_start, word_end, start_line, start_col, end_line, end_col);

    // Check if we're in a mini-notation string
    if let Some(parsed) = db.parsed(uri) {
        for mini in &parsed.mini_notations {
            if mini.span.contains(offset) {
                // We're in a mini-notation, check for sample hover
                return hover_sample(db, &word).map(|h| h.with_range(word_span));
            }
        }
    }

    // Check for function hover
    if let Some(hover) = hover_function(db, &word) {
        return Some(hover.with_range(word_span));
    }

    // Check for effect hover
    if let Some(hover) = hover_effect(db, &word) {
        return Some(hover.with_range(word_span));
    }

    // Check for user binding hover
    if let Some(parsed) = db.parsed(uri) {
        if let Some(symbol) = parsed.symbols.lookup(&word) {
            return Some(HoverInfo::new(format!(
                "```haskell\n{}\n```\n\nUser-defined binding",
                symbol.name
            )).with_range(word_span));
        }
    }

    None
}

/// Get hover info for a function
fn hover_function(db: &AnalysisDatabase, name: &str) -> Option<HoverInfo> {
    let func = db.functions.get(name)?;

    let mut content = format!("```haskell\n{} :: {}\n```\n\n", func.name, func.type_sig);

    content.push_str(&func.description);
    content.push_str("\n\n");

    if let Some(ref doc) = func.documentation {
        content.push_str(doc);
        content.push_str("\n\n");
    }

    if !func.parameters.is_empty() {
        content.push_str("**Parameters:**\n\n");
        for param in &func.parameters {
            content.push_str(&format!("- `{}`: {}", param.name, param.type_sig));
            if let Some(ref desc) = param.description {
                content.push_str(&format!(" - {}", desc));
            }
            content.push('\n');
        }
        content.push('\n');
    }

    if !func.examples.is_empty() {
        content.push_str("**Examples:**\n\n");
        for example in &func.examples {
            content.push_str(&format!("```haskell\n{}\n```\n\n", example));
        }
    }

    Some(HoverInfo::new(content))
}

/// Get hover info for an effect
fn hover_effect(db: &AnalysisDatabase, name: &str) -> Option<HoverInfo> {
    let effect = db.effects.get(name)?;

    let mut content = format!("```haskell\n{} :: {}\n```\n\n", effect.name, effect.param_type);

    content.push_str(&effect.description);
    content.push_str("\n\n");

    if let Some(ref range) = effect.range {
        content.push_str(&format!(
            "**Range:** {} to {} (default: {})\n\n",
            range.min, range.max, range.default
        ));
    }

    content.push_str(&format!("**Category:** {}\n\n", effect.category));

    if !effect.examples.is_empty() {
        content.push_str("**Examples:**\n\n");
        for example in &effect.examples {
            content.push_str(&format!("```haskell\n{}\n```\n\n", example));
        }
    }

    Some(HoverInfo::new(content))
}

/// Get hover info for a sample
fn hover_sample(db: &AnalysisDatabase, name: &str) -> Option<HoverInfo> {
    // Handle sample:variant format
    let sample_name = name.split(':').next().unwrap_or(name);
    let sample = db.samples.get(sample_name)?;

    let mut content = format!("**Sample:** `{}`\n\n", sample.name);
    content.push_str(&format!("**Variants:** {} (0-{})\n\n", sample.variants, sample.variants.saturating_sub(1)));

    if !sample.path.as_os_str().is_empty() {
        content.push_str(&format!("**Path:** `{}`\n", sample.path.display()));
    }

    Some(HoverInfo::new(content))
}

/// Extract word at offset
fn extract_word_at_offset(content: &str, offset: usize) -> String {
    let start = find_word_start(content, offset);
    let end = find_word_end(content, offset);
    content[start..end].to_string()
}

fn find_word_start(content: &str, offset: usize) -> usize {
    let mut start = offset;
    while start > 0 {
        let c = content.chars().nth(start - 1).unwrap_or(' ');
        if !c.is_alphanumeric() && c != '_' && c != ':' {
            break;
        }
        start -= 1;
    }
    start
}

fn find_word_end(content: &str, offset: usize) -> usize {
    let len = content.len();
    let mut end = offset;
    while end < len {
        let c = content.chars().nth(end).unwrap_or(' ');
        if !c.is_alphanumeric() && c != '_' && c != ':' {
            break;
        }
        end += 1;
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_hover() {
        let db = AnalysisDatabase::new();

        let hover = hover_function(&db, "fast");
        assert!(hover.is_some());

        let info = hover.unwrap();
        assert!(info.contents.contains("fast"));
        assert!(info.contents.contains("Pattern"));
    }

    #[test]
    fn test_effect_hover() {
        let db = AnalysisDatabase::new();

        let hover = hover_effect(&db, "gain");
        assert!(hover.is_some());

        let info = hover.unwrap();
        assert!(info.contents.contains("gain"));
        assert!(info.contents.contains("Range"));
    }

    #[test]
    fn test_sample_hover() {
        let db = AnalysisDatabase::new();

        let hover = hover_sample(&db, "bd");
        assert!(hover.is_some());

        let info = hover.unwrap();
        assert!(info.contents.contains("bd"));
        assert!(info.contents.contains("Variants"));
    }

    #[test]
    fn test_hover_in_document() {
        let db = AnalysisDatabase::new();
        db.open_document(
            "file:///test.tidal".into(),
            "d1 $ sound \"bd\"".into(),
            1,
            "tidal".into(),
        );

        // Hover over "sound"
        let hover_info = hover(&db, "file:///test.tidal", 0, 6);
        assert!(hover_info.is_some());
        assert!(hover_info.unwrap().contents.contains("sound"));
    }
}
