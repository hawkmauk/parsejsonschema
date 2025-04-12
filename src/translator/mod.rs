use crate::model::{Class, Enum, Interface, DatatypeKind};
pub mod rust;
pub use rust::RustTranslator;
pub mod lalrpop;
use crate::cli::Args;

// 1) The Translator trait, generic over the output type.
pub trait Translator<T> {
    fn translate_class(kind: &Class, args: &Args) -> T;
    fn translate_enum(kind: &Enum) -> T;
    fn translate_interface(kind: &Interface) -> T;
    fn translate_datatype(kind: &DatatypeKind) -> T;
}