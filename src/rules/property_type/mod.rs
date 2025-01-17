mod uuid;
mod items;
mod builtin;
mod one_of;
mod constant;

pub use uuid::UuidRule;
pub use builtin::BuiltInTypeRule;
pub use items::ItemsRefRule;
pub use one_of::OneOfRule;
pub use constant::ConstantRule;

pub trait PropertyTypeRule {
    /// Attempt to derive a Rust type for the given property definition.
    /// Return `Some(type_name)` if this rule applies, otherwise `None`.
    fn try_derive(
        &self,
        prop_def: &serde_json::Value,
        parent: &crate::model::SchemaElement,
        model: &crate::model::SchemaModel,
    ) -> Option<String>;
}

pub struct PropertyTypeDeriver {
    /// The list of rules in the desired sequence
    rules: Vec<Box<dyn PropertyTypeRule>>,
}

impl PropertyTypeDeriver {
    /// Build a "base" deriver that excludes the `OneOfRule`.
    /// This is what we'll pass into `OneOfRule` as the sub-deriver,
    /// so we don't recursively call the same constructor.
    pub fn new_base() -> Self {
        Self {
            rules: vec![
                // You can choose what "base" means:
                Box::new(ItemsRefRule),
                Box::new(BuiltInTypeRule),
                // Possibly more rules, but NOT OneOfRule
            ],
        }
    }

    /// Build the "full" deriver that includes `OneOfRule`.
    /// Instead of calling itself, it calls `new_base()` to get the sub-deriver.
    pub fn new() -> Self {
        // Create the sub-deriver that excludes OneOfRule
        let one_of_deriver = Self::new_base();

        Self {
            rules: vec![
                Box::new(UuidRule),
                Box::new(ItemsRefRule),
                Box::new(BuiltInTypeRule),
                // Pass in the base deriver to OneOfRule
                Box::new(OneOfRule::new(one_of_deriver)),
                Box::new(ConstantRule),
            ],
        }
    }

    /// Derive a Rust type by iterating over the rules in order and returning
    /// the first non-None result. If all are None, default to `serde_json::Value`.
    pub fn derive(
        &self,
        prop_def: &serde_json::Value,
        parent: &crate::model::SchemaElement,
        model: &crate::model::SchemaModel,
    ) -> String {
        for rule in &self.rules {
            if let Some(rust_type) = rule.try_derive(prop_def, parent, model) {
                return rust_type;
            }
        }
        // Fallback
        "serde_json::Value".to_string()
    }
}
