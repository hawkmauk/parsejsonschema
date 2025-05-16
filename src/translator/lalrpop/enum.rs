use crate::model::Enum;

pub fn translate(e: &Enum) -> String {
    let values = e.values.iter()
    .map(|v| format!("\"{}\"", v))
    .collect::<Vec<String>>()
    .join(" | ");
    format!("enum {}: {};", e.name, values)
}