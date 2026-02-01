//! Code completion for TidalCycles
//!
//! Provides completion items for:
//! - Functions (sound, fast, slow, etc.)
//! - Effects (gain, pan, lpf, etc.)
//! - Samples (bd, sd, hh, etc.)
//! - User-defined bindings

use serde::{Deserialize, Serialize};
use tidal_analysis::{AnalysisDatabase, CompletionContext, ContextKind};
use tidal_core::{Effect, Function, Sample};

/// Kind of completion item
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompletionKind {
    /// TidalCycles function
    Function,
    /// Effect parameter
    Effect,
    /// Sample name
    Sample,
    /// User-defined binding
    Variable,
    /// Keyword
    Keyword,
    /// Snippet
    Snippet,
}

/// A completion item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionItem {
    /// Display label
    pub label: String,
    /// Kind of completion
    pub kind: CompletionKind,
    /// Text to insert (may differ from label)
    pub insert_text: Option<String>,
    /// Short description
    pub detail: Option<String>,
    /// Full documentation
    pub documentation: Option<String>,
    /// Sort priority (lower = higher priority)
    pub sort_priority: u32,
    /// Filter text (for fuzzy matching)
    pub filter_text: Option<String>,
}

impl CompletionItem {
    /// Create a completion item from a function
    pub fn from_function(func: &Function) -> Self {
        Self {
            label: func.name.clone(),
            kind: CompletionKind::Function,
            insert_text: None,
            detail: Some(func.type_sig.clone()),
            documentation: Some(format!(
                "{}\n\n{}",
                func.description,
                func.documentation.as_deref().unwrap_or("")
            )),
            sort_priority: 10,
            filter_text: None,
        }
    }

    /// Create a completion item from an effect
    pub fn from_effect(effect: &Effect) -> Self {
        let detail = if let Some(ref range) = effect.range {
            format!(
                "{} (range: {} to {}, default: {})",
                effect.param_type, range.min, range.max, range.default
            )
        } else {
            effect.param_type.clone()
        };

        Self {
            label: effect.name.clone(),
            kind: CompletionKind::Effect,
            insert_text: None,
            detail: Some(detail),
            documentation: Some(effect.description.clone()),
            sort_priority: 5, // Effects have higher priority in effect context
            filter_text: None,
        }
    }

    /// Create a completion item from a sample
    pub fn from_sample(sample: &Sample) -> Self {
        Self {
            label: sample.name.clone(),
            kind: CompletionKind::Sample,
            insert_text: None,
            detail: Some(format!("{} variants", sample.variants)),
            documentation: None,
            sort_priority: 5,
            filter_text: None,
        }
    }

    /// Create a completion item for a variable
    pub fn variable(name: String) -> Self {
        Self {
            label: name,
            kind: CompletionKind::Variable,
            insert_text: None,
            detail: Some("user-defined".into()),
            documentation: None,
            sort_priority: 3, // User definitions have high priority
            filter_text: None,
        }
    }

    /// Create a snippet completion
    pub fn snippet(label: &str, insert_text: &str, description: &str) -> Self {
        Self {
            label: label.into(),
            kind: CompletionKind::Snippet,
            insert_text: Some(insert_text.into()),
            detail: Some(description.into()),
            documentation: None,
            sort_priority: 1, // Snippets have highest priority
            filter_text: None,
        }
    }
}

