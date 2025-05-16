mod datatype;
mod r#enum;
mod interface;
mod class;
mod property;
mod module_name_decorator;
mod composition_decorator;
mod r#trait;

pub use composition_decorator::CompositionDecorator;
pub use module_name_decorator::ModuleNameDecorator;


use crate::{config::Config, model::{Class, DatatypeKind, Enum, Interface}, repository::entry::TraitEntry};
use super::Translator;

pub struct RustTranslator;

impl Translator<String> for RustTranslator {
    fn translate_class(kind: &Class) -> String {
        let config = Config::instance();
        if config.use_composition() {
            let decorator = CompositionDecorator::new(kind.clone());
            class::translate(&decorator)
        } else {
            class::translate(kind)
        }
    }
    fn translate_datatype(kind: &DatatypeKind) -> String {
        match kind {
            DatatypeKind::Array(a)   => datatype::array::translate(a),
            DatatypeKind::BaseFormat(b)    => datatype::base::translate(b),
            DatatypeKind::Ref(r)     => datatype::r#ref::translate(r),
            DatatypeKind::OneOf(o)   => datatype::one_of::translate(o ),
        }
    }
    
    fn translate_enum(kind: &Enum) -> String {
        r#enum::translate(kind)
    }
    
    fn translate_interface(kind: &Interface) -> String {
        interface::translate(kind)
    }

    fn translate_trait(kind: &TraitEntry) -> String {
        r#trait::translate(kind)
    }
}

pub fn translate_datatype(kind: &DatatypeKind) -> String {
    RustTranslator::translate_datatype(kind)
}


pub static DERIVE: &str = "#[derive(Debug, Clone, Serialize, Deserialize)]\n";