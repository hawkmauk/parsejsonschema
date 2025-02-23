use serde_json::Value;
use super::Named;

#[derive(Debug, Clone)]
pub struct Enum {
    /// The name of the element (key in `$defs`)
    pub id: String,
    pub name: String,
    pub values: Vec<String>
}

impl Enum {
    pub fn from_definition(id: &str, name: &str, definition: Value) -> Result<Self, String> {

        let values: Vec<String> = definition
            .get("enum")
            .and_then(|v| v.as_array())
            .map(|v| v.iter().map(|v| v.as_str().unwrap().to_string()).collect())
            .unwrap();

        Ok(Enum {
            id: id.to_string(),
            name: name.to_string(),
            values
        })
    }
}

impl Named for Enum {
    fn name(&self) -> &str {
        &self.name
    }
}