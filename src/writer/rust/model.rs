use std::fs;
use std::path::Path;

use crate::{model::Model, translator::{RustTranslator, Translator}};
use super::super::write_file;

/// A module responsible for writing out files that represent each element as a Rust struct or enum.
pub struct ModelWriter;

impl ModelWriter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn write(&self, model: &Model, output_dir: &Path) -> std::io::Result<()> {

        fs::create_dir_all(output_dir)?;

        // Write out each enum
        for element in &model.r#enums {
            // Write out the file
            write_file(&element.name, "rs", output_dir, RustTranslator::translate_enum(element))
                .map_err(|_| format!("Failed to write {}", element.name))
                .ok();
        }
        // Write out each trait
        for element in &model.interfaces {
            // Write out the file
            write_file(&element.name, "rs", output_dir, RustTranslator::translate_interface(element))
                .map_err(|_| format!("Failed to write {}", element.name))
                .ok();
            }
        // Write out each trait
        for element in &model.classes {
            // Write out the file
            write_file(&element.name,"rs", output_dir, RustTranslator::translate_class(element))
                .map_err(|_| format!("Failed to write {}", element.name))
                .ok();        }

        Ok(())
    }
}

