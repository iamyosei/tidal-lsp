//! TidalCycles IDE Layer
//!
//! This crate provides IDE features as plain-old-data types:
//! - Code completion
//! - Diagnostics
//! - Signature help
//! - Go to definition
//! - Hover information
//!
//! All types in this crate are serializable and don't contain AST references.

pub mod completion;
pub mod diagnostics;
pub mod goto_def;
pub mod hover;
pub mod signature;

pub use completion::{CompletionItem, CompletionKind, complete};
pub use diagnostics::{Diagnostic, DiagnosticSeverity, diagnose};
pub use goto_def::{Definition, GotoDefinitionResult, goto_definition};
pub use hover::{HoverInfo, hover};
pub use signature::{SignatureHelp, signature_help};
