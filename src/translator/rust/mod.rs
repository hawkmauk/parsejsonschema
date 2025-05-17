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


use crate::{config::Config, model::{Class, DatatypeKind, Enum, Interface}, repository::entry::TraitEntry, util::add_header};
use super::Translator;

pub struct RustTranslator;

impl Translator<String> for RustTranslator {
    fn translate_class(kind: &Class) -> String {
        let config = Config::instance();
        if config.with_composition() {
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

static DERIVE_STRING_WITH_BUILDER: &str = "#[derive(Debug, Clone, Serialize, Deserialize, Default, Builder)]\n#[builder(setter(into, strip_option), default)]\n";
static DERIVE_STRING: &str = "#[derive(Debug, Clone, Serialize, Deserialize)]\n";

pub fn get_derive_string() -> String {
    let config = Config::instance();
    let mut derive = String::new();
    if config.with_builder() {
        derive.push_str(DERIVE_STRING_WITH_BUILDER)
    } else {
        derive.push_str(DERIVE_STRING)
    }
    derive
}

static IMPORTS_WITH_BUILDER: &str = "use serde::{Serialize, Deserialize};\nuse derive_builder::Builder;\n\n";
static IMPORTS: &str = "use serde::{Serialize, Deserialize};\n\n";

pub fn add_rust_header_with_builder(str: String) -> String {
    let config = crate::config::Config::instance();
    let imports = if config.with_builder() {
        IMPORTS_WITH_BUILDER
    } else {
        IMPORTS
    };
    add_header(format!("{}{}", imports, str))
}

pub fn add_rust_header(str: String) -> String {
    add_header(format!("{}{}", IMPORTS, str))
}