/// Generate completions for the given context
pub fn complete(db: &AnalysisDatabase, context: &CompletionContext) -> Vec<CompletionItem> {
    let mut items = Vec::new();

    match &context.kind {
        ContextKind::EffectName { prefix } => {
            // Complete effect names
            for effect in db.effects.with_prefix(prefix) {
                items.push(CompletionItem::from_effect(effect));
            }
            // Also show all effects if prefix is empty
            if prefix.is_empty() {
                for effect in db.effects.all() {
                    if !items.iter().any(|i| i.label == effect.name) {
                        items.push(CompletionItem::from_effect(effect));
                    }
                }
            }
        }

        ContextKind::SampleName { prefix, after_colon } => {
            if *after_colon {
                // Complete sample variants (just show numbers)
                if let Some(sample) = db.samples.get(prefix) {
                    for i in 0..sample.variants {
                        items.push(CompletionItem {
                            label: i.to_string(),
                            kind: CompletionKind::Sample,
                            insert_text: None,
                            detail: Some(format!("variant {} of {}", i, prefix)),
                            documentation: None,
                            sort_priority: i as u32,
                            filter_text: None,
                        });
                    }
                }
            } else {
                // Complete sample names
                for sample in db.samples.with_prefix(prefix) {
                    items.push(CompletionItem::from_sample(sample));
                }
                // Show all samples if prefix is short
                if prefix.len() < 2 {
                    for sample in db.samples.all() {
                        if !items.iter().any(|i| i.label == sample.name) {
                            items.push(CompletionItem::from_sample(sample));
                        }
                    }
                }
            }
        }

        ContextKind::MiniNotation { prefix, .. } => {
            // In mini-notation, complete samples
            for sample in db.samples.with_prefix(prefix) {
                items.push(CompletionItem::from_sample(sample));
            }

            // Add mini-notation specific completions
            if prefix.is_empty() {
                items.push(CompletionItem::snippet(
                    "~",
                    "~",
                    "Rest (silence)",
                ));
                items.push(CompletionItem::snippet(
                    "_",
                    "_",
                    "Elongate (extend previous)",
                ));
                items.push(CompletionItem::snippet(
                    "[...]",
                    "[$0]",
                    "Group (subdivision)",
                ));
                items.push(CompletionItem::snippet(
                    "<...>",
                    "<$0>",
                    "Alternation (one per cycle)",
                ));
                items.push(CompletionItem::snippet(
                    "{...}",
                    "{$0}",
                    "Polymetric (fit to cycle)",
                ));
            }
        }

        ContextKind::DollarApplication | ContextKind::TopLevel => {
            // Complete functions
            for func in db.functions.all() {
                items.push(CompletionItem::from_function(func));
            }

            // Add common snippets
            items.push(CompletionItem::snippet(
                "d1 $ sound",
                "d1 $ sound \"$0\"",
                "Play pattern on channel 1",
            ));
            items.push(CompletionItem::snippet(
                "hush",
                "hush",
                "Silence all patterns",
            ));
        }

        ContextKind::FunctionArgument { function, .. } => {
            // Context-specific completions based on function
            match function.as_str() {
                "sound" | "s" => {
                    // Complete with sample names
                    for sample in db.samples.all() {
                        items.push(CompletionItem::from_sample(sample));
                    }
                }
                _ => {
                    // Generic function completions
                    for func in db.functions.all() {
                        items.push(CompletionItem::from_function(func));
                    }
                }
            }
        }

        ContextKind::EffectValue { effect } => {
            // Suggest common values based on effect
            if let Some(eff) = db.effects.get(effect) {
                if let Some(ref range) = eff.range {
                    // Suggest common values
                    items.push(CompletionItem {
                        label: range.default.to_string(),
                        kind: CompletionKind::Keyword,
                        insert_text: None,
                        detail: Some("default value".into()),
                        documentation: None,
                        sort_priority: 1,
                        filter_text: None,
                    });

                    if range.min != range.default {
                        items.push(CompletionItem {
                            label: range.min.to_string(),
                            kind: CompletionKind::Keyword,
                            insert_text: None,
                            detail: Some("minimum value".into()),
                            documentation: None,
                            sort_priority: 2,
                            filter_text: None,
                        });
                    }

                    if range.max != range.default {
                        items.push(CompletionItem {
                            label: range.max.to_string(),
                            kind: CompletionKind::Keyword,
                            insert_text: None,
                            detail: Some("maximum value".into()),
                            documentation: None,
                            sort_priority: 2,
                            filter_text: None,
                        });
                    }

                    // Suggest rand for appropriate effects
                    if effect == "gain" || effect == "pan" || effect == "speed" {
                        items.push(CompletionItem::snippet(
                            "rand",
                            "rand",
                            "Random values 0-1",
                        ));
                    }
                }
            }
        }

        ContextKind::Unknown => {
            // Provide general completions
            for func in db.functions.all() {
                items.push(CompletionItem::from_function(func));
            }
        }
    }

    // Sort by priority
    items.sort_by_key(|i| i.sort_priority);

    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_effect_completion() {
        let db = AnalysisDatabase::new();
        let context = CompletionContext::new(
            ContextKind::EffectName { prefix: "ga".into() },
            0,
            0,
        );

        let items = complete(&db, &context);
        assert!(items.iter().any(|i| i.label == "gain"));
    }

    #[test]
    fn test_sample_completion() {
        let db = AnalysisDatabase::new();
        let context = CompletionContext::new(
            ContextKind::SampleName {
                prefix: "bd".into(),
                after_colon: false,
            },
            0,
            0,
        );

        let items = complete(&db, &context);
        assert!(items.iter().any(|i| i.label == "bd"));
    }

    #[test]
    fn test_function_completion() {
        let db = AnalysisDatabase::new();
        let context = CompletionContext::new(ContextKind::TopLevel, 0, 0);

        let items = complete(&db, &context);
        assert!(items.iter().any(|i| i.label == "sound"));
        assert!(items.iter().any(|i| i.label == "fast"));
        assert!(items.iter().any(|i| i.label == "slow"));
    }

    #[test]
    fn test_variant_completion() {
        let db = AnalysisDatabase::new();
        let context = CompletionContext::new(
            ContextKind::SampleName {
                prefix: "bd".into(),
                after_colon: true,
            },
            0,
            0,
        );

        let items = complete(&db, &context);
        // bd has 24 variants
        assert!(items.len() >= 20);
        assert!(items.iter().any(|i| i.label == "0"));
    }
}
