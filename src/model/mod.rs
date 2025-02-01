use serde_json::Value;
mod r#enum;
pub use r#enum::Enum;
mod class;
pub use class::Class;
mod interface;
pub use interface::Interface;
mod property;
pub use property::Property;
pub mod datatype;
pub use datatype::{Array, BaseFormat, OneOf, Ref};
mod named;
pub use named::Named;
use crate::directory::Directory;


#[derive(Debug, Clone)]
pub enum DatatypeKind {
    Array(Box<Array>),
    BaseFormat(Box<BaseFormat>),
    Ref(Box<Ref>),
    OneOf(Box<OneOf>),
}

#[derive(Debug)]
pub struct Model {
    /// The name of the element (key in `$defs`)
    pub name: String,
    pub id: String,
    pub interfaces: Vec<Interface>,
    pub classes: Vec<Class>,
    pub r#enums: Vec<Enum>,
}

impl Model {
    /// Create a `SchemaModel` from its definition
    pub fn from_definition(id: &str, name: &str, definition: Value) -> Result<Self, String> {
        // Extract `$defs` if available
        let defs = definition
            .get("$defs")
            .and_then(|v| v.as_object())
            .ok_or_else(|| format!("Missing or invalid `$defs` section in '{}'", name))?;

        let mut r#enums: Vec<Enum> = Vec::new();
        let mut interfaces: Vec<Interface> = Vec::new();
        let mut classes: Vec<Class> = Vec::new();

        // Iterate through the definitions in `$defs`
        for (key, value) in defs {
            // add the definition to the dictionary
            let directory = Directory::instance();
            if let Some(id) = value.get("$id").and_then(|v| v.as_str()) {
                directory.add(id.to_string(), key.to_string(), Vec::new());
            }

            // parse the element
            if value.get("enum").is_some() {
                // If the element has an `enum` field, add it to the `enums` vector
                match Enum::from_definition(key, value.clone()) {
                    Ok(r#enum) => r#enums.push(r#enum),
                    Err(e) => return Err(format!("Error processing enum '{}': {}", key, e)),
                }
            } else if value.get("anyOf").is_some() {
                // Add it as a class initially
                let any_of_array = value
                    .get("anyOf")
                    .ok_or_else(|| format!("Missing 'anyOf' for '{}'", key))? // Step 1
                    .as_array()
                    .ok_or_else(|| format!("'anyOf' is not an array for '{}'", key))?; // Step 2

                let first_item = any_of_array
                    .get(0)
                    .ok_or_else(|| format!("'anyOf' array is empty for '{}'", key))? // Step 3
                    .clone();

                match Class::from_definition(key, first_item) {
                    Ok(class) => classes.push(class),
                    Err(e) => return Err(format!("Error processing interface '{}': {}", key, e)),
                }

                // If the element has an `anyOf` field, add it to the `interfaces` vector
                match Interface::from_definition(key, value.clone()) {
                    Ok(interface) => {
                        directory.add_interface(value.get("$id").unwrap().as_str().unwrap(), interface.name.to_string());
                        interfaces.push(interface);
                    },
                    Err(e) => return Err(format!("Error processing interface '{}': {}", key, e)),
                }
            } else {
                // Otherwise, add it to the `classes` vector
                match Class::from_definition(key, value.clone()) {
                    Ok(class) => classes.push(class),
                    Err(e) => return Err(format!("Error processing class '{}': {}", key, e)),
                }
            }
        }

        Ok(Model {
            name: name.to_string(),
            id: id.to_string(),
            interfaces,
            classes,
            r#enums,
        })
    }
}

impl Named for Model {
    fn name(&self) -> &str {
        &self.name
    }
}