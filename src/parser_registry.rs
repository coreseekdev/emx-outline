//! Parser Registry Module
//!
//! Manages tree-sitter wasm parser discovery, loading and caching.
//!
//! # Directory Structure
//!
//! ```text
//! parsers/
//! ├── markdown.md          # Extension registration: .md -> markdown
//! ├── markdown.markdown    # Extension registration: .markdown -> markdown
//! └── markdown/
//!     ├── parser.wasm      # Main parser
//!     └── inline_parser.wasm      # Sub parser for "inline" node type
//! ```
//!
//! # Environment Variables
//!
//! - `EMX_PARSER_PATH`: Path to parsers directory (default: "./parsers")
//!
//! # Sub Parser Naming Convention
//!
//! Sub parsers are named: `<node_type>_parser.wasm`
//! - `_parser.wasm` is the suffix
//! - Node types with underscores use hyphens: `some-type_parser.wasm`
//! - Main parser is always named `parser.wasm`

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::env;

use tree_sitter::{Language, Parser, WasmStore};
use tree_sitter::wasmtime::Engine;

/// Default parser directory name
const DEFAULT_PARSER_DIR: &str = "parsers";

/// Main parser wasm file name
const MAIN_PARSER_FILE: &str = "parser.wasm";

/// Sub parser suffix
const SUB_PARSER_SUFFIX: &str = "_parser.wasm";

/// Parser registry error type
#[derive(Debug)]
#[allow(dead_code)]
pub enum ParserError {
    IoError(std::io::Error),
    WasmError(tree_sitter::WasmError),
    ParserNotFound(String),
    InvalidExtension(String),
    StoreNotAvailable,
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::IoError(e) => write!(f, "IO error: {}", e),
            ParserError::WasmError(e) => write!(f, "Wasm error: {:?}", e),
            ParserError::ParserNotFound(name) => write!(f, "Parser not found: {}", name),
            ParserError::InvalidExtension(ext) => write!(f, "Invalid extension: {}", ext),
            ParserError::StoreNotAvailable => write!(f, "Wasm store not available"),
        }
    }
}

impl std::error::Error for ParserError {}

impl From<std::io::Error> for ParserError {
    fn from(e: std::io::Error) -> Self {
        ParserError::IoError(e)
    }
}

impl From<tree_sitter::WasmError> for ParserError {
    fn from(e: tree_sitter::WasmError) -> Self {
        ParserError::WasmError(e)
    }
}

impl From<tree_sitter::LanguageError> for ParserError {
    fn from(e: tree_sitter::LanguageError) -> Self {
        ParserError::ParserNotFound(e.to_string())
    }
}

impl From<&str> for ParserError {
    fn from(e: &str) -> Self {
        ParserError::ParserNotFound(e.to_string())
    }
}

/// Parser information
#[derive(Debug, Clone)]
pub struct ParserInfo {
    /// Parser name (directory name)
    pub name: String,
    /// Path to parser directory
    pub path: PathBuf,
    /// Registered file extensions
    pub extensions: Vec<String>,
    /// Sub parsers mapping: node_type -> wasm file path
    pub sub_parsers: HashMap<String, PathBuf>,
}

/// Parser Registry
pub struct ParserRegistry {
    /// Path to parsers directory
    parser_path: PathBuf,
    /// Wasmtime engine
    engine: Engine,
    /// Loaded languages cache
    languages: HashMap<String, Language>,
    /// Extension to parser name mapping
    extension_map: HashMap<String, String>,
    /// Discovered parsers
    parsers: HashMap<String, ParserInfo>,
}

#[allow(dead_code)]
impl ParserRegistry {
    /// Create a new parser registry
    pub fn new() -> Result<Self, ParserError> {
        let parser_path = Self::get_parser_path()?;
        let engine = Engine::default();

        let mut registry = Self {
            parser_path,
            engine,
            languages: HashMap::new(),
            extension_map: HashMap::new(),
            parsers: HashMap::new(),
        };

        registry.discover_parsers()?;
        Ok(registry)
    }

    /// Get parser path from environment or default
    fn get_parser_path() -> Result<PathBuf, ParserError> {
        let path = env::var("EMX_PARSER_PATH")
            .unwrap_or_else(|_| DEFAULT_PARSER_DIR.to_string());
        Ok(PathBuf::from(path))
    }

