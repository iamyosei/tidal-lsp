//! Analysis database
//!
//! Provides cached analysis results with automatic invalidation
//! based on document changes.

use crate::snapshot::{Document, Snapshot};
use crate::symbols::SymbolTable;
use dashmap::DashMap;
use std::sync::Arc;
use tidal_core::{EffectDatabase, FunctionDatabase, SampleDatabase};
use tidal_syntax::{HaskellParser, MiniNotationParser};
use tidal_syntax::ast::MiniNotationNode;

/// Cached parse result for a document
#[derive(Debug, Clone)]
pub struct ParsedDocument {
    /// Document version when parsed
    pub version: i32,
    /// Parsed Haskell tree
    pub tree: Arc<tree_sitter::Tree>,
    /// Extracted string literals with their parsed mini-notation
    pub mini_notations: Vec<ParsedMiniNotation>,
    /// User-defined symbols
    pub symbols: SymbolTable,
}

/// A parsed mini-notation pattern
#[derive(Debug, Clone)]
pub struct ParsedMiniNotation {
    /// The original string literal span
    pub span: tidal_syntax::Span,
    /// The parsed AST
    pub ast: MiniNotationNode,
    /// Parse errors
    pub errors: Vec<tidal_syntax::ParseError>,
}

/// Analysis database with caching
pub struct AnalysisDatabase {
    /// Current snapshot
    snapshot: Arc<parking_lot::RwLock<Snapshot>>,
    /// Parsed document cache
    parsed_cache: DashMap<String, ParsedDocument>,
    /// Built-in function database
    pub functions: FunctionDatabase,
    /// Built-in effect database
    pub effects: EffectDatabase,
    /// Sample database
    pub samples: SampleDatabase,
    /// Haskell parser (not thread-safe, need to create per-thread)
    _haskell_parser: parking_lot::Mutex<Option<HaskellParser>>,
}

impl AnalysisDatabase {
    /// Create a new analysis database
    pub fn new() -> Self {
        Self {
            snapshot: Arc::new(parking_lot::RwLock::new(Snapshot::new())),
            parsed_cache: DashMap::new(),
            functions: FunctionDatabase::builtin(),
            effects: EffectDatabase::builtin(),
            samples: SampleDatabase::with_defaults(),
            _haskell_parser: parking_lot::Mutex::new(None),
        }
    }

