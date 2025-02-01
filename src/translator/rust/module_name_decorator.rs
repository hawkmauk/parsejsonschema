use crate::util::{sanitize_field_name, to_snake_case};
use crate::model::Named;

pub struct ModuleNameDecorator<T: Named> {
    inner: T,
}

impl <T: Named> ModuleNameDecorator<T> {
    pub fn new(inner: T) -> ModuleNameDecorator<T> {
        ModuleNameDecorator { inner }
    }
    pub fn module_name(&self) -> String {
        to_snake_case(
            &sanitize_field_name(&self.name())
        )
    }
}

impl <T: Named> Named for ModuleNameDecorator<T> {
    /// Return the name of the element, which is the same as the name of the
    /// wrapped element.
    fn name(&self) -> &str {
        &self.inner.name()
    }
}