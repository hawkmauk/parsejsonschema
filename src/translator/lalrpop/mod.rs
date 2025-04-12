use crate::model::{DatatypeKind, Enum, Class, Interface};
use super::Translator;
mod r#enum;
mod class;
mod datatype;
mod interface;
mod property;
use crate::cli::Args;

pub struct LalrpopTranslator;

impl Translator<String> for LalrpopTranslator {

    fn translate_class(kind: &Class, args: &Args) -> String {
        class::translate(kind)
    }
    fn translate_datatype(kind: &DatatypeKind) -> String {
        match kind {
            DatatypeKind::Array(a)   => datatype::array::translate(a),
            DatatypeKind::BaseFormat(b)    => datatype::base::translate(b),
            DatatypeKind::Ref(r)     => datatype::r#ref::translate(r),
            DatatypeKind::OneOf(o)   => datatype::one_of::translate(o),
        }
    }

    fn translate_enum(kind: &Enum) -> String {
        r#enum::translate(kind)
    }
    
    fn translate_interface(kind: &Interface) -> String {
        interface::translate(kind)
    }

}

pub fn translate_datatype(kind: &DatatypeKind) -> String {
    LalrpopTranslator::translate_datatype(kind)
}