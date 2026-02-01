//! TidalCycles Language Server
//!
//! Main entry point for the tidal-lsp binary.

use tower_lsp::{LspService, Server};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

mod config;
mod dispatch;
mod server;

use server::TidalLanguageServer;

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer().with_writer(std::io::stderr))
        .with(EnvFilter::from_default_env().add_directive("tidal_lsp=info".parse().unwrap()))
        .init();

    // Handle --version flag
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("tidal-lsp {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("TidalCycles Language Server");
        println!();
        println!("Usage: tidal-lsp [OPTIONS]");
        println!();
        println!("Options:");
        println!("  -V, --version    Print version information");
        println!("  -h, --help       Print help information");
        println!("  --stdio          Use stdio for communication (default)");
        return;
    }

    tracing::info!("Starting TidalCycles Language Server v{}", env!("CARGO_PKG_VERSION"));

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(TidalLanguageServer::new);
    Server::new(stdin, stdout, socket).serve(service).await;
}
