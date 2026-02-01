//! Snapshot-based document state management
//!
//! Implements the gopls-style snapshot pattern where each edit creates
//! an immutable snapshot of the document state.

use ropey::Rope;
use std::sync::Arc;

/// A document in the workspace
#[derive(Debug, Clone)]
pub struct Document {
    /// Document URI
    pub uri: String,
    /// Document content as a rope for efficient editing
    content: Rope,
    /// Document version (for LSP)
    pub version: i32,
    /// Language ID
    pub language_id: String,
}

impl Document {
    /// Create a new document
    pub fn new(uri: String, content: String, version: i32, language_id: String) -> Self {
        Self {
            uri,
            content: Rope::from_str(&content),
            version,
            language_id,
        }
    }

    /// Get the full content as a string
    pub fn content(&self) -> String {
        self.content.to_string()
    }

    /// Get content as a rope reference
    pub fn rope(&self) -> &Rope {
        &self.content
    }

    /// Get the number of lines
    pub fn line_count(&self) -> usize {
        self.content.len_lines()
    }

    /// Get a specific line
    pub fn line(&self, line_idx: usize) -> Option<String> {
        if line_idx < self.content.len_lines() {
            Some(self.content.line(line_idx).to_string())
        } else {
            None
        }
    }

    /// Get the character offset for a line/column position
    pub fn offset_at(&self, line: usize, col: usize) -> Option<usize> {
        if line >= self.content.len_lines() {
            return None;
        }

        let line_start_char = self.content.line_to_char(line);
        let line_content = self.content.line(line);
        let col_char = col.min(line_content.len_chars());

        Some(line_start_char + col_char)
    }

    /// Get line/column for a byte offset
    pub fn position_at(&self, offset: usize) -> (usize, usize) {
        let line = self.content.byte_to_line(offset.min(self.content.len_bytes()));
        let line_start = self.content.line_to_byte(line);
        let col = self.content.line(line)
            .chars()
            .take_while(|_| {
                let current_offset = line_start + self.content.line(line)
                    .chars()
                    .take_while(|_| true)
                    .map(|c| c.len_utf8())
                    .sum::<usize>();
                current_offset <= offset
            })
            .count();

        (line, col)
    }

    /// Apply a full content change
    pub fn apply_full_change(&mut self, content: String, version: i32) {
        self.content = Rope::from_str(&content);
        self.version = version;
    }

    /// Apply an incremental change
    pub fn apply_incremental_change(
        &mut self,
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
        text: &str,
        version: i32,
    ) {
        if let (Some(start_offset), Some(end_offset)) = (
            self.offset_at(start_line, start_col),
            self.offset_at(end_line, end_col),
        ) {
            self.content.remove(start_offset..end_offset);
            self.content.insert(start_offset, text);
            self.version = version;
        }
    }
}

/// An immutable snapshot of the workspace state
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// Documents in this snapshot
    documents: Arc<dashmap::DashMap<String, Document>>,
    /// Snapshot version (monotonically increasing)
    pub version: u64,
}

impl Snapshot {
    /// Create a new empty snapshot
    pub fn new() -> Self {
        Self {
            documents: Arc::new(dashmap::DashMap::new()),
            version: 0,
        }
    }

    /// Get a document by URI
    pub fn document(&self, uri: &str) -> Option<Document> {
        self.documents.get(uri).map(|d| d.clone())
    }

    /// Check if a document exists
    pub fn has_document(&self, uri: &str) -> bool {
        self.documents.contains_key(uri)
    }

    /// Get all document URIs
    pub fn document_uris(&self) -> Vec<String> {
        self.documents.iter().map(|e| e.key().clone()).collect()
    }

    /// Create a new snapshot with an added/updated document
    pub fn with_document(&self, doc: Document) -> Self {
        let new_documents = Arc::new(dashmap::DashMap::new());

        // Copy existing documents
        for entry in self.documents.iter() {
            new_documents.insert(entry.key().clone(), entry.value().clone());
        }

        // Add/update the document
        new_documents.insert(doc.uri.clone(), doc);

        Self {
            documents: new_documents,
            version: self.version + 1,
        }
    }

    /// Create a new snapshot with a document removed
    pub fn without_document(&self, uri: &str) -> Self {
        let new_documents = Arc::new(dashmap::DashMap::new());

        // Copy existing documents except the removed one
        for entry in self.documents.iter() {
            if entry.key() != uri {
                new_documents.insert(entry.key().clone(), entry.value().clone());
            }
        }

        Self {
            documents: new_documents,
            version: self.version + 1,
        }
    }
}

impl Default for Snapshot {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_creation() {
        let doc = Document::new(
            "file:///test.tidal".into(),
            "d1 $ sound \"bd sd\"".into(),
            1,
            "tidal".into(),
        );

        assert_eq!(doc.uri, "file:///test.tidal");
        assert_eq!(doc.version, 1);
        assert_eq!(doc.content(), "d1 $ sound \"bd sd\"");
    }

    #[test]
    fn test_document_line_access() {
        let doc = Document::new(
            "file:///test.tidal".into(),
            "line1\nline2\nline3".into(),
            1,
            "tidal".into(),
        );

        assert_eq!(doc.line_count(), 3);
        assert_eq!(doc.line(0), Some("line1\n".into()));
        assert_eq!(doc.line(1), Some("line2\n".into()));
        assert_eq!(doc.line(2), Some("line3".into()));
        assert_eq!(doc.line(3), None);
    }

    #[test]
    fn test_document_offset() {
        let doc = Document::new(
            "file:///test.tidal".into(),
            "abc\ndef".into(),
            1,
            "tidal".into(),
        );

        assert_eq!(doc.offset_at(0, 0), Some(0));
        assert_eq!(doc.offset_at(0, 2), Some(2));
        assert_eq!(doc.offset_at(1, 0), Some(4));
        assert_eq!(doc.offset_at(1, 2), Some(6));
    }

    #[test]
    fn test_incremental_change() {
        let mut doc = Document::new(
            "file:///test.tidal".into(),
            "hello world".into(),
            1,
            "tidal".into(),
        );

        // Replace "world" with "rust"
        doc.apply_incremental_change(0, 6, 0, 11, "rust", 2);

        assert_eq!(doc.content(), "hello rust");
        assert_eq!(doc.version, 2);
    }

    #[test]
    fn test_snapshot_immutability() {
        let snapshot1 = Snapshot::new();
        let doc = Document::new(
            "file:///test.tidal".into(),
            "content".into(),
            1,
            "tidal".into(),
        );

        let snapshot2 = snapshot1.with_document(doc);

        // Original snapshot should not have the document
        assert!(!snapshot1.has_document("file:///test.tidal"));
        // New snapshot should have it
        assert!(snapshot2.has_document("file:///test.tidal"));
        assert_eq!(snapshot2.version, 1);
    }

    #[test]
    fn test_snapshot_remove_document() {
        let doc = Document::new(
            "file:///test.tidal".into(),
            "content".into(),
            1,
            "tidal".into(),
        );

        let snapshot1 = Snapshot::new().with_document(doc);
        let snapshot2 = snapshot1.without_document("file:///test.tidal");

        assert!(snapshot1.has_document("file:///test.tidal"));
        assert!(!snapshot2.has_document("file:///test.tidal"));
    }
}
