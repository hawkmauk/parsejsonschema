use crate::model::{Class, Named};
use std::collections::HashSet;

use super::Entry;

#[derive(Debug, Clone)]
pub struct TraitEntry {
    pub class: Option<Class>,
    pub implemented_by: HashSet<Class>,
}

impl Named for TraitEntry {
    fn name(&self) -> &str {
        self.class.as_ref().map_or("", |c| c.name())
    }
}

impl Entry<Class> for TraitEntry {
    fn new(class: Option<Class>, implemented_by: HashSet<Class>) -> Self {
        Self { class, implemented_by }
    }

    fn set_class(&mut self, class: Option<Class>) {
        self.class = class;
    }
    
    fn add_implementer(&mut self, implementer: Class) {
        self.implemented_by.insert(implementer);
    }
}