    /// Get the current snapshot
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.read().clone()
    }

    /// Open a document
    pub fn open_document(&self, uri: String, content: String, version: i32, language_id: String) {
        let doc = Document::new(uri.clone(), content, version, language_id);

        // Update snapshot
        {
            let mut snapshot = self.snapshot.write();
            *snapshot = snapshot.with_document(doc);
        }

        // Invalidate cache
        self.parsed_cache.remove(&uri);
    }

    /// Update a document (full sync)
    pub fn update_document_full(&self, uri: &str, content: String, version: i32) {
        let snapshot: Snapshot = self.snapshot.read().clone();
        if let Some(mut doc) = snapshot.document(uri) {
            doc.apply_full_change(content, version);

            // Update snapshot
            {
                let mut snapshot_write = self.snapshot.write();
                *snapshot_write = snapshot_write.with_document(doc);
            }

            // Invalidate cache
            self.parsed_cache.remove(uri);
        }
    }

    /// Update a document (incremental sync)
    pub fn update_document_incremental(
        &self,
        uri: &str,
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
        text: &str,
        version: i32,
    ) {
        let snapshot: Snapshot = self.snapshot.read().clone();
        if let Some(mut doc) = snapshot.document(uri) {
            doc.apply_incremental_change(start_line, start_col, end_line, end_col, text, version);

            // Update snapshot
            {
                let mut snapshot_write = self.snapshot.write();
                *snapshot_write = snapshot_write.with_document(doc);
            }

            // Invalidate cache
            self.parsed_cache.remove(uri);
        }
    }

    /// Close a document
    pub fn close_document(&self, uri: &str) {
        // Update snapshot
        {
            let mut snapshot = self.snapshot.write();
            *snapshot = snapshot.without_document(uri);
        }

        // Remove from cache
        self.parsed_cache.remove(uri);
    }

    /// Get a document by URI
    pub fn document(&self, uri: &str) -> Option<Document> {
        self.snapshot.read().document(uri)
    }

    /// Get parsed document with caching
    pub fn parsed(&self, uri: &str) -> Option<ParsedDocument> {
        let doc = self.document(uri)?;

        // Check cache
        if let Some(cached) = self.parsed_cache.get(uri) {
            if cached.version == doc.version {
                return Some(cached.clone());
            }
        }

        // Parse and cache
        let parsed = self.parse_document(&doc)?;
        self.parsed_cache.insert(uri.to_string(), parsed.clone());
        Some(parsed)
    }

    /// Parse a document
    fn parse_document(&self, doc: &Document) -> Option<ParsedDocument> {
        let source = doc.content();

        // Create a new parser for this document
        let mut haskell_parser = HaskellParser::new().ok()?;
        let result = haskell_parser.parse(&source);

        // Extract string literals and parse as mini-notation
        let literals = haskell_parser.extract_string_literals(&result.ast, &source);
        let _mini_parser = MiniNotationParser::new();

        let mini_notations: Vec<ParsedMiniNotation> = literals
            .into_iter()
            .map(|lit| {
                let parser = MiniNotationParser::with_offset(
                    lit.content_span.start,
                    lit.content_span.start_line,
                    lit.content_span.start_col,
                );
                let result = parser.parse(&lit.content);
                ParsedMiniNotation {
                    span: lit.span,
                    ast: result.ast,
                    errors: result.errors,
                }
            })
            .collect();

        // Extract symbols
        let bindings = haskell_parser.extract_bindings(&result.ast, &source);
        let mut symbols = SymbolTable::new();
        for (name, span) in bindings {
            symbols.add_binding(name, span, doc.uri.clone());
        }

        Some(ParsedDocument {
            version: doc.version,
            tree: Arc::new(result.ast),
            mini_notations,
            symbols,
        })
    }

    /// Scan a directory for samples
    pub fn scan_samples(&mut self, path: &std::path::Path) -> std::io::Result<usize> {
        self.samples.scan_directory(path)
    }
}

impl Default for AnalysisDatabase {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_lifecycle() {
        let db = AnalysisDatabase::new();

        // Open
        db.open_document(
            "file:///test.tidal".into(),
            "d1 $ sound \"bd\"".into(),
            1,
            "tidal".into(),
        );

        assert!(db.document("file:///test.tidal").is_some());

        // Update
        db.update_document_full("file:///test.tidal", "d1 $ sound \"sd\"".into(), 2);

        let doc = db.document("file:///test.tidal").unwrap();
        assert_eq!(doc.version, 2);
        assert!(doc.content().contains("sd"));

        // Close
        db.close_document("file:///test.tidal");
        assert!(db.document("file:///test.tidal").is_none());
    }

    #[test]
    fn test_parsing_cache() {
        let db = AnalysisDatabase::new();

        db.open_document(
            "file:///test.tidal".into(),
            r#"d1 $ sound "bd sd""#.into(),
            1,
            "tidal".into(),
        );

        // First parse
        let parsed1 = db.parsed("file:///test.tidal");
        assert!(parsed1.is_some());

        // Should be cached
        let parsed2 = db.parsed("file:///test.tidal");
        assert!(parsed2.is_some());
        assert_eq!(parsed1.unwrap().version, parsed2.unwrap().version);

        // Update should invalidate cache
        db.update_document_full("file:///test.tidal", r#"d1 $ sound "hh""#.into(), 2);

        let parsed3 = db.parsed("file:///test.tidal");
        assert!(parsed3.is_some());
        assert_eq!(parsed3.unwrap().version, 2);
    }

    #[test]
    fn test_mini_notation_extraction() {
        let db = AnalysisDatabase::new();

        db.open_document(
            "file:///test.tidal".into(),
            r#"d1 $ sound "bd sd hh""#.into(),
            1,
            "tidal".into(),
        );

        let parsed = db.parsed("file:///test.tidal").unwrap();
        assert!(!parsed.mini_notations.is_empty());
    }
}
