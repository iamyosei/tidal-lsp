//! TidalCycles Syntax Layer
//!
//! This crate provides syntax parsing for TidalCycles code:
//! - Haskell syntax parsing via tree-sitter-haskell
//! - Mini-notation parsing via pest
//! - AST definitions and utilities

pub mod ast;
pub mod haskell;
pub mod mini_notation;

pub use ast::{MiniNotationNode, ParseError, ParseResult, Span};
pub use haskell::HaskellParser;
pub use mini_notation::MiniNotationParser;
