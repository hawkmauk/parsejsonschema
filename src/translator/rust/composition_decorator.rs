use std::collections::HashSet;

use crate::config::Config;
use crate::repository::{RepositoryManager, Repository};
use crate::model::{BaseFormat, DatatypeKind, HasProperties, Named, Ref};
use crate::util::{sanitize_field_name, to_snake_case};

use super::Class;
use crate::model::Property;

pub struct CompositionDecorator {
    subject: Class
}

impl CompositionDecorator {
    pub fn new(subject: Class) -> CompositionDecorator {
        CompositionDecorator {
            subject
        }
    }
}

impl Named for CompositionDecorator {
    fn name(&self) -> &str {
        &self.subject.name
    }
}

impl HasProperties for CompositionDecorator { 
    /// Returns a composed set of properties, either the subject's own
    /// or a combination of subject + interface-based properties.
    fn properties(&self) -> HashSet<Property> {
        // Acquire a directory singleton (or however you do this).
        let class_repository = RepositoryManager::get_class_repository();

        // Attempt to find an entry for self.subject.id in the directory.
        match class_repository.find(&self.subject.id) {
            Ok(extends) => {
                if extends.implemented_by.is_empty() {
                    // If there are no interfaces, just return the subject's properties verbatim.
                    self.subject.properties.clone()
                } else {
                    // For each interface, we'll adjust the subject's properties
                    // by removing interface properties and adding a single
                    // "interface property" that composes them.
                    let mut new_props = self.subject.properties.clone();

                    for interface_id in &extends.implemented_by {
                        if interface_id == &self.subject.id {
                            return new_props
                        }
                        // For each interface ID, find its directory entry.
                        if let Ok(interface_entry) = class_repository.find(interface_id) {
                            let interface_class = interface_entry.class.unwrap();
                            let interface_props = interface_class.properties();

                            // Get the difference between our current set and the interface’s properties.
                            let difference: HashSet<_> = new_props
                                .difference(&interface_props)
                                .cloned()
                                .collect();
                            
                            // Now add a single "interface" property to represent the entire interface.
                            let interface_property = Property {
                                original_name: interface_class.name().to_string(),
                                name: to_snake_case(interface_class.name()),
                                datatype: Some(DatatypeKind::Ref(Box::new(Ref{
                                    datatype: interface_id.to_string(),
                                    is_composite: true
                                }))),
                                format: None,
                                value: Some(super::property::interface())
                            };

                            // Combine the difference with our new interface property.
                            let mut final_props = difference;
                            final_props.insert(interface_property);
                            
                            let config = Config::instance();
                            // Create a new UUID property
                            let sanitized_identity: String = sanitize_field_name(config.identity());

                            let uuid_property = Property {
                                original_name: config.identity().to_string(),
                                name: sanitized_identity,
                                datatype: Some(DatatypeKind::BaseFormat(Box::new(BaseFormat {
                                    datatype: "String".to_string()
                                }))),
                                format: Some("uuid".to_string()),
                                value: None
                            };

                            final_props.insert(uuid_property);

                            new_props = final_props;
                        }
                    }

                    new_props
                }
            }
            // If `find` returned an error or found nothing, just return the subject’s properties.
            Err(_) => self.subject.properties.clone(),
        }
    }
}