use crate::model::Class;
use crate::model::Named;
use std::collections::HashSet;

use super::Entry;

#[derive(Debug, Clone)]
pub struct ClassEntry {
    pub class: Option<Class>,
    pub implemented_by: HashSet<String>,
}

impl Named for ClassEntry {
/// Returns the name of the class associated with the directory entry, if available.

    fn name(&self) -> &str {
        match &self.class {
            Some(class) => {
                &class.name()
            },
            None => ""
        }
    }
}

impl Entry<String> for ClassEntry {
    fn new(class: Option<Class>, implemented_by: HashSet<String>) -> Self {
        Self { class, implemented_by }
    }
    
    fn set_class(&mut self, class: Option<Class>) {
        self.class = class;
    }

    fn add_implementer(&mut self, implementer: String) {
        self.implemented_by.insert(implementer);
    }
}