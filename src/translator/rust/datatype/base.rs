use crate::model::BaseFormat;

pub fn translate(base_format: &BaseFormat) -> String {
    // In this example, the type name is just a string in `base_format.datatype`
    match base_format.datatype.as_str() {
        "string" => "String".to_string(),
        "integer" => "i32".to_string(),
        "number" => "f64".to_string(),
        "boolean" => "bool".to_string(),
        other => other.to_string()
    }
}