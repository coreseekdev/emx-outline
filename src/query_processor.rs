//! Query Processor Module
//!
//! Executes tree-sitter queries on source files and produces hierarchical results.
//!
//! # Processing Flow
//!
//! 1. Determine language from file extension
//! 2. Load main parser and verb query
//! 3. Parse source file -> Tree
//! 4. Apply query -> captured node list
//! 5. For each captured node:
//!    a. Check if sub query exists: {node_type}-{verb}.scm
//!    b. Check if sub parser exists: {node_type}_parser.wasm
//!    c. If both exist:
//!       - Extract node text
//!       - Parse with sub parser
//!       - Query with sub query
//!       - Recursively process
//! 6. Return hierarchical CapturedNode tree

use std::path::Path;

use serde::{Deserialize, Serialize};
use tree_sitter::{Node, QueryCursor, Tree};
use tree_sitter::StreamingIterator;

use crate::parser_registry::ParserRegistry;
use crate::query_registry::QueryRegistry;

/// A captured node from a query
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedNode {
    /// Capture name from the query (e.g., "heading1", "code")
    pub capture_name: String,
    /// Node kind/type (e.g., "atx_heading", "fenced_code_block")
    pub kind: String,
    /// Start position (row, column)
    pub start: (usize, usize),
    /// End position (row, column)
    pub end: (usize, usize),
    /// Text content of the node
    pub text: String,
    /// Recursive child nodes from sub queries
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<CapturedNode>,
}

/// Result of processing a file with a verb query
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    /// File path that was processed
    pub file_path: String,
    /// Language detected from file extension
    pub language: String,
    /// Verb that was applied
    pub verb: String,
    /// Captured nodes from the query
    pub captures: Vec<CapturedNode>,
}

/// Query processor error type
#[derive(Debug)]
pub enum ProcessorError {
    ParserError(crate::parser_registry::ParserError),
    QueryError(crate::query_registry::QueryError),
    ParseError(String),
    NoParserForFile(String),
}

impl std::fmt::Display for ProcessorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProcessorError::ParserError(e) => write!(f, "Parser error: {}", e),
            ProcessorError::QueryError(e) => write!(f, "Query error: {}", e),
            ProcessorError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            ProcessorError::NoParserForFile(path) => write!(f, "No parser for file: {}", path),
        }
    }
}

impl std::error::Error for ProcessorError {}

impl From<crate::parser_registry::ParserError> for ProcessorError {
    fn from(e: crate::parser_registry::ParserError) -> Self {
        ProcessorError::ParserError(e)
    }
}

impl From<crate::query_registry::QueryError> for ProcessorError {
    fn from(e: crate::query_registry::QueryError) -> Self {
        ProcessorError::QueryError(e)
    }
}

/// Query processor that executes verb queries on source files
pub struct QueryProcessor<'a> {
    parser_registry: &'a mut ParserRegistry,
    query_registry: &'a mut QueryRegistry,
}

impl<'a> QueryProcessor<'a> {
    /// Create a new query processor
    pub fn new(
        parser_registry: &'a mut ParserRegistry,
        query_registry: &'a mut QueryRegistry,
    ) -> Self {
        Self {
            parser_registry,
            query_registry,
        }
    }

    /// Process a file with a verb query
    pub fn process_file(
        &mut self,
        file_path: &Path,
        verb: &str,
        source: &str,
    ) -> Result<QueryResult, ProcessorError> {
        // Get parser name from file extension
        let parser_name = self.parser_registry
            .get_parser_for_file(file_path)
            .cloned()
            .ok_or_else(|| ProcessorError::NoParserForFile(file_path.display().to_string()))?;

        // Load parser and get language
        let (language, _wasm_store) = self.parser_registry.load_parser(&parser_name)?;

        // Load verb query
        let query = self.query_registry.load_verb_query(&parser_name, verb, &language)?;

        // Create parser and parse
        let mut parser_instance = self.parser_registry.create_parser(&parser_name)?;

        let tree = parser_instance
            .parse(source, None)
            .ok_or_else(|| ProcessorError::ParseError("Failed to parse source".to_string()))?;

        // Apply query and capture nodes
        let captures = self.query_tree(
            &tree,
            &query,
            source,
            &parser_name,
            verb,
            &language,
        )?;

        Ok(QueryResult {
            file_path: file_path.display().to_string(),
            language: parser_name,
            verb: verb.to_string(),
            captures,
        })
    }

