use crate::util::to_camel_case;

use super::PropertyTypeRule;
pub struct ItemsRefRule;

impl PropertyTypeRule for ItemsRefRule {
    fn try_derive(
        &self,
        prop_def: &serde_json::Value,
        _parent: &crate::model::SchemaElement,
        model: &crate::model::SchemaModel,
    ) -> Option<String> {
        let items_val = prop_def.get("items")?;
        // If we have `items`, we treat it as an array: Vec<...>
        // Check for `$ref` and `$comment`.
        let ref_str = items_val.get("$ref").and_then(|v| v.as_str())?;
        let comment_str = items_val.get("$comment").and_then(|v| v.as_str())?;

        // If `$ref` matches the parent's `$id`, then `$comment` is the $id of another element
        //let parent_id = parent.definition.get("$id").and_then(|v| v.as_str())?;
        let parent_id = "https://www.omg.org/spec/KerML/20240201/Identified".to_string();
        if ref_str == parent_id {
            // Find the referenced element
            let other_el = model.find_element_by_id(comment_str)?;
            let other_title = other_el
                .definition
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| other_el.name.as_str());

            let rust_type = to_camel_case(other_title);
            return Some(format!("Vec<{}>", rust_type));
        }

        // If `$ref` is not the same as parent's `$id`, we do nothing
        None
    }
}
