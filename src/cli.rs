use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};

/// Command-line arguments structure
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Path to the JSON schema file (supports relative paths)
    #[arg(short, long, help = "Path to the input JSON schema file")]
    pub schema: PathBuf,

    /// Output path for the generated Rust file (supports relative paths)
    #[arg(short, long, default_value = "generated_structs.rs", help = "Path for the output Rust file")]
    pub output: PathBuf,
}

impl Args {
    /// Parse the command-line arguments
    pub fn parse_args() -> Self {
        Args::parse()
    }

    /// Get the absolute path of the schema file
    pub fn schema_absolute(&self) -> PathBuf {
        self.schema.canonicalize().unwrap_or_else(|_| {
            panic!(
                "Failed to resolve the schema file path: {:?}",
                self.schema
            )
        })
    }

    /// Get the absolute path of the output file
    pub fn output_absolute(&self) -> PathBuf {
        self.output.canonicalize().unwrap_or_else(|_| {
            // If the output file doesn't exist, canonicalize its parent directory
            let parent = self.output.parent().unwrap_or_else(|| Path::new("."));
            parent
                .canonicalize()
                .unwrap_or_else(|_| panic!("Failed to resolve the output path: {:?}", self.output))
                .join(self.output.file_name().unwrap())
        })
    }

    /// Validate the schema file exists and is readable
    pub fn validate_schema(&self) {
        if !self.schema.exists() || !self.schema.is_file() {
            panic!(
                "The schema file does not exist or is not a file: {:?}",
                self.schema
            );
        }
        if let Err(e) = fs::read(&self.schema) {
            panic!(
                "Failed to read the schema file: {:?}. Error: {}",
                self.schema, e
            );
        }
    }

    /// Validate the output path is writable
    pub fn validate_output(&self) {
        let parent_dir = self.output.parent().unwrap_or_else(|| Path::new("."));
        if !parent_dir.exists() {
            panic!(
                "The output directory does not exist: {:?}",
                parent_dir
            );
        }
        if fs::write(&self.output, b"").is_err() {
            panic!(
                "Cannot write to the output file: {:?}",
                self.output
            );
        }
        // Clean up the empty file created for testing writability
        let _ = fs::remove_file(&self.output);
    }
}
