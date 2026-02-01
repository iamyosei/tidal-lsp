//! Mini-notation parser for TidalCycles
//!
//! Parses the mini-notation patterns used in TidalCycles string literals.
//! Implements graceful error recovery to provide partial ASTs even with syntax errors.

use crate::ast::{MiniNotationKind, MiniNotationNode, Modifier, ModifierKind, ParseError, ParseResult, Span};
use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "mini_notation.pest"]
struct MiniNotationPestParser;

/// Mini-notation parser with error recovery
pub struct MiniNotationParser {
    /// Base offset for span calculation (offset within the containing string)
    base_offset: usize,
    /// Base line for span calculation
    base_line: usize,
    /// Base column for span calculation
    base_col: usize,
}

impl MiniNotationParser {
    /// Create a new parser
    pub fn new() -> Self {
        Self {
            base_offset: 0,
            base_line: 0,
            base_col: 0,
        }
    }

    /// Create a parser with a base offset (for patterns inside string literals)
    pub fn with_offset(offset: usize, line: usize, col: usize) -> Self {
        Self {
            base_offset: offset,
            base_line: line,
            base_col: col,
        }
    }

    /// Parse a mini-notation pattern
    pub fn parse(&self, input: &str) -> ParseResult<MiniNotationNode> {
        match MiniNotationPestParser::parse(Rule::pattern, input) {
            Ok(pairs) => {
                let mut errors = Vec::new();
                let ast = self.build_ast(pairs, input, &mut errors);
                ParseResult::with_errors(ast, errors)
            }
            Err(e) => {
                // Create error and attempt recovery
                let (line, col) = match e.line_col {
                    pest::error::LineColLocation::Pos((l, c)) => (l, c),
                    pest::error::LineColLocation::Span((l, c), _) => (l, c),
                };

                let error = ParseError::error(
                    format!("Syntax error: {}", e.variant.message()),
                    Span::new(
                        self.base_offset,
                        self.base_offset + input.len(),
                        self.base_line + line.saturating_sub(1),
                        if line == 1 { self.base_col + col.saturating_sub(1) } else { col.saturating_sub(1) },
                        self.base_line + line.saturating_sub(1),
                        if line == 1 { self.base_col + col } else { col },
                    ),
                );

                // Attempt error recovery
                let (ast, mut recovery_errors) = self.recover_parse(input);
                recovery_errors.insert(0, error);

                ParseResult::with_errors(ast, recovery_errors)
            }
        }
    }

    /// Attempt to recover from parse errors
    fn recover_parse(&self, input: &str) -> (MiniNotationNode, Vec<ParseError>) {
        let mut errors = Vec::new();
        let mut children = Vec::new();

        // Try to parse individual tokens/words as samples
        let mut current_pos = 0;
        for word in input.split_whitespace() {
            if let Some(pos) = input[current_pos..].find(word) {
                let start = current_pos + pos;
                let end = start + word.len();

                // Try to parse this token
                if let Some(node) = self.try_parse_token(word, start, &mut errors) {
                    children.push(node);
                }

                current_pos = end;
            }
        }

        // If we couldn't parse anything, create an error node
        if children.is_empty() {
            let node = MiniNotationNode::new(
                MiniNotationKind::Error,
                self.make_span(0, input.len(), input),
            );
            return (node, errors);
        }

        let span = if children.is_empty() {
            self.make_span(0, input.len(), input)
        } else {
            children.first().unwrap().span.merge(&children.last().unwrap().span)
        };

        let root = MiniNotationNode::new(MiniNotationKind::Sequence, span)
            .with_children(children);

        (root, errors)
    }

    /// Try to parse a single token
    fn try_parse_token(&self, token: &str, offset: usize, errors: &mut Vec<ParseError>) -> Option<MiniNotationNode> {
        // Check for unclosed brackets
        if token.starts_with('[') && !token.ends_with(']') {
            errors.push(ParseError::error(
                "Unclosed bracket '['",
                self.make_span_simple(offset, offset + 1),
            ));
        }
        if token.starts_with('<') && !token.ends_with('>') {
            errors.push(ParseError::error(
                "Unclosed angle bracket '<'",
                self.make_span_simple(offset, offset + 1),
            ));
        }
        if token.starts_with('{') && !token.ends_with('}') {
            errors.push(ParseError::error(
                "Unclosed brace '{'",
                self.make_span_simple(offset, offset + 1),
            ));
        }

        // Check for rest
        if token == "~" {
            return Some(MiniNotationNode::new(
                MiniNotationKind::Rest,
                self.make_span_simple(offset, offset + 1),
            ));
        }

        // Check for elongate
        if token == "_" {
            return Some(MiniNotationNode::new(
                MiniNotationKind::Elongate,
                self.make_span_simple(offset, offset + 1),
            ));
        }

        // Try to parse as sample reference (with optional :variant and modifiers)
        let (name, rest) = self.split_sample_name(token);
        if !name.is_empty() && name.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') {
            let (variant, modifiers_str) = self.parse_variant_and_modifiers(rest);
            let modifiers = self.parse_modifiers_str(modifiers_str, offset + name.len() + variant.map_or(0, |_| 2), errors);

            return Some(MiniNotationNode::new(
                MiniNotationKind::Sample { name: name.to_string(), variant },
                self.make_span_simple(offset, offset + token.len()),
            ).with_modifiers(modifiers));
        }

