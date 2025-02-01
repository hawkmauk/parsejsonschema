mod array;
pub use array::Array;
mod one_of;
pub use one_of::OneOf;
mod base;
pub use base::BaseFormat;
mod r#ref;
pub use r#ref::Ref;
use serde_json::Value;

use super::DatatypeKind;

pub fn from_definition(definition: &Value) -> Result<DatatypeKind, String> {
    if let Some(one_of_array) = definition.get("oneOf").and_then(Value::as_array) {
        OneOf::from_definition(one_of_array)
            .map(|option| DatatypeKind::OneOf(Box::new(option)))
    } else if let Some(type_value) = definition.get("type") {
        if type_value == "array" {
            Array::from_definition(definition.get("items").unwrap())
            .map(|array| DatatypeKind::Array(Box::new(array)))
        }else {
            BaseFormat::from_definition(type_value)
            .map(|builtin| DatatypeKind::BaseFormat(Box::new(builtin)))
        }
    } else if let Some(_struct_def) = definition.get("$comment") {
        Ref::from_definition(definition)
            .map(|r#struct| DatatypeKind::Ref(Box::new( r#struct )))
    // Fallback to using the $ref property if a comment is not available
    } else if let Some(_struct_def) = definition.get("$ref") {
        Ref::from_definition(definition)
            .map(|r#struct| DatatypeKind::Ref(Box::new( r#struct )))
    } else {
        Err("Failed to parse datatype definition.".to_string())
    }
}
