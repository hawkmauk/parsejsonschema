use serde_json::Value;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct BaseFormat {
    pub datatype: String,
}

impl BaseFormat {
    pub fn from_definition(definition: &Value) -> Result<Self, String> {
        // Map JSON schema types to Rust types
        let datatype = definition.as_str().unwrap().to_string();
        Ok(BaseFormat { datatype })
    }
}