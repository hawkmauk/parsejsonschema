use crate::model::{HasProperties, Named};
use super::{add_rust_header_with_builder, property};
use super::get_derive_string;

pub fn translate<T: Named + HasProperties>(s: &T) -> String {
    
    let mut code = String::new();
    code.push_str(get_derive_string().as_str());

    // Generate Rust struct representation
    let fields: String = s
        .properties()
        .iter()
        .map(|prop| {
            property::translate(prop)
        })
        .collect::<Vec<_>>()
        .join(",\n");
    
    let mut defaults = vec![];
    
    defaults.extend(
        s.properties()
            .iter()
            .filter_map(property::defaults) // Only keeps Some values
    );

    code.push_str(
        format!("pub struct {} {{\n{}\n}}\n{}", s.name(), fields, defaults.join(",\n")).as_ref()
    );
    add_rust_header_with_builder(code)
}