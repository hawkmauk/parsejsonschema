use crate::model::Array;
use super::super::translate_datatype;

pub fn translate(array: &Array) -> String {
    format!("Vec<{}>", translate_datatype(&array.datatype))
}