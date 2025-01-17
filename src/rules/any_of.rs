use serde_json::Value;
use crate::model::SchemaModel;
use crate::element_transformer::ElementRule;

pub struct AnyOfRule;

impl AnyOfRule {
    pub fn new() -> Self {
        Self
    }
}

impl ElementRule for AnyOfRule {
    fn apply(&self, model: &mut SchemaModel) {
        for element in &mut model.elements {
            // We'll keep track of the properties we want to move up, if found.
            let mut object_props_to_move: Option<Value> = None;
            // And also track whether `anyOf` is now empty.
            let mut any_of_is_empty = false;

            // First, grab a mutable reference to "anyOf" *once* in a narrow scope.
            if let Some(any_of_value) = element.definition.get_mut("anyOf") {
                // This block confines our borrow of `any_of_value`.
                {
                    if let Some(any_of_array) = any_of_value.as_array_mut() {
                        // Find the "object" entry
                        if let Some(pos) = any_of_array.iter().position(|item| {
                            item.get("type")
                                .and_then(|t| t.as_str())
                                == Some("object")
                        }) {
                            // Remove it from the array
                            let object_entry = any_of_array.remove(pos);

                            // Extract its "properties", if any
                            if let Some(props) = object_entry.get("properties") {
                                object_props_to_move = Some(props.clone());
                            }
                        }

                        // Check if `anyOf` is now empty
                        any_of_is_empty = any_of_array.is_empty();
                    }
                }

                // <-- Borrow of `any_of_value` / `any_of_array` ends here

                // Now we can safely mutate the parent object again:
                if any_of_is_empty {
                    // Remove `anyOf` entirely from the parent definition
                    if let Some(obj) = element.definition.as_object_mut() {
                        obj.remove("anyOf");
                    }
                }
            }

            // If we found properties to move up, set them in the parent
            if let Some(props) = object_props_to_move {
                element.definition["properties"] = props;
            }
        }
    }
}
