use crate::model::SchemaModel;
use crate::element_transformer::ElementRule;
/// A Dummy transformation rule
pub struct DummyRule {
}

impl DummyRule {
    /// Create a new DummyRule
    pub fn new() -> Self {
        Self {}
    }
}

impl ElementRule for DummyRule {
    fn apply(&self, _model: &mut SchemaModel) {
        println!("Dummy rule applied");
    }
}