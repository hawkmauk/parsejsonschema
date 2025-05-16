use crate::repository::{RepositoryManager, Repository};
use crate::model::{Ref, Named};
use crate::util::to_snake_case;
use crate::translator::rust::ModuleNameDecorator;

pub fn translate(ref_datatype: &Ref) -> String {
    let class_repository = RepositoryManager::get_class_repository();
    let datatype: String;

    match class_repository.find(&ref_datatype.datatype) {
        Ok(element) => {
            let decorated_def = ModuleNameDecorator::new(element);
            datatype = format!("crate::{}::{}", decorated_def.module_name(), decorated_def.name())
        },
        Err(_)      => {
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