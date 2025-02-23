pub mod rust;
pub use rust::RustWriter;
pub mod lalrpop;
pub use lalrpop::LalrpopWriter;

use std::io::{Result, Write};
use std::path::Path;
use std::fs::{self, OpenOptions};

use crate::util::to_snake_case;

pub trait Writer {
    fn write(&self) -> Result<()>;
    
    fn write_file(
        name: &str,
        extension: &str,
        output_dir: &Path,
        content: String,
        append: bool
    ) -> Result<()> {
        // Ensure the output directory exists
        fs::create_dir_all(output_dir)?;
    
        // Convert filename to snake_case
        let file_name = to_snake_case(name);
    
        // Build the full file path
        let file_path = output_dir.join(format!("{}.{}", file_name, extension));
    
        // Open file with appropriate mode (append or overwrite)
        let mut file = OpenOptions::new()
            .create(true) // Create if it doesn't exist
            .write(true)  // Enable writing
            .append(append) // Append if `append` is true
            .truncate(!append) // Overwrite if `append` is false
            .open(&file_path)?;
    
        // Write content to file
        file.write_all(content.as_bytes())?;
    
        Ok(())
    }
}
