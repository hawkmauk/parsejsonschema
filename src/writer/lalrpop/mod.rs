use std::path::PathBuf;
use std::io::Result;
use crate::cli::Args;
pub use crate::model::Model;
mod tokens;
mod root;
use super::Writer;

pub struct LalrpopWriter{
    config: Args,
    model: Model,
    output_dir: PathBuf
}

impl LalrpopWriter {
    pub fn new( config: Args, model: Model, output_dir: PathBuf ) -> LalrpopWriter {
        LalrpopWriter {
            config,
            model,
            output_dir
        }
    }
}

impl Writer for LalrpopWriter {
    fn write(&self) -> Result<()> {

        let filename = "grammer";
        let ext = "txt";
        
        // Check if the file exists and delete if it does
        let file_path = self.output_dir.join(format!("{}.{}", filename, ext));
        if file_path.exists() {
            std::fs::remove_file(&file_path)?;
            println!("File deleted: {:?}", file_path);
        } else {
            println!("File does not exist: {:?}", file_path);
        }

        // Generate the content
        let mut rules = vec!["grammar;".to_string()];

        // Generate token definitions
        rules.push("// Tokens".to_string());
        tokens::add_tokens(&mut rules);
        rules.push("// Rules".to_string());
        root::add_rules(&mut rules);

        // Write the content to the file
        LalrpopWriter::write_file(
            &filename,
            ext,
            &self.output_dir, 
            rules.join("\n"),
            false)
    }
}