//! EMX Outline - Tree-sitter based outline extraction tool
//!
//! Uses wasm-based tree-sitter parsers loaded via wasmtime.

mod parser_registry;

use parser_registry::{ParserRegistry, ParserError, ParserInfo};

fn main() -> Result<(), ParserError> {
    println!("emx-outline - tree-sitter parser registry demo");
    println!("===========================================");

    // Create parser registry
    let mut registry = ParserRegistry::new()?;

    println!("Parser path: {:?}", registry.parser_path());

    // List discovered parsers
    println!("\nDiscovered parsers:");
    for info in registry.list_parsers() {
        print_parser_info(info);
    }

    // Show extension mapping
    println!("\nExtension mapping:");
    for (ext, parser) in registry.extension_map() {
        println!("  {} -> {}", ext, parser);
    }

    // Try to load markdown parser - clone the name to avoid borrow issues
    if let Some(parser_name) = registry.get_parser_for_extension(".md") {
        let parser_name = parser_name.clone();
        println!("\nLoading parser for .md: {}", parser_name);

        let mut parser = registry.create_parser(&parser_name)?;

        // Parse sample markdown
        let source = r#"
# Hello World

This is a **markdown** document.

## Features

- Item 1
- Item 2
"#;

        let tree = parser.parse(source, None).ok_or_else(|| {
            ParserError::ParserNotFound("Failed to parse".to_string())
        })?;

        println!("\n=== Parse Tree ===");
        print_node(&tree.root_node(), source, 0);
    } else {
        println!("\nNo parser registered for .md extension");
    }

    Ok(())
}

fn print_parser_info(info: &ParserInfo) {
    println!("- {}:", info.name);
    println!("  Extensions: {:?}", info.extensions);
    println!("  Sub parsers: {:?}", info.sub_parsers.keys().collect::<Vec<_>>());
    println!("  Path: {:?}", info.path);
}

fn print_node(node: &tree_sitter::Node, source: &str, indent: usize) {
    let indent_str = "  ".repeat(indent);
    let kind = node.kind();
    let start = node.start_position();
    let end = node.end_position();

    if node.is_named() {
        println!("{}{} [{},{}]-[{},{}]", indent_str, kind, start.row, start.column, end.row, end.column);

        let mut cursor = node.walk();
        let mut children = node.children(&mut cursor);
        while let Some(child) = children.next() {
            print_node(&child, source, indent + 1);
        }
    } else {
        let text = node.utf8_text(source.as_bytes()).unwrap_or("?");
        println!("{}{} '{}' [{},{}]", indent_str, kind, text, start.row, start.column);
    }
}
