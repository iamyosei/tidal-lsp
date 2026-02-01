//! AST definitions for TidalCycles syntax
//!
//! Provides common AST types used by both the Haskell parser
//! and the mini-notation parser.

use serde::{Deserialize, Serialize};

/// A source location span
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    /// Start byte offset
    pub start: usize,
    /// End byte offset
    pub end: usize,
    /// Start line (0-indexed)
    pub start_line: usize,
    /// Start column (0-indexed)
    pub start_col: usize,
    /// End line (0-indexed)
    pub end_line: usize,
    /// End column (0-indexed)
    pub end_col: usize,
}

impl Span {
    /// Create a new span
    pub fn new(start: usize, end: usize, start_line: usize, start_col: usize, end_line: usize, end_col: usize) -> Self {
        Self { start, end, start_line, start_col, end_line, end_col }
    }

    /// Create a span from byte offsets only (line/col will be 0)
    pub fn from_bytes(start: usize, end: usize) -> Self {
        Self { start, end, start_line: 0, start_col: 0, end_line: 0, end_col: 0 }
    }

    /// Check if a position is within this span
    pub fn contains(&self, offset: usize) -> bool {
        offset >= self.start && offset < self.end
    }

    /// Check if a line/column is within this span
    pub fn contains_position(&self, line: usize, col: usize) -> bool {
        if line < self.start_line || line > self.end_line {
            return false;
        }
        if line == self.start_line && col < self.start_col {
            return false;
        }
        if line == self.end_line && col >= self.end_col {
            return false;
        }
        true
    }

    /// Merge two spans
    pub fn merge(&self, other: &Span) -> Span {
        let (start, start_line, start_col) = if self.start <= other.start {
            (self.start, self.start_line, self.start_col)
        } else {
            (other.start, other.start_line, other.start_col)
        };
        let (end, end_line, end_col) = if self.end >= other.end {
            (self.end, self.end_line, self.end_col)
        } else {
            (other.end, other.end_line, other.end_col)
        };
        Span { start, end, start_line, start_col, end_line, end_col }
    }
}

impl Default for Span {
    fn default() -> Self {
        Self { start: 0, end: 0, start_line: 0, start_col: 0, end_line: 0, end_col: 0 }
    }
}

/// A parse error with location
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseError {
    /// Error message
    pub message: String,
    /// Error location
    pub span: Span,
    /// Error severity
    pub severity: ErrorSeverity,
}

/// Error severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorSeverity {
    /// Syntax error that prevents parsing
    Error,
    /// Warning that doesn't prevent parsing
    Warning,
    /// Informational hint
    Hint,
}

impl ParseError {
    /// Create a new error
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Self { message: message.into(), span, severity: ErrorSeverity::Error }
    }

    /// Create a new warning
    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Self { message: message.into(), span, severity: ErrorSeverity::Warning }
    }

    /// Create a new hint
    pub fn hint(message: impl Into<String>, span: Span) -> Self {
        Self { message: message.into(), span, severity: ErrorSeverity::Hint }
    }
}

/// Result type for parsing operations
/// Returns both the AST (possibly partial) and any errors encountered
pub struct ParseResult<T> {
    /// The parsed AST (may be partial if errors occurred)
    pub ast: T,
    /// Errors encountered during parsing
    pub errors: Vec<ParseError>,
}

impl<T> ParseResult<T> {
    /// Create a successful result with no errors
    pub fn ok(ast: T) -> Self {
        Self { ast, errors: Vec::new() }
    }

    /// Create a result with errors
    pub fn with_errors(ast: T, errors: Vec<ParseError>) -> Self {
        Self { ast, errors }
    }

    /// Check if parsing succeeded without errors
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// Check if there are any errors
    pub fn has_errors(&self) -> bool {
        self.errors.iter().any(|e| e.severity == ErrorSeverity::Error)
    }

    /// Map the AST type
    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> ParseResult<U> {
        ParseResult { ast: f(self.ast), errors: self.errors }
    }
}

