use super::PropertyTypeRule;
pub struct UuidRule;

impl PropertyTypeRule for UuidRule {
    fn try_derive(
        &self,
        prop_def: &serde_json::Value,
        _parent: &crate::model::SchemaElement,
        _model: &crate::model::SchemaModel,
    ) -> Option<String> {
        let format_val = prop_def.get("format").and_then(|v| v.as_str());
        if format_val == Some("uuid") {
            Some("uuid::Uuid".to_string())
        } else {
            None
        }
    }
}
