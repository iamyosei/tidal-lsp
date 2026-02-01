//! Request dispatching and conversion utilities
//!
//! Converts between LSP types and internal IDE types.

use lsp_types::{
    CompletionItem as LspCompletionItem, CompletionItemKind, DiagnosticSeverity as LspDiagnosticSeverity,
    Documentation, Hover, HoverContents, MarkupContent, MarkupKind, Position, Range,
    SignatureHelp as LspSignatureHelp, SignatureInformation, ParameterInformation, ParameterLabel,
    Location, Url,
};
use tidal_ide::{
    CompletionItem, CompletionKind, Diagnostic, DiagnosticSeverity, HoverInfo, SignatureHelp,
};
use tidal_syntax::Span;

/// Convert internal span to LSP range
pub fn span_to_range(span: &Span) -> Range {
    Range {
        start: Position {
            line: span.start_line as u32,
            character: span.start_col as u32,
        },
        end: Position {
            line: span.end_line as u32,
            character: span.end_col as u32,
        },
    }
}

/// Convert LSP position to line/column
pub fn position_to_line_col(pos: Position) -> (usize, usize) {
    (pos.line as usize, pos.character as usize)
}

/// Convert internal completion item to LSP completion item
pub fn to_lsp_completion(item: CompletionItem) -> LspCompletionItem {
    let kind = match item.kind {
        CompletionKind::Function => Some(CompletionItemKind::FUNCTION),
        CompletionKind::Effect => Some(CompletionItemKind::PROPERTY),
        CompletionKind::Sample => Some(CompletionItemKind::FILE),
        CompletionKind::Variable => Some(CompletionItemKind::VARIABLE),
        CompletionKind::Keyword => Some(CompletionItemKind::KEYWORD),
        CompletionKind::Snippet => Some(CompletionItemKind::SNIPPET),
    };

    let documentation = item.documentation.map(|doc| {
        Documentation::MarkupContent(MarkupContent {
            kind: MarkupKind::Markdown,
            value: doc,
        })
    });

    let insert_text_format = if item.kind == CompletionKind::Snippet {
        Some(lsp_types::InsertTextFormat::SNIPPET)
    } else {
        None
    };

    LspCompletionItem {
        label: item.label,
        kind,
        detail: item.detail,
        documentation,
        insert_text: item.insert_text,
        insert_text_format,
        sort_text: Some(format!("{:05}", item.sort_priority)),
        filter_text: item.filter_text,
        ..Default::default()
    }
}

/// Convert internal diagnostic to LSP diagnostic
pub fn to_lsp_diagnostic(diag: Diagnostic) -> lsp_types::Diagnostic {
    let severity = match diag.severity {
        DiagnosticSeverity::Error => Some(LspDiagnosticSeverity::ERROR),
        DiagnosticSeverity::Warning => Some(LspDiagnosticSeverity::WARNING),
        DiagnosticSeverity::Information => Some(LspDiagnosticSeverity::INFORMATION),
        DiagnosticSeverity::Hint => Some(LspDiagnosticSeverity::HINT),
    };

    let related_information = if diag.related.is_empty() {
        None
    } else {
        Some(
            diag.related
                .into_iter()
                .map(|r| lsp_types::DiagnosticRelatedInformation {
                    location: Location {
                        uri: Url::parse("file:///").unwrap(), // Would need proper URI
                        range: span_to_range(&r.span),
                    },
                    message: r.message,
                })
                .collect(),
        )
    };

    lsp_types::Diagnostic {
        range: span_to_range(&diag.span),
        severity,
        code: diag.code.map(lsp_types::NumberOrString::String),
        source: Some("tidal-lsp".into()),
        message: diag.message,
        related_information,
        ..Default::default()
    }
}

/// Convert internal hover info to LSP hover
pub fn to_lsp_hover(info: HoverInfo) -> Hover {
    Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value: info.contents,
        }),
        range: info.range.map(|s| span_to_range(&s)),
    }
}

/// Convert internal signature help to LSP signature help
pub fn to_lsp_signature_help(help: SignatureHelp) -> LspSignatureHelp {
    let signatures = help
        .signatures
        .into_iter()
        .map(|sig| SignatureInformation {
            label: sig.label,
            documentation: sig.documentation.map(|doc| {
                Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: doc,
                })
            }),
            parameters: Some(
                sig.parameters
                    .into_iter()
                    .map(|param| ParameterInformation {
                        label: ParameterLabel::Simple(param.label),
                        documentation: param.documentation.map(|doc| {
                            Documentation::MarkupContent(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: doc,
                            })
                        }),
                    })
                    .collect(),
            ),
            active_parameter: None,
        })
        .collect();

    LspSignatureHelp {
        signatures,
        active_signature: Some(help.active_signature as u32),
        active_parameter: Some(help.active_parameter as u32),
    }
}

/// Convert span and URI to LSP location
pub fn to_lsp_location(uri: &str, span: &Span) -> Option<Location> {
    let url = Url::parse(uri).ok()?;
    Some(Location {
        uri: url,
        range: span_to_range(span),
    })
}
