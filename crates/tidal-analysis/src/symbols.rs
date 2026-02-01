//! Symbol table for user-defined bindings
//!
//! Tracks let bindings, where clauses, and top-level definitions
//! for go-to-definition and hover support.

use std::collections::HashMap;
use tidal_syntax::Span;

/// A symbol definition
#[derive(Debug, Clone)]
pub struct Symbol {
    /// Symbol name
    pub name: String,
    /// Definition location
    pub span: Span,
    /// Document URI where defined
    pub uri: String,
    /// Symbol kind
    pub kind: SymbolKind,
}

/// Kind of symbol
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    /// Top-level function or pattern
    Function,
    /// Let binding
    Let,
    /// Where binding
    Where,
    /// Pattern variable
    Variable,
}

/// Symbol table for a document
#[derive(Debug, Clone, Default)]
pub struct SymbolTable {
    /// Symbols by name
    symbols: HashMap<String, Vec<Symbol>>,
}

impl SymbolTable {
    /// Create a new empty symbol table
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
        }
    }

    /// Add a binding to the symbol table
    pub fn add_binding(&mut self, name: String, span: Span, uri: String) {
        let symbol = Symbol {
            name: name.clone(),
            span,
            uri,
            kind: SymbolKind::Let, // Default to let, could be refined
        };

        self.symbols.entry(name).or_default().push(symbol);
    }

    /// Add a symbol with explicit kind
    pub fn add_symbol(&mut self, symbol: Symbol) {
        self.symbols
            .entry(symbol.name.clone())
            .or_default()
            .push(symbol);
    }

    /// Look up a symbol by name
    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name).and_then(|symbols| symbols.first())
    }

    /// Look up all symbols with a given name
    pub fn lookup_all(&self, name: &str) -> &[Symbol] {
        self.symbols.get(name).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Find symbol at a specific position
    pub fn symbol_at(&self, offset: usize) -> Option<&Symbol> {
        for symbols in self.symbols.values() {
            for symbol in symbols {
                if symbol.span.contains(offset) {
                    return Some(symbol);
                }
            }
        }
        None
    }

    /// Get all symbols
    pub fn all_symbols(&self) -> impl Iterator<Item = &Symbol> {
        self.symbols.values().flatten()
    }

    /// Get symbols matching a prefix
    pub fn with_prefix(&self, prefix: &str) -> Vec<&Symbol> {
        self.symbols
            .iter()
            .filter(|(name, _)| name.starts_with(prefix))
            .flat_map(|(_, symbols)| symbols.iter())
            .collect()
    }

    /// Merge another symbol table into this one
    pub fn merge(&mut self, other: SymbolTable) {
        for (name, symbols) in other.symbols {
            self.symbols.entry(name).or_default().extend(symbols);
        }
    }

    /// Get the number of symbols
    pub fn len(&self) -> usize {
        self.symbols.values().map(|v| v.len()).sum()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_lookup() {
        let mut table = SymbolTable::new();

        table.add_binding(
            "myPattern".into(),
            Span::from_bytes(0, 9),
            "file:///test.tidal".into(),
        );

        let symbol = table.lookup("myPattern").unwrap();
        assert_eq!(symbol.name, "myPattern");
    }

    #[test]
    fn test_prefix_search() {
        let mut table = SymbolTable::new();

        table.add_binding("pattern1".into(), Span::from_bytes(0, 8), "file:///test.tidal".into());
        table.add_binding("pattern2".into(), Span::from_bytes(10, 18), "file:///test.tidal".into());
        table.add_binding("other".into(), Span::from_bytes(20, 25), "file:///test.tidal".into());

        let results = table.with_prefix("pattern");
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_symbol_at_position() {
        let mut table = SymbolTable::new();

        table.add_binding("first".into(), Span::from_bytes(0, 5), "file:///test.tidal".into());
        table.add_binding("second".into(), Span::from_bytes(10, 16), "file:///test.tidal".into());

        assert!(table.symbol_at(2).is_some());
        assert_eq!(table.symbol_at(2).unwrap().name, "first");

        assert!(table.symbol_at(12).is_some());
        assert_eq!(table.symbol_at(12).unwrap().name, "second");

        assert!(table.symbol_at(7).is_none());
    }
}
