use crate::model::Class;
use std::collections::HashSet;

mod class;
mod r#trait;

pub use class::ClassEntry;
pub use r#trait::TraitEntry;

pub trait Entry<I> {
    fn new(class: Option<Class>, implemented_by: HashSet<I>) -> Self;

    fn set_class(&mut self, class: Option<Class>);
    
    fn add_implementer(&mut self, implementer: I);
}