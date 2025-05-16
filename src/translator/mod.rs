use crate::model::{Class, DatatypeKind, Enum, Interface};
use crate::repository::entry::TraitEntry;
pub mod rust;
pub use rust::RustTranslator;
pub mod lalrpop;

// 1) The Translator trait, generic over the output type.
pub trait Translator<T> {
    fn translate_class(kind: &Class) -> T;
    fn translate_enum(kind: &Enum) -> T;
    fn translate_interface(kind: &Interface) -> T;
    fn translate_datatype(kind: &DatatypeKind) -> T;
    fn translate_trait(kind: &TraitEntry) -> T;
}