    /// Discover all parsers in the parser directory
    fn discover_parsers(&mut self) -> Result<(), ParserError> {
        if !self.parser_path.exists() {
            println!("Parser directory does not exist: {:?}", self.parser_path);
            return Ok(());
        }

        // Scan for extension registration files
        self.scan_extension_files()?;

        // Scan for parser directories
        self.scan_parser_directories()?;

        Ok(())
    }

    /// Scan for extension registration files
    ///
    /// Files like `markdown.md` register `.md` extension to `markdown` parser
    fn scan_extension_files(&mut self) -> Result<(), ParserError> {
        let entries = std::fs::read_dir(&self.parser_path)?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            // Only process files (not directories)
            if !path.is_file() {
                continue;
            }

            // Check if file is empty (extension registration file)
            let metadata = std::fs::metadata(&path)?;
            if metadata.len() > 0 {
                continue; // Skip non-empty files
            }

            // Parse filename: <parser_name>.<extension>
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if let Some((parser_name, extension)) = Self::parse_extension_file(filename) {
                    self.extension_map.insert(extension, parser_name.to_string());
                }
            }
        }

        Ok(())
    }

    /// Parse extension registration filename
    fn parse_extension_file(filename: &str) -> Option<(&str, String)> {
        let dot_pos = filename.find('.')?;
        let parser_name = &filename[..dot_pos];
        let extension = format!(".{}", &filename[dot_pos + 1..]);
        Some((parser_name, extension))
    }

    /// Scan for parser directories
    fn scan_parser_directories(&mut self) -> Result<(), ParserError> {
        let entries = std::fs::read_dir(&self.parser_path)?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            // Only process directories
            if !path.is_dir() {
                continue;
            }

            // Check if parser.wasm exists
            let parser_wasm = path.join(MAIN_PARSER_FILE);
            if !parser_wasm.exists() {
                continue;
            }

            let name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string();

            // Discover sub parsers
            let sub_parsers = self.discover_sub_parsers(&path)?;

            // Get extensions for this parser
            let extensions: Vec<String> = self.extension_map
                .iter()
                .filter(|(_, parser)| *parser == &name)
                .map(|(ext, _)| ext.clone())
                .collect();

            let info = ParserInfo {
                name: name.clone(),
                path: path.clone(),
                extensions,
                sub_parsers,
            };

            self.parsers.insert(name, info);
        }

        Ok(())
    }

    /// Discover sub parsers in a parser directory
    ///
    /// Sub parser naming: sub_<node_type>_parser.wasm
    /// Node types with underscores use hyphens
    fn discover_sub_parsers(&self, parser_dir: &Path) -> Result<HashMap<String, PathBuf>, ParserError> {
        let mut sub_parsers = HashMap::new();

        let entries = std::fs::read_dir(parser_dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if let Some(node_type) = Self::parse_sub_parser_filename(filename) {
                    sub_parsers.insert(node_type, path);
                }
            }
        }

        Ok(sub_parsers)
    }

    /// Parse sub parser filename to extract node type
    fn parse_sub_parser_filename(filename: &str) -> Option<String> {
        if !filename.ends_with(SUB_PARSER_SUFFIX) {
            return None;
        }

        let node_type_raw = &filename[..filename.len() - SUB_PARSER_SUFFIX.len()];

        // "parser" is the main parser, not a sub parser
        if node_type_raw == "parser" || node_type_raw.is_empty() {
            return None;
        }

        // Convert hyphens back to underscores for node type
        // (underscores in filenames are replaced with hyphens)
        let node_type = node_type_raw.replace('-', "_");

        Some(node_type)
    }

    /// Create a new WasmStore and load a parser by name
    pub fn load_parser(&mut self, name: &str) -> Result<(Language, WasmStore), ParserError> {
        // Check cache
        if let Some(lang) = self.languages.get(name) {
            let wasm_store = WasmStore::new(&self.engine)?;
            return Ok((lang.clone(), wasm_store));
        }

        let info = self.parsers.get(name)
            .ok_or_else(|| ParserError::ParserNotFound(name.to_string()))?;

        let parser_wasm = info.path.join(MAIN_PARSER_FILE);
        let wasm_bytes = std::fs::read(&parser_wasm)?;

        let mut wasm_store = WasmStore::new(&self.engine)?;
        let language = wasm_store.load_language(name, &wasm_bytes)?;

        self.languages.insert(name.to_string(), language.clone());
        Ok((language, wasm_store))
    }

    /// Load sub parser for a node type
    pub fn load_sub_parser(&mut self, parser_name: &str, node_type: &str) -> Result<Option<(Language, WasmStore)>, ParserError> {
        let info = self.parsers.get(parser_name)
            .ok_or_else(|| ParserError::ParserNotFound(parser_name.to_string()))?;

        // Convert underscores to hyphens for filename lookup
        let node_type_filename = node_type.replace('_', "-");
        let cache_key = format!("{}::{}", parser_name, node_type);

        // Check cache
        if let Some(lang) = self.languages.get(&cache_key) {
            let wasm_store = WasmStore::new(&self.engine)?;
            return Ok(Some((lang.clone(), wasm_store)));
        }

        // Find sub parser file
        let sub_parser_path = info.sub_parsers.get(node_type)
            .or_else(|| info.sub_parsers.iter()
                .find(|(k, _)| k.replace('_', "-") == node_type_filename)
                .map(|(_, v)| v));

        let Some(sub_path) = sub_parser_path else {
            return Ok(None);
        };

        let wasm_bytes = std::fs::read(sub_path)?;

        let mut wasm_store = WasmStore::new(&self.engine)?;
        let sub_name = format!("{}_{}", parser_name, node_type);
        let language = wasm_store.load_language(&sub_name, &wasm_bytes)?;

        self.languages.insert(cache_key, language.clone());
        Ok(Some((language, wasm_store)))
    }

    /// Get parser name for a file extension
    pub fn get_parser_for_extension(&self, extension: &str) -> Option<&String> {
        let ext = if extension.starts_with('.') {
            extension.to_string()
        } else {
            format!(".{}", extension)
        };
        self.extension_map.get(&ext)
    }

    /// Get parser for a file path
    pub fn get_parser_for_file(&self, path: &Path) -> Option<&String> {
        let extension = path.extension()?.to_str()?;
        self.get_parser_for_extension(extension)
    }

    /// Create a parser instance for a language
    pub fn create_parser(&mut self, name: &str) -> Result<Parser, ParserError> {
        let (language, wasm_store) = self.load_parser(name)?;

        let mut parser = Parser::new();
        parser.set_wasm_store(wasm_store)?;
        parser.set_language(&language)?;
        Ok(parser)
    }

    /// Get all registered parsers
    pub fn list_parsers(&self) -> Vec<&ParserInfo> {
        self.parsers.values().collect()
    }

    /// Get parser info by name
    pub fn get_parser_info(&self, name: &str) -> Option<&ParserInfo> {
        self.parsers.get(name)
    }

    /// Get the parser path
    pub fn parser_path(&self) -> &Path {
        &self.parser_path
    }

    /// Get extension map
    pub fn extension_map(&self) -> &HashMap<String, String> {
        &self.extension_map
    }
}

impl Default for ParserRegistry {
    fn default() -> Self {
        Self::new().expect("Failed to create parser registry")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_extension_file() {
        assert_eq!(
            ParserRegistry::parse_extension_file("markdown.md"),
            Some(("markdown", ".md".to_string()))
        );
        assert_eq!(
            ParserRegistry::parse_extension_file("rust.rs"),
            Some(("rust", ".rs".to_string()))
        );
        assert_eq!(ParserRegistry::parse_extension_file("noextension"), None);
    }

    #[test]
    fn test_parse_sub_parser_filename() {
        assert_eq!(
            ParserRegistry::parse_sub_parser_filename("inline_parser.wasm"),
            Some("inline".to_string())
        );
        assert_eq!(
            ParserRegistry::parse_sub_parser_filename("some-type_parser.wasm"),
            Some("some_type".to_string())
        );
        assert_eq!(ParserRegistry::parse_sub_parser_filename("parser.wasm"), None);
    }
}
