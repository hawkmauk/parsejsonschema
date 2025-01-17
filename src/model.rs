use serde_json::Value;

/// Represents a single element from `$defs` in the schema
#[derive(Debug)]
pub struct SchemaElement {
    /// The name of the element (key in `$defs`)
    pub name: String,
    /// The JSON representation of the element
    pub definition: Value,
}

/// Represents the schema model, containing all elements in `$defs`
#[derive(Debug)]
pub struct SchemaModel {
    /// A collection of elements in `$defs`
    pub elements: Vec<SchemaElement>,
}

impl SchemaModel {
    /// Create a `SchemaModel` from a JSON schema
    pub fn from_schema(schema: &Value) -> Result<Self, String> {
        // Get the `$defs` object
        let defs = schema.get("$defs").and_then(|v| v.as_object()).ok_or_else(|| {
            "The schema does not contain a valid `$defs` section.".to_string()
        })?;

        // Convert each entry in `$defs` to a `SchemaElement`
        let elements = defs
            .iter()
            .map(|(name, definition)| SchemaElement {
                name: name.clone(),
                definition: definition.clone(),
            })
            .collect();

        Ok(SchemaModel { elements })
    }

    /// Find a schema element by matching its `$id`.
    pub fn find_element_by_id(&self, id: &str) -> Option<&SchemaElement> {
        self.elements.iter().find(|el| {
            el.definition
                .get("$id")
                .and_then(|v| v.as_str())
                .map(|s| s == id)
                .unwrap_or(false)
        })
    }
}
