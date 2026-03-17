//! EMX Outline - Tree-sitter based outline extraction tool
//!
//! Uses wasm-based tree-sitter parsers loaded via wasmtime.
//!
//! Usage: emx-outline <verb> <file>
//!
//! Examples:
//!   emx-outline outline README.md
//!   emx-outline symbols src/main.rs

mod cli;
mod parser_registry;
mod query_processor;
mod query_registry;

use std::fs;

use parser_registry::ParserRegistry;
use query_processor::QueryProcessor;
use query_registry::QueryRegistry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse command line arguments
    let args = cli::parse_args()?;

    // Create parser registry
    let mut parser_registry = ParserRegistry::new()?;

    // Create query registry
    let mut query_registry = QueryRegistry::new(parser_registry.parser_path().to_path_buf());

    // Read source file
    let source = fs::read_to_string(&args.file)?;

    // Create query processor and process the file
    let mut processor = QueryProcessor::new(&mut parser_registry, &mut query_registry);
    let result = processor.process_file(&args.file, &args.verb, &source)?;

    // Output JSON
    println!("{}", serde_json::to_string_pretty(&result)?);

    Ok(())
}
