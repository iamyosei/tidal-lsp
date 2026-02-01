//! Cursor context detection
//!
//! Determines what kind of completion/action is appropriate
//! based on the cursor position.

use tidal_syntax::Span;

/// The kind of context the cursor is in
#[derive(Debug, Clone, PartialEq)]
pub enum ContextKind {
    /// At top level, between statements
    TopLevel,
    /// After a function name, expecting arguments
    FunctionArgument {
        function: String,
        argument_index: usize,
    },
    /// Inside a mini-notation pattern string
    MiniNotation {
        /// Offset within the pattern string
        offset_in_pattern: usize,
        /// The pattern content so far
        prefix: String,
    },
    /// After # operator, expecting effect name
    EffectName {
        /// Partial effect name typed so far
        prefix: String,
    },
    /// After effect name, expecting value
    EffectValue {
        effect: String,
    },
    /// Inside a sample name in mini-notation
    SampleName {
        /// Partial sample name typed so far
        prefix: String,
        /// Whether we're after a colon (variant selection)
        after_colon: bool,
    },
    /// After $ operator
    DollarApplication,
    /// Unknown/unsupported context
    Unknown,
}

/// Context information for completion
#[derive(Debug, Clone)]
pub struct CompletionContext {
    /// The kind of context
    pub kind: ContextKind,
    /// The trigger character (if any)
    pub trigger: Option<char>,
    /// Span of the text being completed
    pub replace_span: Option<Span>,
    /// Line number (0-indexed)
    pub line: usize,
    /// Column number (0-indexed)
    pub column: usize,
}

impl CompletionContext {
    /// Create a new completion context
    pub fn new(kind: ContextKind, line: usize, column: usize) -> Self {
        Self {
            kind,
            trigger: None,
            replace_span: None,
            line,
            column,
        }
    }

    /// Set the trigger character
    pub fn with_trigger(mut self, trigger: char) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Set the replacement span
    pub fn with_replace_span(mut self, span: Span) -> Self {
        self.replace_span = Some(span);
        self
    }

    /// Check if this is a mini-notation context
    pub fn is_mini_notation(&self) -> bool {
        matches!(
            self.kind,
            ContextKind::MiniNotation { .. } | ContextKind::SampleName { .. }
        )
    }

    /// Check if this is an effect context
    pub fn is_effect(&self) -> bool {
        matches!(
            self.kind,
            ContextKind::EffectName { .. } | ContextKind::EffectValue { .. }
        )
    }

    /// Get the prefix being typed (if any)
    pub fn prefix(&self) -> Option<&str> {
        match &self.kind {
            ContextKind::EffectName { prefix } => Some(prefix),
            ContextKind::SampleName { prefix, .. } => Some(prefix),
            ContextKind::MiniNotation { prefix, .. } => Some(prefix),
            _ => None,
        }
    }
}

/// Analyze cursor context from document content
pub fn analyze_context(
    content: &str,
    line: usize,
    column: usize,
    mini_notation_spans: &[(Span, &str)],
) -> CompletionContext {
    // Calculate byte offset
    let mut offset = 0;
    for (i, line_content) in content.lines().enumerate() {
        if i == line {
            offset += column.min(line_content.len());
            break;
        }
        offset += line_content.len() + 1; // +1 for newline
    }

    // Check if we're inside a mini-notation string
    for (span, pattern_content) in mini_notation_spans {
        if span.contains(offset) {
            let offset_in_pattern = offset.saturating_sub(span.start);
            let prefix = extract_current_token(&pattern_content[..offset_in_pattern.min(pattern_content.len())]);

            // Check if we're typing a sample name
            if !prefix.is_empty() || offset_in_pattern == 0 {
                let after_colon = prefix.contains(':');
                if after_colon {
                    let sample_prefix = prefix.split(':').next().unwrap_or("");
                    return CompletionContext::new(
                        ContextKind::SampleName {
                            prefix: sample_prefix.to_string(),
                            after_colon: true,
                        },
                        line,
                        column,
                    );
                }

                return CompletionContext::new(
                    ContextKind::SampleName {
                        prefix: prefix.to_string(),
                        after_colon: false,
                    },
                    line,
                    column,
                );
            }

            return CompletionContext::new(
                ContextKind::MiniNotation {
                    offset_in_pattern,
                    prefix: prefix.to_string(),
                },
                line,
                column,
            );
        }
    }

    // Check context from the current line
    let current_line = content.lines().nth(line).unwrap_or("");
    let before_cursor = &current_line[..column.min(current_line.len())];

    // Check for # (effect application)
    if let Some(hash_pos) = before_cursor.rfind('#') {
        let after_hash = before_cursor[hash_pos + 1..].trim_start();

        // Check if we're still typing the effect name
        if after_hash.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return CompletionContext::new(
                ContextKind::EffectName {
                    prefix: after_hash.to_string(),
                },
                line,
                column,
            ).with_trigger('#');
        }

        // We might be typing the effect value
        let parts: Vec<&str> = after_hash.split_whitespace().collect();
        if parts.len() == 1 {
            return CompletionContext::new(
                ContextKind::EffectValue {
                    effect: parts[0].to_string(),
                },
                line,
                column,
            );
        }
    }

    // Check for $ (dollar application)
    if before_cursor.trim_end().ends_with('$') {
        return CompletionContext::new(ContextKind::DollarApplication, line, column)
            .with_trigger('$');
    }

    // Check for function context
    let token = extract_current_token(before_cursor);
    if !token.is_empty() {
        // We're typing something - could be a function name
        return CompletionContext::new(
            ContextKind::FunctionArgument {
                function: String::new(),
                argument_index: 0,
            },
            line,
            column,
        );
    }

    CompletionContext::new(ContextKind::TopLevel, line, column)
}

/// Extract the current token being typed
fn extract_current_token(text: &str) -> String {
    text.chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':' || *c == '-')
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_effect_context() {
        let content = "d1 $ sound \"bd\" # ga";
        let context = analyze_context(content, 0, 20, &[]);

        assert!(matches!(context.kind, ContextKind::EffectName { ref prefix } if prefix == "ga"));
    }

    #[test]
    fn test_mini_notation_context() {
        // content: d1 $ sound "bd s"
        // indices: 0         1
        //          01234567890123456
        // Full string literal span is 11-17 (including quotes)
        // Content "bd s" is at indices 12-15
        // cursor at 16 means after 's', before closing quote
        let content = r#"d1 $ sound "bd s""#;
        let span = Span::from_bytes(11, 17); // Full string literal span
        let context = analyze_context(content, 0, 16, &[(span, "bd s")]);

        assert!(matches!(
            context.kind,
            ContextKind::SampleName { ref prefix, after_colon: false } if prefix == "s"
        ));
    }

    #[test]
    fn test_dollar_context() {
        let content = "d1 $ ";
        let context = analyze_context(content, 0, 5, &[]);

        assert!(matches!(context.kind, ContextKind::DollarApplication));
    }

    #[test]
    fn test_sample_with_colon() {
        // content: d1 $ sound "bd:1"
        // indices: 0         1
        //          01234567890123456
        // Full string literal span is 11-17 (including quotes)
        // Content "bd:1" is at indices 12-15
        // cursor at 15 is at '1', after ':'
        let content = r#"d1 $ sound "bd:1""#;
        let span = Span::from_bytes(11, 17); // Full string literal span
        let context = analyze_context(content, 0, 15, &[(span, "bd:1")]);

        assert!(matches!(
            context.kind,
            ContextKind::SampleName { ref prefix, after_colon: true } if prefix == "bd"
        ));
    }
}
