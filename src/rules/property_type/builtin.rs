pub struct BuiltInTypeRule;
use super::PropertyTypeRule;

impl PropertyTypeRule for BuiltInTypeRule {
    fn try_derive(
        &self,
        prop_def: &serde_json::Value,
        _parent: &crate::model::SchemaElement,
        _model: &crate::model::SchemaModel,
    ) -> Option<String> {
        let t = prop_def.get("type").and_then(|v| v.as_str())?;
        match t {
            "string" => Some("String".to_string()),
            "number" => Some("f64".to_string()),
            "integer" => Some("i64".to_string()),
            "boolean" => Some("bool".to_string()),
            _ => None, // not handled here
        }
    }
}
