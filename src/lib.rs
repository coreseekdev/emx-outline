//! EMX Outline - Tree-sitter based outline extraction tool
//!
//! Uses wasm-based tree-sitter parsers loaded via wasmtime.

pub mod parser_registry;

pub use parser_registry::{ParserRegistry, ParserInfo, ParserError};
