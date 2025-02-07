use crate::model::{Model, Named};
use crate::translator::rust::ModuleNameDecorator;

pub struct LibWriter;

impl LibWriter {
    pub fn new() -> Self {
        Self {}
    }
    pub fn to_string(&self, schema: &Model) -> String {
        let mut content = String::new();
        content.push_str("extern crate serde;\n");
        content.push_str("extern crate serde_json;\n");
        content.push_str("extern crate uuid;\n");
        content.push_str("extern crate chrono;\n");

        // add enums
        schema.enums.iter().for_each(|def| {
            let decorated_def = ModuleNameDecorator::new(def.clone());
            content.push_str(&format!(
                "mod {};\npub use {}::{};\n",
                decorated_def.module_name(),
                decorated_def.module_name(),
                decorated_def.name()));
        });

        // add classes
        schema.classes.iter().for_each(|def| {
            let decorated_def = ModuleNameDecorator::new(def.clone());
            content.push_str(&format!(
                "mod {};\npub use {}::{};\n",
                decorated_def.module_name(),
                decorated_def.module_name(),
                decorated_def.name()));
        });

        // add interfaces
        schema.interfaces.iter().for_each(|def| {
            let decorated_def = ModuleNameDecorator::new(def.clone());
            content.push_str(&format!(
                "mod {};\npub use {}::{};\n",
                decorated_def.module_name(),
                decorated_def.module_name(),
                decorated_def.name()));
        });

        content
    }
}
