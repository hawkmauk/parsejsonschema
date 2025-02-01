use serde_json::Value;
use std::fs;
use std::path::PathBuf;

/// Schema representation
#[derive(Debug)]
pub struct Schema {
    pub root: Value,
}

impl Schema {
    /// Load the schema from a file and parse it into a `Schema` object
    pub fn load_from_file(path: &PathBuf) -> Result<Self, String> {
        // Read the file content
        let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;

        // Parse the content as JSON
        let root: Value = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse JSON: {}", e))?;

        Ok(Schema { root })
    }
}
