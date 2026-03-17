//! CLI Argument Parser Module
//!
//! Parses command line arguments for the verb query system.

use std::path::PathBuf;

/// Output format for query results
#[derive(Debug, Clone, Copy, Default)]
pub enum OutputFormat {
    #[default]
    Json,
    Text,
}

/// Parsed CLI arguments
#[derive(Debug)]
pub struct CliArgs {
    /// Verb to apply (e.g., "outline", "symbols")
    pub verb: String,
    /// Input file path
    pub file: PathBuf,
    /// Output format
    pub format: OutputFormat,
}

/// Parse command line arguments
pub fn parse_args() -> Result<CliArgs, String> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        return Err(format!(
            "Usage: {} <verb> <file>\n  verb: query verb (e.g., outline)\n  file: input file path",
            args.get(0).map(|s| s.as_str()).unwrap_or("emx-outline")
        ));
    }

    let verb = args[1].clone();
    let file = PathBuf::from(&args[2]);

    if !file.exists() {
        return Err(format!("File not found: {:?}", file));
    }

    Ok(CliArgs {
        verb,
        file,
        format: OutputFormat::default(),
    })
}