        // Try to parse as number
        if let Ok(n) = token.parse::<f64>() {
            return Some(MiniNotationNode::new(
                MiniNotationKind::Number(n),
                self.make_span_simple(offset, offset + token.len()),
            ));
        }

        None
    }

    /// Split a token into sample name and the rest
    fn split_sample_name<'a>(&self, token: &'a str) -> (&'a str, &'a str) {
        let end = token
            .find(|c: char| c == ':' || c == '*' || c == '/' || c == '!' || c == '@' || c == '?')
            .unwrap_or(token.len());
        (&token[..end], &token[end..])
    }

    /// Parse variant and modifiers from the rest of the token
    fn parse_variant_and_modifiers<'a>(&self, rest: &'a str) -> (Option<u32>, &'a str) {
        if rest.starts_with(':') {
            let variant_end = rest[1..]
                .find(|c: char| !c.is_ascii_digit())
                .map(|i| i + 1)
                .unwrap_or(rest.len());
            let variant = rest[1..variant_end].parse().ok();
            (variant, &rest[variant_end..])
        } else {
            (None, rest)
        }
    }

    /// Parse modifiers from a string
    fn parse_modifiers_str(&self, s: &str, base: usize, _errors: &mut Vec<ParseError>) -> Vec<Modifier> {
        let mut modifiers = Vec::new();
        let mut pos = 0;
        let chars: Vec<char> = s.chars().collect();

        while pos < chars.len() {
            let start = pos;
            match chars[pos] {
                '*' => {
                    pos += 1;
                    let num_start = pos;
                    while pos < chars.len() && (chars[pos].is_ascii_digit() || chars[pos] == '.') {
                        pos += 1;
                    }
                    if let Ok(n) = s[num_start..pos].parse::<f64>() {
                        modifiers.push(Modifier {
                            kind: ModifierKind::Repeat(n),
                            span: self.make_span_simple(base + start, base + pos),
                        });
                    }
                }
                '/' => {
                    pos += 1;
                    let num_start = pos;
                    while pos < chars.len() && (chars[pos].is_ascii_digit() || chars[pos] == '.') {
                        pos += 1;
                    }
                    if let Ok(n) = s[num_start..pos].parse::<f64>() {
                        modifiers.push(Modifier {
                            kind: ModifierKind::Slow(n),
                            span: self.make_span_simple(base + start, base + pos),
                        });
                    }
                }
                '!' => {
                    pos += 1;
                    let num_start = pos;
                    while pos < chars.len() && chars[pos].is_ascii_digit() {
                        pos += 1;
                    }
                    if let Ok(n) = s[num_start..pos].parse::<u32>() {
                        modifiers.push(Modifier {
                            kind: ModifierKind::Replicate(n),
                            span: self.make_span_simple(base + start, base + pos),
                        });
                    }
                }
                '@' => {
                    pos += 1;
                    let num_start = pos;
                    while pos < chars.len() && (chars[pos].is_ascii_digit() || chars[pos] == '.') {
                        pos += 1;
                    }
                    if let Ok(n) = s[num_start..pos].parse::<f64>() {
                        modifiers.push(Modifier {
                            kind: ModifierKind::Weight(n),
                            span: self.make_span_simple(base + start, base + pos),
                        });
                    }
                }
                '?' => {
                    pos += 1;
                    let num_start = pos;
                    while pos < chars.len() && (chars[pos].is_ascii_digit() || chars[pos] == '.') {
                        pos += 1;
                    }
                    let prob = if num_start < pos {
                        s[num_start..pos].parse::<f64>().ok()
                    } else {
                        None
                    };
                    modifiers.push(Modifier {
                        kind: ModifierKind::Degrade(prob),
                        span: self.make_span_simple(base + start, base + pos),
                    });
                }
                _ => {
                    pos += 1;
                }
            }
        }

        modifiers
    }

    /// Build AST from pest parse result
    fn build_ast(
        &self,
        pairs: pest::iterators::Pairs<Rule>,
        input: &str,
        errors: &mut Vec<ParseError>,
    ) -> MiniNotationNode {
        let mut root = MiniNotationNode::new(
            MiniNotationKind::Sequence,
            self.make_span(0, input.len(), input),
        );

        for pair in pairs {
            match pair.as_rule() {
                Rule::pattern => {
                    for inner in pair.into_inner() {
                        if inner.as_rule() == Rule::sequence {
                            root = self.build_sequence(inner, input, errors);
                        }
                    }
                }
                _ => {}
            }
        }

        root
    }

    fn build_sequence(
        &self,
        pair: pest::iterators::Pair<Rule>,
        input: &str,
        errors: &mut Vec<ParseError>,
    ) -> MiniNotationNode {
        let span = self.pest_span_to_span(pair.as_span(), input);
        let mut children = Vec::new();

        for inner in pair.into_inner() {
            if inner.as_rule() == Rule::element {
                if let Some(node) = self.build_element(inner, input, errors) {
                    children.push(node);
                }
            }
        }

        MiniNotationNode::new(MiniNotationKind::Sequence, span).with_children(children)
    }

    fn build_element(
        &self,
        pair: pest::iterators::Pair<Rule>,
        input: &str,
        errors: &mut Vec<ParseError>,
    ) -> Option<MiniNotationNode> {
        let span = self.pest_span_to_span(pair.as_span(), input);
        let mut node = None;
        let mut modifiers = Vec::new();

        for inner in pair.into_inner() {
            match inner.as_rule() {
                Rule::group => {
                    node = Some(self.build_group(inner, input, errors));
                }
                Rule::alternation => {
                    node = Some(self.build_alternation(inner, input, errors));
                }
                Rule::polymetric => {
                    node = Some(self.build_polymetric(inner, input, errors));
                }
                Rule::atom => {
                    node = self.build_atom(inner, input, errors);
                }
                Rule::modifiers => {
                    modifiers = self.build_modifiers(inner, input);
                }
                _ => {}
            }
        }

        node.map(|mut n| {
            n.span = span;
            n.modifiers = modifiers;
            n
        })
    }

    fn build_group(
        &self,
        pair: pest::iterators::Pair<Rule>,
        input: &str,
        errors: &mut Vec<ParseError>,
    ) -> MiniNotationNode {
        let span = self.pest_span_to_span(pair.as_span(), input);
        let mut children = Vec::new();

        for inner in pair.into_inner() {
            if inner.as_rule() == Rule::sequence {
                let seq = self.build_sequence(inner, input, errors);
                children = seq.children;
            }
        }

        MiniNotationNode::new(MiniNotationKind::Group, span).with_children(children)
    }

    fn build_alternation(
        &self,
        pair: pest::iterators::Pair<Rule>,
        input: &str,
        errors: &mut Vec<ParseError>,
    ) -> MiniNotationNode {
        let span = self.pest_span_to_span(pair.as_span(), input);
        let mut children = Vec::new();

        for inner in pair.into_inner() {
            if inner.as_rule() == Rule::sequence {
                let seq = self.build_sequence(inner, input, errors);
                children = seq.children;
            }
        }

        MiniNotationNode::new(MiniNotationKind::Alternation, span).with_children(children)
    }

    fn build_polymetric(
        &self,
        pair: pest::iterators::Pair<Rule>,
        input: &str,
        errors: &mut Vec<ParseError>,
    ) -> MiniNotationNode {
        let span = self.pest_span_to_span(pair.as_span(), input);
        let mut children = Vec::new();

        for inner in pair.into_inner() {
            if inner.as_rule() == Rule::sequence {
                children.push(self.build_sequence(inner, input, errors));
            }
        }

        MiniNotationNode::new(MiniNotationKind::Polymetric, span).with_children(children)
    }

    fn build_atom(
        &self,
        pair: pest::iterators::Pair<Rule>,
        input: &str,
        errors: &mut Vec<ParseError>,
    ) -> Option<MiniNotationNode> {
        let span = self.pest_span_to_span(pair.as_span(), input);

        for inner in pair.into_inner() {
            match inner.as_rule() {
                Rule::euclidean => {
                    return Some(self.build_euclidean(inner, input));
                }
                Rule::sample_ref => {
                    return Some(self.build_sample_ref(inner, input, errors));
                }
                Rule::rest => {
                    return Some(MiniNotationNode::new(MiniNotationKind::Rest, span));
                }
                Rule::elongate => {
                    return Some(MiniNotationNode::new(MiniNotationKind::Elongate, span));
                }
                Rule::number => {
                    if let Ok(n) = inner.as_str().parse::<f64>() {
                        return Some(MiniNotationNode::new(MiniNotationKind::Number(n), span));
                    }
                }
                Rule::chord => {
                    // Treat chords as samples for now
                    let text = inner.as_str();
                    let name = text.trim_matches('\'').split(':').next().unwrap_or("");
                    return Some(MiniNotationNode::new(
                        MiniNotationKind::Sample { name: name.to_string(), variant: None },
                        span,
                    ));
                }
                _ => {}
            }
        }

        None
    }

    fn build_euclidean(&self, pair: pest::iterators::Pair<Rule>, input: &str) -> MiniNotationNode {
        let span = self.pest_span_to_span(pair.as_span(), input);
        let mut numbers = Vec::new();

        for inner in pair.into_inner() {
            if inner.as_rule() == Rule::number {
                if let Ok(n) = inner.as_str().parse::<u32>() {
                    numbers.push(n);
                }
            }
        }

        let (pulses, steps, rotation) = match numbers.len() {
            2 => (numbers[0], numbers[1], None),
            3 => (numbers[0], numbers[1], Some(numbers[2])),
            _ => (0, 0, None),
        };

        MiniNotationNode::new(
            MiniNotationKind::Euclidean { pulses, steps, rotation },
            span,
        )
    }

    fn build_sample_ref(
        &self,
        pair: pest::iterators::Pair<Rule>,
        input: &str,
        _errors: &mut Vec<ParseError>,
    ) -> MiniNotationNode {
        let span = self.pest_span_to_span(pair.as_span(), input);
        let mut name = String::new();
        let mut variant = None;

        for inner in pair.into_inner() {
            match inner.as_rule() {
                Rule::identifier => {
                    name = inner.as_str().to_string();
                }
                Rule::integer => {
                    variant = inner.as_str().parse().ok();
                }
                _ => {}
            }
        }

        MiniNotationNode::new(MiniNotationKind::Sample { name, variant }, span)
    }

    fn build_modifiers(&self, pair: pest::iterators::Pair<Rule>, input: &str) -> Vec<Modifier> {
        let mut modifiers = Vec::new();

        for inner in pair.into_inner() {
            if inner.as_rule() == Rule::modifier {
                if let Some(modifier) = self.build_modifier(inner, input) {
                    modifiers.push(modifier);
                }
            }
        }

        modifiers
    }

    fn build_modifier(&self, pair: pest::iterators::Pair<Rule>, input: &str) -> Option<Modifier> {
        let span = self.pest_span_to_span(pair.as_span(), input);

        for inner in pair.into_inner() {
            match inner.as_rule() {
                Rule::repeat => {
                    for num in inner.into_inner() {
                        if num.as_rule() == Rule::number {
                            if let Ok(n) = num.as_str().parse::<f64>() {
                                return Some(Modifier { kind: ModifierKind::Repeat(n), span });
                            }
                        }
                    }
                }
                Rule::slow => {
                    for num in inner.into_inner() {
                        if num.as_rule() == Rule::number {
                            if let Ok(n) = num.as_str().parse::<f64>() {
                                return Some(Modifier { kind: ModifierKind::Slow(n), span });
                            }
                        }
                    }
                }
                Rule::replicate => {
                    for num in inner.into_inner() {
                        if num.as_rule() == Rule::integer {
                            if let Ok(n) = num.as_str().parse::<u32>() {
                                return Some(Modifier { kind: ModifierKind::Replicate(n), span });
                            }
                        }
                    }
                }
                Rule::weight => {
                    for num in inner.into_inner() {
                        if num.as_rule() == Rule::number {
                            if let Ok(n) = num.as_str().parse::<f64>() {
                                return Some(Modifier { kind: ModifierKind::Weight(n), span });
                            }
                        }
                    }
                }
                Rule::degrade => {
                    let mut prob = None;
                    for num in inner.into_inner() {
                        if num.as_rule() == Rule::number {
                            prob = num.as_str().parse::<f64>().ok();
                        }
                    }
                    return Some(Modifier { kind: ModifierKind::Degrade(prob), span });
                }
                _ => {}
            }
        }

        None
    }

    fn pest_span_to_span(&self, pest_span: pest::Span, input: &str) -> Span {
        let start = pest_span.start();
        let end = pest_span.end();

        // Calculate line and column
        let (start_line, start_col) = self.offset_to_line_col(start, input);
        let (end_line, end_col) = self.offset_to_line_col(end, input);

        Span::new(
            self.base_offset + start,
            self.base_offset + end,
            self.base_line + start_line,
            if start_line == 0 { self.base_col + start_col } else { start_col },
            self.base_line + end_line,
            if end_line == 0 { self.base_col + end_col } else { end_col },
        )
    }

    fn make_span(&self, start: usize, end: usize, input: &str) -> Span {
        let (start_line, start_col) = self.offset_to_line_col(start, input);
        let (end_line, end_col) = self.offset_to_line_col(end, input);

        Span::new(
            self.base_offset + start,
            self.base_offset + end,
            self.base_line + start_line,
            if start_line == 0 { self.base_col + start_col } else { start_col },
            self.base_line + end_line,
            if end_line == 0 { self.base_col + end_col } else { end_col },
        )
    }

    fn make_span_simple(&self, start: usize, end: usize) -> Span {
        Span::new(
            self.base_offset + start,
            self.base_offset + end,
            self.base_line,
            self.base_col + start,
            self.base_line,
            self.base_col + end,
        )
    }

    fn offset_to_line_col(&self, offset: usize, input: &str) -> (usize, usize) {
        let mut line = 0;
        let mut col = 0;

        for (i, c) in input.char_indices() {
            if i >= offset {
                break;
            }
            if c == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }

        (line, col)
    }
}

