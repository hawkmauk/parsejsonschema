use serde_json::Value;
use super::Named;
use crate::directory::Directory;

#[derive(Debug, Clone)]
pub struct Interface {
    /// The name of the element (key in `$defs`)
    pub name: String,
    pub implementations: Vec<String>,
}

impl Interface {
    pub fn from_definition(name: &str, mut definition: Value) -> Result<Self, String> {

        let directory = Directory::instance();
        let mut implementations = Vec::new();

        let id = definition.get("$id")
            .and_then(|v| v.as_str())
            .map(|id| id.to_string());
        
        // add the Implementation of this to the directory
        // if id.is_some() {
        //     let interface_id = id.as_ref().unwrap();
        //     directory.add_interface(interface_id.as_ref(), interface_id.to_string());
        //     implementations.push(interface_id.to_string());
        // }

        // Extract "anyOf" as an array of owned `Value`
        let any_of_array = definition
            .get_mut("anyOf")
            //.and_then(|v| Some(v.take()))
            .and_then(|v| v.as_array().cloned());

        if let Some(mut any_of_array) = any_of_array {
            let mut remaining_items = Vec::new();

            for item in any_of_array.drain(..) {
                if let Some(ref_value) = item.get("$ref").and_then(Value::as_str) {
                    if let Some(comment) = item.get("$comment").and_then(Value::as_str) {
                        if id.is_some() {
                            let interface_id = id.as_ref().unwrap();
                            directory.add_interface(comment, interface_id.to_string());
                            implementations.push(comment.to_string());
                        }
                    } else {
                        if id.is_some() {
                            let interface_id = id.as_ref().unwrap();
                            directory.add_interface(ref_value, interface_id.to_string());
                            implementations.push(ref_value.to_string());
                        }
                    }
                } else {
                    remaining_items.push(item);
                }
            }

            // Reinsert or remove the "anyOf" array
            if remaining_items.is_empty() {
                definition.as_object_mut().unwrap().remove("anyOf");
            } else {
                definition["anyOf"] = Value::Array(remaining_items);
            }
        }

        let interface_name = format!("{}Kind", name);
        Ok(Interface {
            name: interface_name,
            implementations
        })
    }
}

impl Named for Interface {
    fn name(&self) -> &str {
        &self.name
    }
}