//! Haskell parser for TidalCycles
//!
//! Uses tree-sitter-haskell to parse Haskell/TidalCycles code and extract
//! relevant information like string literals, function applications, and bindings.

use crate::ast::{FunctionApplication, ParseError, ParseResult, Span, StringLiteral};
use tree_sitter::{Parser, Tree, Node};

/// Haskell parser using tree-sitter
pub struct HaskellParser {
    parser: Parser,
}

impl HaskellParser {
    /// Create a new Haskell parser
    pub fn new() -> Result<Self, String> {
        let mut parser = Parser::new();
        let language = tree_sitter_haskell::LANGUAGE;
        parser
            .set_language(&language.into())
            .map_err(|e| format!("Failed to load Haskell grammar: {}", e))?;

        Ok(Self { parser })
    }

    /// Parse Haskell/TidalCycles code
    pub fn parse(&mut self, source: &str) -> ParseResult<Tree> {
        match self.parser.parse(source, None) {
            Some(tree) => {
                let errors = self.collect_errors(&tree, source);
                ParseResult::with_errors(tree, errors)
            }
            None => {
                // Return empty tree with error
                let error = ParseError::error(
                    "Failed to parse Haskell code",
                    Span::from_bytes(0, source.len()),
                );
                // Create a dummy tree by parsing empty string
                let tree = self.parser.parse("", None).unwrap();
                ParseResult::with_errors(tree, vec![error])
            }
        }
    }

    /// Extract all string literals from parsed code
    pub fn extract_string_literals(&self, tree: &Tree, source: &str) -> Vec<StringLiteral> {
        let mut literals = Vec::new();
        self.find_string_literals(tree.root_node(), source, &mut literals);
        literals
    }

    /// Find the innermost node at a given position
    pub fn node_at_position<'a>(&self, tree: &'a Tree, line: usize, col: usize) -> Option<Node<'a>> {
        let root = tree.root_node();
        self.find_node_at_position(root, line, col)
    }

    /// Extract function applications from parsed code
    pub fn extract_function_applications(&self, tree: &Tree, source: &str) -> Vec<FunctionApplication> {
        let mut apps = Vec::new();
        self.find_function_applications(tree.root_node(), source, &mut apps);
        apps
    }

    /// Extract bindings (let, where) from parsed code
    pub fn extract_bindings(&self, tree: &Tree, source: &str) -> Vec<(String, Span)> {
        let mut bindings = Vec::new();
        self.find_bindings(tree.root_node(), source, &mut bindings);
        bindings
    }

    /// Get the context at a given position (what kind of expression we're in)
    pub fn get_context(&self, tree: &Tree, source: &str, line: usize, col: usize) -> CursorContext {
        let node = match self.node_at_position(tree, line, col) {
            Some(n) => n,
            None => return CursorContext::Unknown,
        };

        self.determine_context(node, source, line, col)
    }

    fn collect_errors(&self, tree: &Tree, source: &str) -> Vec<ParseError> {
        let mut errors = Vec::new();
        self.find_errors(tree.root_node(), source, &mut errors);
        errors
    }

    fn find_errors(&self, node: Node, source: &str, errors: &mut Vec<ParseError>) {
        if node.is_error() || node.is_missing() {
            let span = self.node_to_span(node, source);
            let message = if node.is_missing() {
                format!("Missing {}", node.kind())
            } else {
                "Syntax error".to_string()
            };
            errors.push(ParseError::error(message, span));
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.find_errors(child, source, errors);
        }
    }

    fn find_string_literals(&self, node: Node, source: &str, literals: &mut Vec<StringLiteral>) {
        // tree-sitter-haskell uses "string" for string literals
        if node.kind() == "string" {
            let span = self.node_to_span(node, source);
            let full_text = node.utf8_text(source.as_bytes()).unwrap_or("");

            // Remove quotes to get content
            let content = if full_text.len() >= 2 {
                full_text[1..full_text.len() - 1].to_string()
            } else {
                String::new()
            };

            let content_span = Span::new(
                span.start + 1,
                span.end.saturating_sub(1),
                span.start_line,
                span.start_col + 1,
                span.end_line,
                span.end_col.saturating_sub(1),
            );

            literals.push(StringLiteral {
                content,
                span,
                content_span,
            });
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.find_string_literals(child, source, literals);
        }
    }

    fn find_function_applications(&self, node: Node, source: &str, apps: &mut Vec<FunctionApplication>) {
        // Look for function application nodes
        if node.kind() == "apply" || node.kind() == "function_application" {
            if let Some(app) = self.parse_function_application(node, source) {
                apps.push(app);
            }
        }

        // Also check for infix applications (like $ or #)
        if node.kind() == "infix" || node.kind() == "infix_application" {
            // The operator is typically the middle child
            let mut cursor = node.walk();
            let children: Vec<_> = node.children(&mut cursor).collect();
            if children.len() >= 2 {
                // Check if first child is a function name
                if let Some(func_name) = children.first().and_then(|n| {
                    if n.kind() == "variable" || n.kind() == "name" {
                        Some(n.utf8_text(source.as_bytes()).unwrap_or("").to_string())
                    } else {
                        None
                    }
                }) {
                    let span = self.node_to_span(node, source);
                    let name_span = self.node_to_span(children[0], source);
                    apps.push(FunctionApplication {
                        name: func_name,
                        name_span,
                        arguments: Vec::new(), // Simplified
                        span,
                    });
                }
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.find_function_applications(child, source, apps);
        }
    }

    fn parse_function_application(&self, node: Node, source: &str) -> Option<FunctionApplication> {
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();

        if children.is_empty() {
            return None;
        }

        // First child is typically the function
        let func_node = children[0];
        let func_name = if func_node.kind() == "variable" || func_node.kind() == "name" {
            func_node.utf8_text(source.as_bytes()).unwrap_or("").to_string()
        } else {
            return None;
        };

        let span = self.node_to_span(node, source);
        let name_span = self.node_to_span(func_node, source);

        Some(FunctionApplication {
            name: func_name,
            name_span,
            arguments: Vec::new(), // Simplified - could be expanded
            span,
        })
    }

    fn find_bindings(&self, node: Node, source: &str, bindings: &mut Vec<(String, Span)>) {
        // Look for various binding constructs
        match node.kind() {
            "function" | "bind" | "pattern_bind" => {
                // Try to extract the name
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "variable" || child.kind() == "name" {
                        let name = child.utf8_text(source.as_bytes()).unwrap_or("").to_string();
                        let span = self.node_to_span(child, source);
                        bindings.push((name, span));
                        break;
                    }
                }
            }
            "let" | "let_expression" => {
                // Extract bindings from let
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "binds" || child.kind() == "local_binds" {
                        self.find_bindings(child, source, bindings);
                    }
                }
            }
            "where" => {
                // Extract bindings from where
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    self.find_bindings(child, source, bindings);
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.find_bindings(child, source, bindings);
        }
    }

    fn find_node_at_position<'a>(&self, node: Node<'a>, line: usize, col: usize) -> Option<Node<'a>> {
        let start = node.start_position();
        let end = node.end_position();

        // Check if position is within this node
        let in_range = (line > start.row || (line == start.row && col >= start.column))
            && (line < end.row || (line == end.row && col <= end.column));

        if !in_range {
            return None;
        }

        // Try to find a more specific child node
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if let Some(found) = self.find_node_at_position(child, line, col) {
                return Some(found);
            }
        }

        // Return this node if no child contains the position
        Some(node)
    }

    fn determine_context(&self, node: Node, source: &str, _line: usize, _col: usize) -> CursorContext {
        // Walk up the tree to determine context
        let mut current = Some(node);

        while let Some(n) = current {
            match n.kind() {
                "string" => {
                    // We're inside a string literal - check if it's a pattern
                    let text = n.utf8_text(source.as_bytes()).unwrap_or("");
                    return CursorContext::MiniNotation {
                        content: text.trim_matches('"').to_string(),
                        span: self.node_to_span(n, source),
                    };
                }
                "apply" | "function_application" => {
                    // We're in a function application
                    let mut cursor = n.walk();
                    let func_name: Option<String> = n.children(&mut cursor)
                        .next()
                        .map(|func| func.utf8_text(source.as_bytes()).unwrap_or("").to_string());
                    drop(cursor);
                    if let Some(name) = func_name {
                        return CursorContext::FunctionArgument {
                            function: name,
                            argument_index: 0, // Simplified
                        };
                    }
                }
                "infix" | "infix_application" => {
                    // Check for # operator (effect application)
                    let text = n.utf8_text(source.as_bytes()).unwrap_or("");
                    if text.contains('#') {
                        return CursorContext::EffectApplication;
                    }
                }
                _ => {}
            }
            current = n.parent();
        }

        CursorContext::TopLevel
    }

    fn node_to_span(&self, node: Node, source: &str) -> Span {
        let start = node.start_position();
        let end = node.end_position();

        // Calculate byte offsets
        let start_byte = self.position_to_offset(source, start.row, start.column);
        let end_byte = self.position_to_offset(source, end.row, end.column);

        Span::new(start_byte, end_byte, start.row, start.column, end.row, end.column)
    }

    fn position_to_offset(&self, source: &str, line: usize, col: usize) -> usize {
        let mut offset = 0;
        for (i, l) in source.lines().enumerate() {
            if i == line {
                return offset + col.min(l.len());
            }
            offset += l.len() + 1; // +1 for newline
        }
        source.len()
    }
}

