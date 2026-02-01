//! LSP Server implementation
//!
//! Main server struct implementing the tower-lsp LanguageServer trait.

use crate::config::ServerConfig;
use crate::dispatch::{
    position_to_line_col, to_lsp_completion, to_lsp_diagnostic, to_lsp_hover,
    to_lsp_location, to_lsp_signature_help,
};
use lsp_types::{
    CompletionOptions, CompletionParams, CompletionResponse, Diagnostic as LspDiagnostic,
    DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams,
    DidSaveTextDocumentParams, GotoDefinitionParams, GotoDefinitionResponse, Hover, HoverParams,
    HoverProviderCapability, InitializeParams, InitializeResult, InitializedParams, Location,
    MessageType, OneOf, ServerCapabilities, ServerInfo, SignatureHelp, SignatureHelpOptions,
    SignatureHelpParams, TextDocumentSyncCapability, TextDocumentSyncKind,
    TextDocumentSyncOptions, WorkDoneProgressOptions,
};
use std::sync::Arc;
use tidal_analysis::{analyze_context, AnalysisDatabase};
use tidal_ide::{complete, diagnose, goto_definition, hover, signature_help, GotoDefinitionResult};
use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result;
use tower_lsp::{Client, LanguageServer};

/// The TidalCycles Language Server
pub struct TidalLanguageServer {
    /// LSP client for sending notifications
    client: Client,
    /// Analysis database
    db: Arc<RwLock<AnalysisDatabase>>,
    /// Server configuration (reserved for future use)
    #[allow(dead_code)]
    config: Arc<RwLock<ServerConfig>>,
}

impl TidalLanguageServer {
    /// Create a new language server instance
    pub fn new(client: Client) -> Self {
        Self {
            client,
            db: Arc::new(RwLock::new(AnalysisDatabase::new())),
            config: Arc::new(RwLock::new(ServerConfig::default())),
        }
    }

    /// Publish diagnostics for a document
    async fn publish_diagnostics(&self, uri: &str) {
        let db = self.db.read().await;
        let diagnostics = diagnose(&db, uri);

        let lsp_diagnostics: Vec<LspDiagnostic> =
            diagnostics.into_iter().map(to_lsp_diagnostic).collect();

        if let Ok(url) = lsp_types::Url::parse(uri) {
            self.client
                .publish_diagnostics(url, lsp_diagnostics, None)
                .await;
        }
    }

