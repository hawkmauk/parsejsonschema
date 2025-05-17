use crate::repository::{RepositoryManager, Repository};
use crate::config::Config;
use crate::model::{Class, Property, DatatypeKind, BaseFormat};
use crate::util::sanitize_field_name;
use std::collections::HashSet;

pub fn create_identity_trait() {

    let config = Config::instance();

    // Create a new UUID property
    let sanitized_identity = sanitize_field_name(config.identity());
    let uuid_property = Property {
        original_name: config.identity().to_string(),
        name: sanitized_identity.clone(),
        datatype: Some(DatatypeKind::BaseFormat(Box::new(BaseFormat {
            datatype: "String".to_string()
        }))),
        format: Some("uuid".to_string()),
        value: None
    };

    // we need to create a phantom property for the identity class
    let phantom_property = Property {
        original_name: "_marker".to_string(),
        name: "_marker".to_string(),
        datatype: Some(DatatypeKind::BaseFormat(Box::new(BaseFormat {
            datatype: "PhantomData<T>".to_string()
        }))),
        format: None,
        value: None
    };

    let mut generic_properties = HashSet::new();
    generic_properties.insert(uuid_property.clone());
    generic_properties.insert(phantom_property.clone());

    // create a new generic class
    let config = Config::instance();
    let generic_class_name: String;
    if config.with_builder() {
        generic_class_name = format!("{}<T: Default>", config.identity_trait());
    } else {
        generic_class_name = format!("{}", config.identity_trait());
    }
    let generic_class_id = format!("/ParseJsonSchema/{}", config.identity_trait() );

    let generic_class = Class {
        id: generic_class_id.clone(),
        name: generic_class_name.clone(),
        properties: generic_properties.clone()
    };

    let trait_repository = RepositoryManager::get_trait_repository();
    trait_repository.add(config.identity_trait().to_string(), Some(generic_class), HashSet::new());
}
