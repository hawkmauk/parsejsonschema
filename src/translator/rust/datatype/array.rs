use crate::model::Array;
use super::super::translate_datatype;

pub fn translate(array: &Array) -> String {
    // If `array.datatype` is itself a `SchemaKind`, we pass a reference:
    format!("Vec<{}>", translate_datatype(&array.datatype))
}