use serde_json::Value;
use super::Property;
use super::Named;

/// Represents a single element from `$defs` in the schema
#[derive(Debug, Clone)]
pub struct Class {
    /// The name of the element (key in `$defs`)
    pub name: String,
    // The properties that the Element contains
    pub properties: Vec<Property>,
}

impl Class {
    pub fn from_definition(name: &str, definition: Value) -> Result<Self, String> {

        // Ensure the `properties` section is extracted
        let properties_section = definition
            .get("properties")
            .cloned()
            .ok_or_else(|| format!("The definition for '{}' does not contain a `properties` section.", name))?;

        let properties = Property::from_definition_array(properties_section)?;

        Ok(Class {
            name: name.to_string(),
            properties,
        })
    }

}

impl Named for Class {
    fn name(&self) -> &str {
        &self.name
    }
}