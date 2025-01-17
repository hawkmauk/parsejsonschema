use serde_json::Value;
use crate::model::{SchemaElement, SchemaModel};

use super::{PropertyTypeDeriver, PropertyTypeRule};
pub struct OneOfRule {
    deriver: PropertyTypeDeriver
}

impl OneOfRule {
    pub fn new(deriver: PropertyTypeDeriver) -> Self {
        Self { deriver }
    }
}

impl PropertyTypeRule for OneOfRule {
    fn try_derive(
        &self,
        prop_def: &Value,
        parent: &SchemaElement,
        model: &SchemaModel,
    ) -> Option<String> {
        // Only apply if `oneOf` is present.
        if prop_def.get("oneOf").is_some() {
            // 1) Clone the definition so we can remove `oneOf` without mutating the original.
            let mut def_clone = prop_def.clone();

            // 2) Remove "oneOf" from the clone so the sub-deriver doesn't see it.
            if let Some(obj) = def_clone.as_object_mut() {
                obj.remove("oneOf");
            }

            // 3) Derive the base type ignoring `oneOf`.
            let base_type = self.deriver.derive(&def_clone, parent, model);

            // 4) Wrap in Option<...>
            Some(format!("Option<{}>", base_type))
        } else {
            None
        }
    }
}
