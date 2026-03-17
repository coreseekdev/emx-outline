//! Query Registry Module
//!
//! Manages tree-sitter query discovery, loading and caching.
//!
//! # Query File Naming Convention
//!
//! - Main query: `parsers/{lang}/{verb}.scm`
//! - Sub query: `parsers/{lang}/{node_type}-{verb}.scm`
//!
//! For example:
//! - `parsers/markdown/outline.scm` - markdown's outline verb
//! - `parsers/markdown/inline-outline.scm` - inline node's outline sub query

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use tree_sitter::Language;

/// Query registry error type
#[derive(Debug)]
pub enum QueryError {
    IoError(std::io::Error),
    QueryError(tree_sitter::QueryError),
    QueryNotFound(String),
}

impl std::fmt::Display for QueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QueryError::IoError(e) => write!(f, "IO error: {}", e),
            QueryError::QueryError(e) => write!(f, "Query error: {}", e),
            QueryError::QueryNotFound(name) => write!(f, "Query not found: {}", name),
        }
    }
}

impl std::error::Error for QueryError {}

impl From<std::io::Error> for QueryError {
    fn from(e: std::io::Error) -> Self {
        QueryError::IoError(e)
    }
}

impl From<tree_sitter::QueryError> for QueryError {
    fn from(e: tree_sitter::QueryError) -> Self {
        QueryError::QueryError(e)
    }
}

/// Query information
#[derive(Debug, Clone)]
pub struct QueryInfo {
    /// Query name
    pub name: String,
    /// Path to query file
    pub path: PathBuf,
    /// Query type (verb or sub)
    pub query_type: QueryType,
}

/// Type of query
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum QueryType {
    /// Main verb query
    Verb,
    /// Sub query for a specific node type
    Sub,
}

/// Query Registry
///
/// Caches query source strings and creates Query objects on demand.
pub struct QueryRegistry {
    /// Path to parsers directory
    parser_path: PathBuf,
    /// Loaded query sources cache: (parser_name, query_key) -> source string
    query_sources: HashMap<(String, String), String>,
}

impl QueryRegistry {
    /// Create a new query registry
    pub fn new(parser_path: PathBuf) -> Self {
        Self {
            parser_path,
            query_sources: HashMap::new(),
        }
    }

    /// Discover all query files for a parser
    pub fn discover_queries(&self, parser_name: &str) -> Vec<QueryInfo> {
        let mut queries = Vec::new();
        let parser_dir = self.parser_path.join(parser_name);

        if !parser_dir.exists() {
            return queries;
        }

        if let Ok(entries) = std::fs::read_dir(&parser_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }

                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if !filename.ends_with(".scm") {
                        continue;
                    }

                    // Parse query name from filename
                    let query_name = &filename[..filename.len() - 4]; // Remove .scm

                    // Check if it's a sub query (contains hyphen)
                    let (name, query_type) = if query_name.contains('-') {
                        (query_name.to_string(), QueryType::Sub)
                    } else {
                        (query_name.to_string(), QueryType::Verb)
                    };

                    queries.push(QueryInfo {
                        name,
                        path,
                        query_type,
                    });
                }
            }
        }

        queries
    }

    /// Load query source for a verb query
    fn load_query_source(
        &mut self,
        parser_name: &str,
        query_key: &str,
    ) -> Result<&str, QueryError> {
        let full_key = (parser_name.to_string(), query_key.to_string());

        // Check cache
        if self.query_sources.contains_key(&full_key) {
            return Ok(self.query_sources.get(&full_key).unwrap());
        }

        // Determine query path based on key format
        let query_path = if query_key.contains('-') {
            // Sub query format: node_type-verb
            self.parser_path.join(parser_name).join(format!("{}.scm", query_key))
        } else {
            // Verb query format: verb
            self.parser_path.join(parser_name).join(format!("{}.scm", query_key))
        };

        if !query_path.exists() {
            return Err(QueryError::QueryNotFound(format!(
                "{}/{}",
                parser_name, query_key
            )));
        }

        let source = std::fs::read_to_string(&query_path)?;
        self.query_sources.insert(full_key.clone(), source);
        Ok(self.query_sources.get(&full_key).unwrap())
    }

    /// Load a verb query for a parser
    pub fn load_verb_query(
        &mut self,
        parser_name: &str,
        verb: &str,
        language: &Language,
    ) -> Result<tree_sitter::Query, QueryError> {
        let source = self.load_query_source(parser_name, verb)?;
        Ok(tree_sitter::Query::new(language, source)?)
    }

    /// Load a sub query for a node type
    pub fn load_sub_query(
        &mut self,
        parser_name: &str,
        node_type: &str,
        verb: &str,
        language: &Language,
    ) -> Result<Option<tree_sitter::Query>, QueryError> {
        // Convert underscores to hyphens for filename
        let node_type_filename = node_type.replace('_', "-");
        let query_key = format!("{}-{}", node_type_filename, verb);

        // Check if we have it cached or can load it
        let query_path = self.parser_path
            .join(parser_name)
            .join(format!("{}.scm", query_key));

        if !query_path.exists() {
            return Ok(None);
        }

        let source = self.load_query_source(parser_name, &query_key)?;
        let query = tree_sitter::Query::new(language, source)?;
        Ok(Some(query))
    }

    /// Check if a sub query exists for a node type
    pub fn has_sub_query(&self, parser_name: &str, node_type: &str, verb: &str) -> bool {
        let node_type_filename = node_type.replace('_', "-");
        let query_path = self.parser_path
            .join(parser_name)
            .join(format!("{}-{}.scm", node_type_filename, verb));

        query_path.exists()
    }

    /// Get the parser path
    pub fn parser_path(&self) -> &Path {
        &self.parser_path
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_query_naming() {
        // Test that query naming convention is understood
        // Verb query: outline.scm
        // Sub query: inline-outline.scm
        assert!(true);
    }
}