impl Default for HaskellParser {
    fn default() -> Self {
        Self::new().expect("Failed to create Haskell parser")
    }
}

/// Context at the cursor position
#[derive(Debug, Clone)]
pub enum CursorContext {
    /// At top level (between statements)
    TopLevel,
    /// Inside a mini-notation string
    MiniNotation { content: String, span: Span },
    /// Inside a function argument
    FunctionArgument { function: String, argument_index: usize },
    /// After # operator (effect application)
    EffectApplication,
    /// Unknown context
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple() {
        let mut parser = HaskellParser::new().unwrap();
        let result = parser.parse(r#"d1 $ sound "bd sd""#);
        assert!(!result.has_errors());
    }

    #[test]
    fn test_extract_string_literals() {
        let mut parser = HaskellParser::new().unwrap();
        let source = r#"d1 $ sound "bd sd" # gain 0.8"#;
        let result = parser.parse(source);
        let literals = parser.extract_string_literals(&result.ast, source);

        assert_eq!(literals.len(), 1);
        assert_eq!(literals[0].content, "bd sd");
    }

    #[test]
    fn test_multiple_string_literals() {
        let mut parser = HaskellParser::new().unwrap();
        let source = r#"
            d1 $ sound "bd sd"
            d2 $ sound "hh*4"
        "#;
        let result = parser.parse(source);
        let literals = parser.extract_string_literals(&result.ast, source);

        assert_eq!(literals.len(), 2);
    }

    #[test]
    fn test_context_in_string() {
        let mut parser = HaskellParser::new().unwrap();
        let source = r#"d1 $ sound "bd sd""#;
        let result = parser.parse(source);

        // Position inside the string
        let context = parser.get_context(&result.ast, source, 0, 13);
        assert!(matches!(context, CursorContext::MiniNotation { .. }));
    }
}
