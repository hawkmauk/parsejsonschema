pub struct ConstantRule;
use super::PropertyTypeRule;

impl PropertyTypeRule for ConstantRule {
    fn try_derive(
        &self,
        prop_def: &serde_json::Value,
        _parent: &crate::model::SchemaElement,
        _model: &crate::model::SchemaModel,
    ) -> Option<String> {
        if prop_def.get("const").is_some() {
            // For example, we'll say it's a string. 
            // But in reality you might want to check the "type" or deduce something else.
            Some("String".to_string())
        } else {
            None
        }
    }
}
