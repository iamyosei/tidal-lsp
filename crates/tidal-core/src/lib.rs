//! TidalCycles Core Model
//!
//! This crate provides the core data model for TidalCycles:
//! - Built-in function definitions
//! - Effect parameter definitions
//! - Sample directory scanning

pub mod effects;
pub mod functions;
pub mod samples;

pub use effects::{Effect, EffectDatabase};
pub use functions::{Function, FunctionDatabase, Parameter};
pub use samples::{Sample, SampleDatabase};
