use crate::model::Class;
use super::property;

pub fn translate(s: &Class) -> String {
    
    let mut code = String::new();
    // Generate Rust struct representation
    let fields: String = s
        .properties
        .iter()
        .map(|prop| {
            property::translate(prop)
        })
        .collect::<Vec<_>>()
        .join(",\n");

    code.push_str(
        format!("{} {{\n{}\n}}", s.name, fields).as_ref()
    );
    code
}