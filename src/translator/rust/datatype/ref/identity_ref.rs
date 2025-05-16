use crate::repository::{RepositoryManager, Repository};
use crate::model::{Named, Ref};
use crate::util::to_snake_case;
use crate::translator::rust::ModuleNameDecorator;
use crate::Config;

pub fn translate(ref_datatype: &Ref) -> String {
    let config = Config::instance();
    let class_repository = RepositoryManager::get_class_repository();

    let datatype: String;
    let identity_class_name: String;

    match class_repository.find(&ref_datatype.datatype) {
        Ok(element) => {
            let decorated_def = ModuleNameDecorator::new(element);
            identity_class_name = format!("{}{}", decorated_def.name(), config.identity_trait());
            
            let trait_repository = RepositoryManager::get_trait_repository();
            trait_repository.add_implementer(config.identity_trait(), decorated_def.inner.class.unwrap() );

            datatype = format!("crate::{}::{}", to_snake_case(config.identity_trait()), identity_class_name)
        },
        Err(_)      => {

            // enums without class options will fall through to here which is ok as they do not have an identity class
            if let Some(last_word) = ref_datatype.datatype.rsplit('/').next() {
                datatype = format!("crate::{}::{}", to_snake_case(last_word), last_word.to_string())
            } else {
                datatype = ref_datatype.datatype.to_string()
            }
        },
    }

    match ref_datatype.is_composite {
        true => datatype,
        false => format!("Box<{}>", datatype),
    }

}
