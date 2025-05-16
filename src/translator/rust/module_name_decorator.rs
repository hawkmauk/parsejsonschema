use crate::util::{remove_generic_parameters, sanitize_field_name, to_snake_case};
use crate::model::Named;

pub struct ModuleNameDecorator<T: Named> {
    pub inner: T,
}

impl <T: Named> ModuleNameDecorator<T> {
    pub fn new(inner: T) -> ModuleNameDecorator<T> {
        ModuleNameDecorator { inner }
    }
    
    pub fn module_name(&self) -> String {
        let name = remove_generic_parameters(&self.name()).to_string();
        to_snake_case(
            &sanitize_field_name(&name)
        )
    }
    
    pub fn name(&self) -> String {
        self.inner.name().to_string()
    }
}

impl <T: Named> Named for ModuleNameDecorator<T> {
    /// Return the name of the element, which is the same as the name of the
    /// wrapped element.
    fn name(&self) -> &str {
        &self.inner.name()
    }
}

// Helper function to convert a string to snake_case