    /// Query a tree and capture nodes
    fn query_tree(
        &mut self,
        tree: &Tree,
        query: &tree_sitter::Query,
        source: &str,
        parser_name: &str,
        verb: &str,
        language: &tree_sitter::Language,
    ) -> Result<Vec<CapturedNode>, ProcessorError> {
        let mut captures = Vec::new();
        let mut cursor = QueryCursor::new();

        let capture_names: Vec<String> = query.capture_names().iter().map(|s| s.to_string()).collect();

        // Use streaming iterator pattern
        let mut matches = cursor.matches(query, tree.root_node(), source.as_bytes());

        while let Some(m) = matches.next() {
            for capture in m.captures {
                let node = capture.node;
                let capture_idx = capture.index as usize;
                let capture_name = capture_names.get(capture_idx)
                    .cloned()
                    .unwrap_or_else(|| format!("capture_{}", capture_idx));

                // Get node text
                let text = node.utf8_text(source.as_bytes())
                    .unwrap_or("")
                    .to_string();

                // Build captured node
                let captured = self.build_captured_node(
                    node,
                    capture_name,
                    text,
                    source,
                    parser_name,
                    verb,
                    language,
                )?;

                captures.push(captured);
            }
        }

        Ok(captures)
    }

    /// Build a captured node with optional recursive children
    fn build_captured_node(
        &mut self,
        node: Node,
        capture_name: String,
        text: String,
        source: &str,
        parser_name: &str,
        verb: &str,
        _main_language: &tree_sitter::Language,
    ) -> Result<CapturedNode, ProcessorError> {
        let kind = node.kind().to_string();
        let start = (node.start_position().row, node.start_position().column);
        let end = (node.end_position().row, node.end_position().column);

        // Check for sub query and sub parser
        let children = self.process_sub_nodes(node, source, parser_name, verb)?;

        Ok(CapturedNode {
            capture_name,
            kind,
            start,
            end,
            text,
            children,
        })
    }

    /// Process sub nodes if sub query and sub parser exist
    fn process_sub_nodes(
        &mut self,
        node: Node,
        source: &str,
        parser_name: &str,
        verb: &str,
    ) -> Result<Vec<CapturedNode>, ProcessorError> {
        let node_type = node.kind();
        let node_type_filename = node_type.replace('_', "-");

        // Check if sub query exists
        if !self.query_registry.has_sub_query(parser_name, node_type, verb) {
            return Ok(Vec::new());
        }

        // Check if sub parser exists
        let parser_info = self.parser_registry.get_parser_info(parser_name);
        let has_sub_parser = parser_info
            .map(|info| info.sub_parsers.contains_key(node_type) ||
                        info.sub_parsers.keys().any(|k| k.replace('_', "-") == node_type_filename))
            .unwrap_or(false);

        if !has_sub_parser {
            return Ok(Vec::new());
        }

        // Extract node text
        let node_text = match node.utf8_text(source.as_bytes()) {
            Ok(text) => text,
            Err(_) => return Ok(Vec::new()),
        };

        // Load sub parser
        let sub_result = self.parser_registry.load_sub_parser(parser_name, node_type)?;
        let Some((sub_language, _wasm_store)) = sub_result else {
            return Ok(Vec::new());
        };

        // Load sub query
        let sub_query = self.query_registry.load_sub_query(
            parser_name,
            node_type,
            verb,
            &sub_language,
        )?;

        let Some(query) = sub_query else {
            return Ok(Vec::new());
        };

        // Create sub parser and parse
        // Use the sub parser name convention
        let sub_parser_name = format!("{}_{}", parser_name, node_type);
        let sub_tree = match self.parser_registry.create_parser(&sub_parser_name) {
            Ok(mut p) => p.parse(node_text, None),
            Err(_) => {
                // Fallback: can't create sub parser
                None
            }
        };

        let Some(sub_tree) = sub_tree else {
            return Ok(Vec::new());
        };

        // Apply sub query
        let mut children = Vec::new();
        let mut cursor = QueryCursor::new();

        let capture_names: Vec<String> = query.capture_names().iter().map(|s| s.to_string()).collect();

        // Use streaming iterator pattern
        let mut matches = cursor.matches(&query, sub_tree.root_node(), node_text.as_bytes());

        while let Some(m) = matches.next() {
            for capture in m.captures {
                let sub_node = capture.node;
                let capture_idx = capture.index as usize;
                let capture_name = capture_names.get(capture_idx)
                    .cloned()
                    .unwrap_or_else(|| format!("capture_{}", capture_idx));

                let text = sub_node.utf8_text(node_text.as_bytes())
                    .unwrap_or("")
                    .to_string();

                children.push(CapturedNode {
                    capture_name,
                    kind: sub_node.kind().to_string(),
                    start: (sub_node.start_position().row, sub_node.start_position().column),
                    end: (sub_node.end_position().row, sub_node.end_position().column),
                    text,
                    children: Vec::new(), // Could recurse further if needed
                });
            }
        }

        Ok(children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_captured_node_serialization() {
        let node = CapturedNode {
            capture_name: "heading1".to_string(),
            kind: "atx_heading".to_string(),
            start: (0, 0),
            end: (0, 10),
            text: "# Title".to_string(),
            children: vec![],
        };

        let json = serde_json::to_string(&node).unwrap();
        assert!(json.contains("heading1"));
    }
}
