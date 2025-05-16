use crate::model::{Model, Named};
use crate::repository::RepositoryManager;
use crate::translator::rust::ModuleNameDecorator;
use crate::util::{remove_generic_parameters, to_snake_case};
use crate::Config;

pub struct LibWriter;

impl LibWriter {
    pub fn new() -> Self {
        Self {}
    }
    pub fn to_string(&self, schema: &Model) -> String {
        let mut content = String::new();
        let config = Config::instance();
        content.push_str("extern crate serde;\n");
        content.push_str("extern crate serde_json;\n");
        content.push_str("extern crate uuid;\n");
        content.push_str("extern crate chrono;\n");
        content.push_str(&format!("mod {};\n", to_snake_case(config.model_object())));
        content.push_str(&format!("pub use {}::*;\n", to_snake_case(config.model_object())));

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

        // add traits
        let repository = RepositoryManager::get_trait_repository();

        repository.items.lock().unwrap().iter().for_each(|r#trait| {
            if let Some(class) = &r#trait.1.class {
                let decorated_def = ModuleNameDecorator::new(class.clone());
                content.push_str(&format!(
                    "mod {};\npub use {}::{};\n",
                    decorated_def.module_name(),
                    decorated_def.module_name(),
                    remove_generic_parameters(&decorated_def.name())));
            }
        });

        content
    }
}
