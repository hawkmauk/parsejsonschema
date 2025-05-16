use crate::model::Enum;

pub struct ModelObjectWriter;

impl ModelObjectWriter {
    pub fn write(model_enum: Enum) -> String {
        let mut code = String::new();
        code.push_str("use super::*;\n");
        code.push_str(&format!("pub enum {} {{\n", model_enum.name));
        let items = model_enum.values.iter().map(|item| {
            format!("    {}({})", item, item)
        }).collect::<Vec<_>>().join(",\n");
        code.push_str(&items);
        code.push_str("}\n");
        code
    }
}