    /// Get mini-notation spans for context analysis
    fn get_mini_notation_spans(
        db: &AnalysisDatabase,
        uri: &str,
    ) -> Vec<(tidal_syntax::Span, String)> {
        db.parsed(uri)
            .map(|parsed| {
                parsed
                    .mini_notations
                    .iter()
                    .map(|m| {
                        // Get content from span - approximate since we don't store content
                        let content = if let Some(doc) = db.document(uri) {
                            let text = doc.content();
                            // Content span is inside the quotes
                            let start = m.span.start + 1;
                            let end = m.span.end.saturating_sub(1);
                            if start < end && end <= text.len() {
                                text[start..end].to_string()
                            } else {
                                String::new()
                            }
                        } else {
                            String::new()
                        };
                        (m.span, content)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for TidalLanguageServer {
    async fn initialize(&self, _params: InitializeParams) -> Result<InitializeResult> {
        tracing::info!("Initializing TidalCycles Language Server");

        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Options(
                    TextDocumentSyncOptions {
                        open_close: Some(true),
                        change: Some(TextDocumentSyncKind::INCREMENTAL),
                        save: Some(lsp_types::TextDocumentSyncSaveOptions::SaveOptions(
                            lsp_types::SaveOptions {
                                include_text: Some(false),
                            },
                        )),
                        ..Default::default()
                    },
                )),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec![
                        "\"".into(),
                        "#".into(),
                        "$".into(),
                        " ".into(),
                        ":".into(),
                    ]),
                    resolve_provider: Some(false),
                    work_done_progress_options: WorkDoneProgressOptions::default(),
                    all_commit_characters: None,
                    completion_item: None,
                }),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                signature_help_provider: Some(SignatureHelpOptions {
                    trigger_characters: Some(vec!["(".into(), " ".into(), "$".into()]),
                    retrigger_characters: Some(vec![",".into()]),
                    work_done_progress_options: WorkDoneProgressOptions::default(),
                }),
                definition_provider: Some(OneOf::Left(true)),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "tidal-lsp".into(),
                version: Some(env!("CARGO_PKG_VERSION").into()),
            }),
        })
    }

    async fn initialized(&self, _params: InitializedParams) {
        tracing::info!("TidalCycles Language Server initialized");
        self.client
            .log_message(MessageType::INFO, "TidalCycles Language Server ready")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        tracing::info!("Shutting down TidalCycles Language Server");
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        tracing::debug!("Document opened: {}", uri);

        {
            let db = self.db.write().await;
            db.open_document(
                uri.clone(),
                params.text_document.text,
                params.text_document.version,
                params.text_document.language_id,
            );
        }

        self.publish_diagnostics(&uri).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        tracing::debug!("Document changed: {}", uri);

        {
            let db = self.db.write().await;

            for change in params.content_changes {
                if let Some(range) = change.range {
                    // Incremental change
                    db.update_document_incremental(
                        &uri,
                        range.start.line as usize,
                        range.start.character as usize,
                        range.end.line as usize,
                        range.end.character as usize,
                        &change.text,
                        params.text_document.version,
                    );
                } else {
                    // Full change
                    db.update_document_full(&uri, change.text, params.text_document.version);
                }
            }
        }

        self.publish_diagnostics(&uri).await;
    }

    async fn did_save(&self, params: DidSaveTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        tracing::debug!("Document saved: {}", uri);

        // Re-publish diagnostics on save
        self.publish_diagnostics(&uri).await;
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri.to_string();
        tracing::debug!("Document closed: {}", uri);

        {
            let db = self.db.write().await;
            db.close_document(&uri);
        }

        // Clear diagnostics
        if let Ok(url) = lsp_types::Url::parse(&uri) {
            self.client.publish_diagnostics(url, vec![], None).await;
        }
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri.to_string();
        let (line, col) = position_to_line_col(params.text_document_position.position);

        tracing::debug!("Completion requested at {}:{}:{}", uri, line, col);

        let db = self.db.read().await;

        // Get document content and mini-notation spans
        let content = match db.document(&uri) {
            Some(doc) => doc.content(),
            None => return Ok(None),
        };

        let mini_spans = Self::get_mini_notation_spans(&db, &uri);
        let mini_spans_ref: Vec<(tidal_syntax::Span, &str)> =
            mini_spans.iter().map(|(s, c)| (*s, c.as_str())).collect();

        // Analyze context
        let context = analyze_context(&content, line, col, &mini_spans_ref);

        // Generate completions
        let items = complete(&db, &context);

        // Convert to LSP format
        let lsp_items: Vec<_> = items.into_iter().map(to_lsp_completion).collect();

        Ok(Some(CompletionResponse::Array(lsp_items)))
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri.to_string();
        let (line, col) = position_to_line_col(params.text_document_position_params.position);

        tracing::debug!("Hover requested at {}:{}:{}", uri, line, col);

        let db = self.db.read().await;

        match hover(&db, &uri, line, col) {
            Some(info) => Ok(Some(to_lsp_hover(info))),
            None => Ok(None),
        }
    }

    async fn signature_help(&self, params: SignatureHelpParams) -> Result<Option<SignatureHelp>> {
        let uri = params.text_document_position_params.text_document.uri.to_string();
        let (line, col) = position_to_line_col(params.text_document_position_params.position);

        tracing::debug!("Signature help requested at {}:{}:{}", uri, line, col);

        let db = self.db.read().await;

        // Get content and analyze context
        let content = match db.document(&uri) {
            Some(doc) => doc.content(),
            None => return Ok(None),
        };

        let mini_spans = Self::get_mini_notation_spans(&db, &uri);
        let mini_spans_ref: Vec<(tidal_syntax::Span, &str)> =
            mini_spans.iter().map(|(s, c)| (*s, c.as_str())).collect();

        let context = analyze_context(&content, line, col, &mini_spans_ref);

        // Get signature help based on context
        use tidal_analysis::ContextKind;
        match context.kind {
            ContextKind::FunctionArgument { function, argument_index } => {
                if let Some(help) = signature_help(&db, &function, argument_index) {
                    return Ok(Some(to_lsp_signature_help(help)));
                }
            }
            ContextKind::EffectValue { effect } => {
                if let Some(help) = tidal_ide::signature::effect_signature_help(&db, &effect) {
                    return Ok(Some(to_lsp_signature_help(help)));
                }
            }
            _ => {}
        }

        Ok(None)
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>> {
        let uri = params.text_document_position_params.text_document.uri.to_string();
        let (line, col) = position_to_line_col(params.text_document_position_params.position);

        tracing::debug!("Go to definition requested at {}:{}:{}", uri, line, col);

        let db = self.db.read().await;

        match goto_definition(&db, &uri, line, col) {
            GotoDefinitionResult::Definition(def) => {
                if let Some(location) = to_lsp_location(&def.uri, &def.span) {
                    return Ok(Some(GotoDefinitionResponse::Scalar(location)));
                }
            }
            GotoDefinitionResult::Definitions(defs) => {
                let locations: Vec<Location> = defs
                    .into_iter()
                    .filter_map(|d| to_lsp_location(&d.uri, &d.span))
                    .collect();
                if !locations.is_empty() {
                    return Ok(Some(GotoDefinitionResponse::Array(locations)));
                }
            }
            GotoDefinitionResult::ExternalLink { url, name } => {
                // For external links, we could show a message
                self.client
                    .show_message(
                        MessageType::INFO,
                        format!("'{}' is a built-in. See: {}", name, url),
                    )
                    .await;
            }
            GotoDefinitionResult::NotFound => {}
        }

        Ok(None)
    }
}
