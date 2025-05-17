use std::sync::OnceLock;
use std::path::{Path, PathBuf};
use crate::cli::{Cli, OutputFormat};

/// A singleton that provides access to the application configuration
#[derive(Debug)]
pub struct Config {
    args: Cli,
}

static INSTANCE: OnceLock<Config> = OnceLock::new();

impl Config {
    /// Get the singleton instance of the configuration
    pub fn instance() -> &'static Config {
        INSTANCE.get().expect("Config not initialized. Call Config::init() before accessing the configuration.")
    }

    pub fn format(&self) -> OutputFormat {
        self.args.format.clone()
    }
    
    /// Initialize the configuration with the provided arguments
    pub fn init(args: Cli) {
        INSTANCE.set(Config { args }).expect("Config already initialized");
    }

    /// Check if composition is enabled
    pub fn with_composition(&self) -> bool {
        self.args.with_composition
    }

    /// Returns whether builder pattern should be generated
    pub fn with_builder(&self) -> bool {
        self.args.with_builder
    }

    /// Check if UUID references are enabled
    pub fn embed_references(&self) -> bool {
        self.args.embed_references
    }

    /// Get the identity property name
    pub fn identity(&self) -> &str {
        &self.args.identity
    }

    /// Get the identity trait name
    pub fn identity_trait(&self) -> &str {
        &self.args.identity_trait
    }

    /// Get the model object trait name
    pub fn model_object(&self) -> &str {
        &self.args.model_object
    }

    /// Get the absolute path of the schema file
    pub fn schema_absolute(&self) -> PathBuf {
        self.args.schema.canonicalize().unwrap_or_else(|_| {
            panic!(
                "Failed to resolve the schema file path: {:?}",
                self.args.schema
            )
        })
    }

    /// Get the absolute path of the output file
    pub fn output_absolute(&self) -> PathBuf {
        self.args.output.canonicalize().unwrap_or_else(|_| {
            // If the output file doesn't exist, canonicalize its parent directory
            let parent = self.args.output.parent().unwrap_or_else(|| Path::new("."));
            parent
                .canonicalize()
                .unwrap_or_else(|_| panic!("Failed to resolve the output path: {:?}", self.args.output))
                .join(self.args.output.file_name().unwrap())
        })
    }
} 