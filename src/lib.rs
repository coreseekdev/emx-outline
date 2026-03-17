//! EMX Outline - Tree-sitter based outline extraction tool
//!
//! Uses wasm-based tree-sitter parsers loaded via wasmtime.

pub mod cli;
pub mod parser_registry;
pub mod query_processor;
pub mod query_registry;

pub use cli::{CliArgs, OutputFormat, parse_args};
pub use parser_registry::{ParserRegistry, ParserInfo, ParserError};
pub use query_processor::{QueryProcessor, QueryResult, CapturedNode, ProcessorError};
pub use query_registry::{QueryRegistry, QueryInfo, QueryError};
