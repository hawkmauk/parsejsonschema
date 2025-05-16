use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(clap::ValueEnum, Clone, Debug)]
pub enum OutputFormat {
    Rust,
    Lalrpop
}
/// Command-line arguments structure
#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// Path to the JSON schema file (supports relative paths)
    #[arg(short, long, help = "Path to the input JSON schema file")]
    pub schema: PathBuf,

    /// Output path for the generated Rust file (supports relative paths)
    #[arg(short, long, default_value = "./temp", help = "Path for the output Rust files")]
    pub output: PathBuf,

    /// format of the output
    #[arg(short, long, help = "Format of the output", default_value = "rust", value_enum)]
    pub format: OutputFormat,

    #[arg(long, help = "Use composition for any_of properties", default_value = "false")]
    pub use_composition: bool,

    #[arg(long, help = "Use UUID references for properties that reference other schema objects", default_value = "false")]
    pub embed_references: bool,

    #[arg(long, help = "Identity property of the elements", default_value = "id")]
    pub identity: String,

    #[arg(long, help = "Name of the Identity trait to be created for references", default_value = "Identity")]
    pub identity_trait: String,

    #[arg(long, help = "Name of the ModelObject trait to be created", default_value = "ModelObject")]
    pub model_object: String
}

impl Cli {
    /// Parse the command-line arguments
    pub fn parse_args() -> Self {
        Cli::parse()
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
}