/// Mini-notation AST node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiniNotationNode {
    /// Node type
    pub kind: MiniNotationKind,
    /// Node span
    pub span: Span,
    /// Child nodes
    pub children: Vec<MiniNotationNode>,
    /// Modifiers (*, /, !, @, ?)
    pub modifiers: Vec<Modifier>,
}

/// Mini-notation node types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MiniNotationKind {
    /// Root sequence
    Sequence,
    /// Group [...]
    Group,
    /// Alternation <...>
    Alternation,
    /// Polymetric group {...}
    Polymetric,
    /// Euclidean rhythm (n, k) or (n, k, r)
    Euclidean { pulses: u32, steps: u32, rotation: Option<u32> },
    /// Sample reference (e.g., "bd", "bd:2")
    Sample { name: String, variant: Option<u32> },
    /// Rest ~
    Rest,
    /// Elongate _
    Elongate,
    /// Number literal
    Number(f64),
    /// Error recovery placeholder
    Error,
}

/// A modifier applied to an element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modifier {
    /// Modifier type
    pub kind: ModifierKind,
    /// Modifier span
    pub span: Span,
}

/// Modifier types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ModifierKind {
    /// Repeat (* n)
    Repeat(f64),
    /// Slow (/ n)
    Slow(f64),
    /// Replicate (! n)
    Replicate(u32),
    /// Weight (@ n)
    Weight(f64),
    /// Degrade (? or ?n)
    Degrade(Option<f64>),
}

impl MiniNotationNode {
    /// Create a new node
    pub fn new(kind: MiniNotationKind, span: Span) -> Self {
        Self { kind, span, children: Vec::new(), modifiers: Vec::new() }
    }

    /// Add a child node
    pub fn with_child(mut self, child: MiniNotationNode) -> Self {
        self.children.push(child);
        self
    }

    /// Add children
    pub fn with_children(mut self, children: Vec<MiniNotationNode>) -> Self {
        self.children = children;
        self
    }

    /// Add a modifier
    pub fn with_modifier(mut self, modifier: Modifier) -> Self {
        self.modifiers.push(modifier);
        self
    }

    /// Add modifiers
    pub fn with_modifiers(mut self, modifiers: Vec<Modifier>) -> Self {
        self.modifiers = modifiers;
        self
    }

    /// Find node at a specific offset
    pub fn node_at(&self, offset: usize) -> Option<&MiniNotationNode> {
        if !self.span.contains(offset) {
            return None;
        }

        // Check children first (depth-first)
        for child in &self.children {
            if let Some(node) = child.node_at(offset) {
                return Some(node);
            }
        }

        // Return self if no child contains the offset
        Some(self)
    }

    /// Get all sample references in this node
    pub fn samples(&self) -> Vec<&MiniNotationNode> {
        let mut samples = Vec::new();
        self.collect_samples(&mut samples);
        samples
    }

    fn collect_samples<'a>(&'a self, samples: &mut Vec<&'a MiniNotationNode>) {
        if matches!(self.kind, MiniNotationKind::Sample { .. }) {
            samples.push(self);
        }
        for child in &self.children {
            child.collect_samples(samples);
        }
    }
}

/// A string literal extracted from Haskell code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringLiteral {
    /// The string content (without quotes)
    pub content: String,
    /// The span of the entire literal (including quotes)
    pub span: Span,
    /// The span of the content (excluding quotes)
    pub content_span: Span,
}

/// A function application extracted from Haskell code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionApplication {
    /// Function name
    pub name: String,
    /// Function name span
    pub name_span: Span,
    /// Arguments (can be other applications, literals, etc.)
    pub arguments: Vec<HaskellExpr>,
    /// Full span
    pub span: Span,
}

