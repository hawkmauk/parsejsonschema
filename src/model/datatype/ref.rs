use serde_json::Value;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Ref {
    pub datatype: String,
}

impl Ref {
    pub fn from_definition(definition: &Value) -> Result<Self, String> {
        if let Some(ref_value) = definition.get("$comment").and_then(Value::as_str) {
            return Ok(Self{
                datatype: ref_value.to_string()
            })
        } else if let Some(ref_value) = definition.get("$ref").and_then(Value::as_str) {
            return Ok(Self{
                datatype: ref_value.to_string()
            })
        } else {
            return Err("Failed to parse Ref datatype definition.".to_string())
        }
    }
}