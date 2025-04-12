use std::collections::HashSet;
use std::boxed::Box;
use crate::model::{Named, HasProperties, Property, DatatypeKind, BaseFormat};
use super::composition_decorator::CompositionDecorator;
use crate::cli::Args;

pub struct ReferenceDecorator {
    subject: CompositionDecorator,
    args: Args
}

impl ReferenceDecorator {
    pub fn new(subject: CompositionDecorator, args: Args) -> Self {
        ReferenceDecorator { subject, args }
    }
}

impl Named for ReferenceDecorator {
    fn name(&self) -> &str {
        self.subject.name()
    }
}

impl HasProperties for ReferenceDecorator {
    fn properties(&self) -> HashSet<Property> {
        let mut props = self.subject.properties();
        
        // Check if the identity property exists
        let identity_exists = props.iter().any(|p| p.name == self.args.identity);
        
        if !identity_exists {
            // Create a new UUID property
            let uuid_property = Property {
                original_name: self.args.identity.clone(),
                name: self.args.identity.clone(),
                datatype: Some(DatatypeKind::BaseFormat(Box::new(BaseFormat {
                    datatype: "String".to_string()
                }))),
                format: Some("uuid".to_string()),
                value: None
            };
            
            // Add the UUID property to the set
            props.insert(uuid_property);
        }
        
        props
    }
} 