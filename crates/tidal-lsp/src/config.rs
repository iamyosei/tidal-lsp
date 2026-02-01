//! Configuration management for the LSP server

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ServerConfig {
    /// Paths to scan for samples
    pub sample_paths: Vec<PathBuf>,

    /// Enable/disable specific diagnostics
    pub diagnostics: DiagnosticsConfig,

    /// Completion settings
    pub completion: CompletionConfig,
}

/// Diagnostics configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagnosticsConfig {
    /// Enable unknown sample warnings
    pub unknown_samples: bool,

    /// Enable typo detection
    pub typo_detection: bool,

    /// Enable mini-notation syntax checking
    pub mini_notation_syntax: bool,

    /// Maximum Levenshtein distance for typo suggestions
    pub max_typo_distance: usize,
}

impl Default for DiagnosticsConfig {
    fn default() -> Self {
        Self {
            unknown_samples: true,
            typo_detection: true,
            mini_notation_syntax: true,
            max_typo_distance: 2,
        }
    }
}

/// Completion configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CompletionConfig {
    /// Enable function completion
    pub functions: bool,

    /// Enable effect completion
    pub effects: bool,

    /// Enable sample completion
    pub samples: bool,

    /// Enable snippet completion
    pub snippets: bool,

    /// Maximum number of completion items
    pub max_items: usize,
}

impl Default for CompletionConfig {
    fn default() -> Self {
        Self {
            functions: true,
            effects: true,
            samples: true,
            snippets: true,
            max_items: 100,
        }
    }
}

impl ServerConfig {
    /// Load configuration from a JSON value
    #[allow(dead_code)]
    pub fn from_value(value: serde_json::Value) -> Self {
        serde_json::from_value(value).unwrap_or_default()
    }
}
