use std::fs;
use std::io::Write;
use std::path::Path;

use crate::rules::property_type::PropertyTypeDeriver;
use crate::model::{SchemaElement, SchemaModel};
use crate::util::{to_camel_case, sanitize_field_name};

/// A module responsible for writing out files that represent each element as a Rust struct.
pub struct ModelWriter {
    type_deriver: PropertyTypeDeriver,
}

impl ModelWriter {
    pub fn new() -> Self {
        Self {
            type_deriver: PropertyTypeDeriver::new(),
        }
    }

    pub fn write_model(&self, model: &SchemaModel, output_dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(output_dir)?;

        for element in &model.elements {
            let raw_title = element
                .definition
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or(&element.name);

            let struct_name = to_camel_case(raw_title);
            let code = self.generate_struct_code(&raw_title, &struct_name, element, model);
            let file_path = output_dir.join(format!("{}.rs", struct_name));
            let mut file = fs::File::create(&file_path)?;
            file.write_all(code.as_bytes())?;
        }

        Ok(())
    }

    fn generate_struct_code(
        &self,
        raw_title: &str,
        struct_name: &str,
        element: &SchemaElement,
        model: &SchemaModel,
    ) -> String {
        let mut code = String::new();
        code.push_str("// Auto-generated.\n\n");
        code.push_str(&format!("#[serde(rename=\"{}\")\n", raw_title ));
        code.push_str("#[derive(Debug, Default, Clone)]\n");
        code.push_str(&format!("pub struct {} {{\n", struct_name));

        if let Some(props) = element.definition.get("properties") {
            if let Some(props_obj) = props.as_object() {
                for (prop_name, prop_def) in props_obj {
                    let field_name = sanitize_field_name(prop_name);
                    let rust_type = self.type_deriver.derive(prop_def, element, model);
                    code.push_str(&format!("    pub {}: {},\n", field_name, rust_type));
                }
            }
        }

        code.push_str("}\n");
        code
    }
}