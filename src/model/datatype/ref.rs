use serde_json::Value;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Ref {
    pub datatype: String,
    pub is_composite: bool
}

impl Ref {
    pub fn from_definition(definition: &Value) -> Result<Self, String> {
        let mut datatype: String;
        if let Some(ref_value) = definition.get("$comment").and_then(Value::as_str) {
            return Ok(Self{
                datatype: ref_value.to_string(),
                is_composite: false
            })
        } else if let Some(ref_value) = definition.get("$ref").and_then(Value::as_str) {
            return Ok(Self{
                datatype: ref_value.to_string(),
                is_composite: false
            })
        } else {
            return Err("Failed to parse Ref datatype definition.".to_string())
        }
    }
}