impl Default for MiniNotationParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_pattern() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("bd sd hh");

        assert!(result.is_ok());
        assert_eq!(result.ast.children.len(), 3);

        if let MiniNotationKind::Sample { name, variant } = &result.ast.children[0].kind {
            assert_eq!(name, "bd");
            assert_eq!(*variant, None);
        } else {
            panic!("Expected sample");
        }
    }

    #[test]
    fn test_sample_with_variant() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("bd:2");

        assert!(result.is_ok());
        if let MiniNotationKind::Sample { name, variant } = &result.ast.children[0].kind {
            assert_eq!(name, "bd");
            assert_eq!(*variant, Some(2));
        } else {
            panic!("Expected sample");
        }
    }

    #[test]
    fn test_modifiers() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("bd*4");

        assert!(result.is_ok());
        assert_eq!(result.ast.children[0].modifiers.len(), 1);
        if let ModifierKind::Repeat(n) = result.ast.children[0].modifiers[0].kind {
            assert_eq!(n, 4.0);
        } else {
            panic!("Expected repeat modifier");
        }
    }

    #[test]
    fn test_group() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("[bd sd]");

        assert!(result.is_ok());
        assert!(matches!(result.ast.children[0].kind, MiniNotationKind::Group));
        assert_eq!(result.ast.children[0].children.len(), 2);
    }

    #[test]
    fn test_alternation() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("<bd sd hh>");

        assert!(result.is_ok());
        assert!(matches!(result.ast.children[0].kind, MiniNotationKind::Alternation));
        assert_eq!(result.ast.children[0].children.len(), 3);
    }

    #[test]
    fn test_euclidean() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("(3, 8)");

        assert!(result.is_ok());
        if let MiniNotationKind::Euclidean { pulses, steps, rotation } = result.ast.children[0].kind {
            assert_eq!(pulses, 3);
            assert_eq!(steps, 8);
            assert_eq!(rotation, None);
        } else {
            panic!("Expected euclidean");
        }
    }

    #[test]
    fn test_rest_and_elongate() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("bd ~ _ sd");

        assert!(result.is_ok());
        assert_eq!(result.ast.children.len(), 4);
        assert!(matches!(result.ast.children[1].kind, MiniNotationKind::Rest));
        assert!(matches!(result.ast.children[2].kind, MiniNotationKind::Elongate));
    }

    #[test]
    fn test_error_recovery_unclosed_bracket() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("[bd sd");

        assert!(result.has_errors());
        // Should still produce some AST
        assert!(!result.ast.children.is_empty() || matches!(result.ast.kind, MiniNotationKind::Error));
    }

    #[test]
    fn test_complex_pattern() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("[bd sd]*2 <hh oh> ~ cp:3?0.5");

        assert!(result.is_ok());
    }

    #[test]
    fn test_nested_groups() {
        let parser = MiniNotationParser::new();
        let result = parser.parse("[[bd bd] sd]");

        assert!(result.is_ok());
        assert!(matches!(result.ast.children[0].kind, MiniNotationKind::Group));
        assert!(matches!(result.ast.children[0].children[0].kind, MiniNotationKind::Group));
    }
}