/// A Haskell expression (simplified for TidalCycles)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HaskellExpr {
    /// Function or variable name
    Identifier { name: String, span: Span },
    /// String literal
    StringLit(StringLiteral),
    /// Number literal
    NumberLit { value: f64, span: Span },
    /// Function application
    Application(Box<FunctionApplication>),
    /// Operator application (e.g., # for effect)
    Operator { op: String, left: Box<HaskellExpr>, right: Box<HaskellExpr>, span: Span },
    /// Dollar application ($)
    Dollar { left: Box<HaskellExpr>, right: Box<HaskellExpr>, span: Span },
    /// List literal
    List { elements: Vec<HaskellExpr>, span: Span },
    /// Parenthesized expression
    Parens { inner: Box<HaskellExpr>, span: Span },
    /// Let binding
    Let { bindings: Vec<(String, HaskellExpr)>, body: Box<HaskellExpr>, span: Span },
    /// Error placeholder
    Error { span: Span },
}

impl HaskellExpr {
    /// Get the span of this expression
    pub fn span(&self) -> Span {
        match self {
            HaskellExpr::Identifier { span, .. } => *span,
            HaskellExpr::StringLit(lit) => lit.span,
            HaskellExpr::NumberLit { span, .. } => *span,
            HaskellExpr::Application(app) => app.span,
            HaskellExpr::Operator { span, .. } => *span,
            HaskellExpr::Dollar { span, .. } => *span,
            HaskellExpr::List { span, .. } => *span,
            HaskellExpr::Parens { span, .. } => *span,
            HaskellExpr::Let { span, .. } => *span,
            HaskellExpr::Error { span } => *span,
        }
    }

    /// Find all string literals in this expression
    pub fn string_literals(&self) -> Vec<&StringLiteral> {
        let mut literals = Vec::new();
        self.collect_string_literals(&mut literals);
        literals
    }

    fn collect_string_literals<'a>(&'a self, literals: &mut Vec<&'a StringLiteral>) {
        match self {
            HaskellExpr::StringLit(lit) => literals.push(lit),
            HaskellExpr::Application(app) => {
                for arg in &app.arguments {
                    arg.collect_string_literals(literals);
                }
            }
            HaskellExpr::Operator { left, right, .. } => {
                left.collect_string_literals(literals);
                right.collect_string_literals(literals);
            }
            HaskellExpr::Dollar { left, right, .. } => {
                left.collect_string_literals(literals);
                right.collect_string_literals(literals);
            }
            HaskellExpr::List { elements, .. } => {
                for elem in elements {
                    elem.collect_string_literals(literals);
                }
            }
            HaskellExpr::Parens { inner, .. } => inner.collect_string_literals(literals),
            HaskellExpr::Let { bindings, body, .. } => {
                for (_, expr) in bindings {
                    expr.collect_string_literals(literals);
                }
                body.collect_string_literals(literals);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_span_contains() {
        let span = Span::from_bytes(10, 20);
        assert!(span.contains(10));
        assert!(span.contains(15));
        assert!(span.contains(19));
        assert!(!span.contains(9));
        assert!(!span.contains(20));
    }

    #[test]
    fn test_span_merge() {
        let span1 = Span::from_bytes(10, 20);
        let span2 = Span::from_bytes(15, 30);
        let merged = span1.merge(&span2);
        assert_eq!(merged.start, 10);
        assert_eq!(merged.end, 30);
    }

    #[test]
    fn test_mini_notation_node_at() {
        let child1 = MiniNotationNode::new(
            MiniNotationKind::Sample { name: "bd".into(), variant: None },
            Span::from_bytes(0, 2),
        );
        let child2 = MiniNotationNode::new(
            MiniNotationKind::Sample { name: "sd".into(), variant: None },
            Span::from_bytes(3, 5),
        );
        let root = MiniNotationNode::new(
            MiniNotationKind::Sequence,
            Span::from_bytes(0, 5),
        ).with_children(vec![child1, child2]);

        let node = root.node_at(1).unwrap();
        assert!(matches!(node.kind, MiniNotationKind::Sample { ref name, .. } if name == "bd"));

        let node = root.node_at(4).unwrap();
        assert!(matches!(node.kind, MiniNotationKind::Sample { ref name, .. } if name == "sd"));
    }
}
