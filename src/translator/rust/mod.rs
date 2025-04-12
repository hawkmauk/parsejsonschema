mod datatype;
mod r#enum;
mod interface;
mod class;
mod property;
mod module_name_decorator;
mod composition_decorator;
mod reference_decorator;

pub use composition_decorator::CompositionDecorator;
pub use module_name_decorator::ModuleNameDecorator;
pub use reference_decorator::ReferenceDecorator;
use crate::model::{DatatypeKind, Enum, Class, Interface};
use super::Translator;
use crate::cli::Args;

pub struct RustTranslator;

impl Translator<String> for RustTranslator {
    fn translate_class(kind: &Class, args: &Args) -> String {
        if args.use_composition {
            let decorator = CompositionDecorator::new(kind.clone());
            if args.reference_with_uuid {
                let reference_decorator = ReferenceDecorator::new(decorator, args.clone());
                class::translate(&reference_decorator)
            } else {
                class::translate(&decorator)
            }
        } else {
            class::translate(kind)
        }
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
    RustTranslator::translate_datatype(kind)
}


pub static DERIVE: &str = "#[derive(Debug, Clone, Serialize, Deserialize)]\n";