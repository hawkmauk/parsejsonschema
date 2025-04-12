use std::collections::HashSet;
use std::boxed::Box;
use crate::model::{Named, HasProperties, Property, DatatypeKind, BaseFormat};
use super::composition_decorator::CompositionDecorator;
use crate::cli::Args;
use crate::util::sanitize_field_name;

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
        
        // Get the sanitized version of the identity name
        let sanitized_identity = sanitize_field_name(&self.args.identity);
        
        // Check if the identity property exists by checking both the original name and the transformed name
        let identity_exists = props.iter().any(|p| {
            p.original_name == self.args.identity || p.name == self.args.identity || p.name == sanitized_identity
        });
        
        if !identity_exists {
            // Create a new UUID property
            let uuid_property = Property {
                original_name: self.args.identity.clone(),
                name: sanitized_identity,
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