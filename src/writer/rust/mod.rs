mod cargo;
use std::path::PathBuf;
use std::io::Result;
pub use cargo::CargoWriter;
mod lib;
pub use lib::LibWriter;
use crate::cli::Args;
pub use crate::model::Model;
use crate::model::Class;

use crate::translator::{Translator, RustTranslator};
use crate::util::add_header;

use super::Writer;

pub fn add_rust_header( str: String ) -> String {
    add_header( format!("use serde::{{Serialize, Deserialize}};\n\n{}", str) )
}

pub struct RustWriter{
    config: Args,
    model: Model,
    output_dir: PathBuf
}

impl RustWriter {
    pub fn new( config: Args, model: Model, output_dir: PathBuf ) -> RustWriter {
        RustWriter {
            config,
            model,
            output_dir
        }
    }

    fn translate_class(&self, element: &Class) -> String {
        RustTranslator::translate_class(element, &self.config)
    }
}

impl Writer for RustWriter {
    fn write(&self) -> Result<()> {

        let src_dir = self.output_dir.join("src");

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