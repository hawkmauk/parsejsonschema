mod cargo;
use std::path::PathBuf;
use std::io::Result;
pub use cargo::CargoWriter;
mod lib;
pub use lib::LibWriter;
use regex::Regex;
pub use crate::model::Model;
use crate::model::{Class, Enum, Interface, Named};
use crate::repository::entry::TraitEntry;
use crate::repository::RepositoryManager;
use crate::translator::rust::ModuleNameDecorator;
use crate::translator::{Translator, RustTranslator};
use crate::util::add_header;
mod model_object;
use crate::writer::rust::model_object::ModelObjectWriter;
use crate::Config;
use super::Writer;

pub fn add_rust_header( str: String ) -> String {
    add_header( format!("use serde::{{Serialize, Deserialize}};\n\n{}", str) )
}

pub struct RustWriter{
    model: Model,
    output_dir: PathBuf
}

impl RustWriter {
    pub fn new( model: Model, output_dir: PathBuf ) -> RustWriter {
        RustWriter {
            model,
            output_dir
        }
    }

    fn translate_enum(&self, element: &Enum) -> String {
        RustTranslator::translate_enum(element)
    }

    fn translate_interface(&self, element: &Interface) -> String {
        RustTranslator::translate_interface(element)
    }

    fn translate_class(&self, element: &Class) -> String {
        RustTranslator::translate_class(element)
    }

    fn translate_trait(&self, element: &TraitEntry) -> String {
        RustTranslator::translate_trait(element)
    }

}

impl Writer for RustWriter {
    fn write(&self) -> Result<()> {

        let src_dir = self.output_dir.join("src");
        let config = Config::instance();

        let ext = "rs";

        // Write the enums to the output directory
        for element in &self.model.r#enums {
            // Write out the file
            RustWriter::write_file(&element.name, ext, src_dir.as_path(), RustTranslator::translate_enum(&element), false)
                .map_err(|_| format!("Failed to write {}", element.name))
                .ok();
        }
        // Write the interfaces to the output directory
        for element in &self.model.interfaces {
            // Write out the file
            RustWriter::write_file(&element.name, ext, src_dir.as_path(), RustTranslator::translate_interface(&element), false)
                .map_err(|_| format!("Failed to write {}", element.name))
                .ok();
        }
        // Write the classes to the output directory
        for element in &self.model.classes {
            // Write out the file
            RustWriter::write_file(&element.name, ext, src_dir.as_path(), self.translate_class(element), false)
                .map_err(|_| format!("Failed to write {}", element.name))
                .ok();
        }

        // Write the generic types to the output directory
        let repository = RepositoryManager::get_trait_repository();
        let generic_pattern = Regex::new(r"<.*>").unwrap();
        for element in repository.items.lock().unwrap().values() {
        // remove the generic type parameters from the class name
        let class_name = element.class.as_ref().map(|c| c.name()).unwrap_or("");
        let filename = generic_pattern.replace_all(class_name, "").to_string();
        // Write out the file
        RustWriter::write_file(&filename, ext, src_dir.as_path(), self.translate_trait(&element), false)
            .map_err(|_| format!("Failed to write {}", filename))
            .ok();
        }
        
        // Write the model object to the output directory
        let class_repository = RepositoryManager::get_class_repository();
        let model_enum = Enum {
            name: config.model_object().to_string(),
            values: class_repository.items.lock().unwrap().values().map(|item| item.name().to_string()).collect()
        };
        let decorated_model_enum = ModuleNameDecorator::new(model_enum);
        RustWriter::write_file(decorated_model_enum.module_name().as_str(), ext, src_dir.as_path(), ModelObjectWriter::write(decorated_model_enum.inner), false)
            .map_err(|_| format!("Failed to write model enum"))
            .ok();

        // Write the lib file to the output directory
        let lib_writer = LibWriter::new();
        RustWriter::write_file("lib", ext, src_dir.as_path(), lib_writer.to_string( &self.model ), false)
                .map_err(|_| format!("Failed to write lib.rs"))
                .ok();

        // Write the cargo.toml file to the output directory
        let cargo_writer = CargoWriter::new(self.model.name.as_str());
        RustWriter::write_file("Cargo", "toml", self.output_dir.as_path(), cargo_writer.to_string(), false)
                .map_err(|_| format!("Failed to write Cargo.toml"))
                .ok();

        Ok(())
    }
}