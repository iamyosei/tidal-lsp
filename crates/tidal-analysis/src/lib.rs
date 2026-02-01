//! TidalCycles Analysis Layer
//!
//! This crate provides semantic analysis for TidalCycles code:
//! - Document state management with snapshots
//! - Symbol table for user-defined bindings
//! - Cursor context detection
//! - Analysis caching

pub mod context;
pub mod db;
pub mod snapshot;
pub mod symbols;

pub use context::{analyze_context, CompletionContext, ContextKind};
pub use db::AnalysisDatabase;
pub use snapshot::{Document, Snapshot};
pub use symbols::SymbolTable;
