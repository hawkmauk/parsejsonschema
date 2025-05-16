use crate::model::OneOf;
use super::super::translate_datatype;

pub fn translate(one_of: &OneOf) -> String {
    format!("[ {} | NULL ]", translate_datatype(&one_of.datatype))
}