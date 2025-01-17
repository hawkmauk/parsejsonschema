use crate::model::SchemaModel;

/// Trait for a transformation rule
pub trait ElementRule {
    /// Apply the transformation rule to the model
    fn apply(&self, model: &mut SchemaModel);
}

/// Transformer responsible for applying transformation rules
pub struct ElementTransformer {
    /// A collection of transformation rules
    rules: Vec<Box<dyn ElementRule>>,
}

impl ElementTransformer {
    /// Create a new Transformer
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Add a transformation rule
    pub fn add_rule(&mut self, rule: Box<dyn ElementRule>) {
        self.rules.push(rule);
    }

    /// Run all transformation rules on the model
    pub fn apply_rules(&self, model: &mut SchemaModel) {
        for rule in &self.rules {
            rule.apply(model);
        }
    }
}
