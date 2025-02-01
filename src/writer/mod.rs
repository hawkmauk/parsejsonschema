pub mod rust;
pub use rust::LibWriter;
pub use rust::CargoWriter;
pub use rust::ModelWriter;

use std::io::{Result, Write};
use std::path::Path;
use std::fs;

use crate::util::to_snake_case;

pub fn write_file(name: &str, extension: &str, output_dir: &Path, content: String ) -> Result<()> {
    // make the filename snake_case
    let file_name = to_snake_case(name);
    // Write out the file
    let file_path = output_dir.join(format!("{}.{}", file_name, extension));
    let mut file = fs::File::create(&file_path)?;
    file.write_all(content.as_bytes())
}