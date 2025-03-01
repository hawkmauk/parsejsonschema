use std::collections::HashSet;
use std::hash::{Hash, Hasher};

use crate::util::sanitize_field_name;
use super::datatype;
use super::DatatypeKind;
use serde_json::Value;
pub use super::Named;


#[derive(Debug, Clone)]
pub struct Property {
    pub original_name: String,
    pub name: String,
    pub datatype: Option<DatatypeKind>,
    pub format: Option<String>,
    pub value: Option<String>
}

// Implement PartialEq to compare only the `name` field
impl PartialEq for Property {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

// Implement Hash to hash only the `name` field
impl Hash for Property {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

// Eq is a marker trait that depends on PartialEq
impl Eq for Property {}

impl Property {
    pub fn from_definition(name: &str, definition: Value) -> Result<Property, String> {
        // Replace invalid characters for Rust naming
        let sanitized_name = sanitize_field_name(name);

        let datatype = datatype::from_definition(&definition).ok();

        let format = definition.get("format").and_then(Value::as_str).map(String::from);

        let value = definition.get("const").and_then(Value::as_str).map(String::from);

        Ok(Self {
            original_name: name.to_string(),
            name: sanitized_name,
            datatype,
            format,
            value
        })
    }

    pub fn from_definition_array(properties: Value) -> Result<HashSet<Property>, String> {
        // Expect `properties` to be an object directly
        let defs = properties
            .as_object()
            .ok_or_else(|| "The provided value is not a valid `properties` object.".to_string())?;

        // Map each property definition to a `Property` wrapped in a Box
        let schema_properties = defs
            .iter()
            .map(|(name, def)| Property::from_definition(name, def.clone()))
            .collect::<Result<HashSet<_>, _>>()?;

        Ok(schema_properties)
    }
}


impl Named for Property {
    fn name(&self) -> &str {
        &self.name
    }
}