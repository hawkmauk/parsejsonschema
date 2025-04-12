use std::collections::HashSet;
use crate::model::{Named, HasProperties, Property};
use super::composition_decorator::CompositionDecorator;

pub struct ReferenceDecorator {
    subject: CompositionDecorator
}

impl ReferenceDecorator {
    pub fn new(subject: CompositionDecorator) -> Self {
        ReferenceDecorator { subject }
    }
}

impl Named for ReferenceDecorator {
    fn name(&self) -> &str {
        self.subject.name()
    }
}

impl HasProperties for ReferenceDecorator {
    fn properties(&self) -> HashSet<Property> {
        self.subject.properties()
    }
} 