use std::collections::HashSet;
use std::hash::{Hash, Hasher};

use serde_json::Value;
use super::Property;
use super::Named;
use super::has_properties::HasProperties;

/// Represents a single element from `$defs` in the schema
#[derive(Debug, Clone)]
pub struct Class {
    pub id: String,
    /// The name of the element (key in `$defs`)
    pub name: String,
    // The properties that the Element contains
    pub properties: HashSet<Property>,
}

impl Hash for Class {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl PartialEq for Class {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Class {}

impl Class {
    pub fn from_definition(id: &str, name: &str, definition: Value) -> Result<Self, String> {

        // Ensure the `properties` section is extracted
        let properties_section = definition
            .get("properties")
            .cloned()
            .ok_or_else(|| format!("The definition for '{}' does not contain a `properties` section.", name))?;

        let properties = Property::from_definition_array(properties_section)?;
        
        Ok(Class {
            id: id.to_string(),
            name: name.to_string(),
            properties,
        })
    }

}

impl HasProperties for Class {
    fn properties(&self) -> HashSet<Property> {
        self.properties.clone()
    }
}

impl Named for Class {
    fn name(&self) -> &str {
        &self.name
    }
}