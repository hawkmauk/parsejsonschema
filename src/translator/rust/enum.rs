use crate::model::Enum;
use crate::util::to_pascal_case;
use super::{add_rust_header, DERIVE_STRING};

pub fn translate(e: &Enum) -> String {
    let mut code = String::new();

    // Add the enum header with the name
    code.push_str(DERIVE_STRING);
    code.push_str(&format!("pub enum {} {{\n", e.name));

    // Add each variant
    for value in &e.values {
        let variant_name = to_pascal_case(value);
        code.push_str(&format!("    #[serde(rename = \"{}\")]\n", value));
        code.push_str(&format!("    {},\n", variant_name));
    }

    // Close the enum definition
    code.push_str("}\n");

    add_rust_header(code)
}