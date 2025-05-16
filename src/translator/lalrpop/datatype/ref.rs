use crate::repository::{RepositoryManager, Repository};
use crate::model::Named;
use crate::model::Ref;

pub fn translate(ref_datatype: &Ref) -> String {
    let class_repository = RepositoryManager::get_class_repository();
    match class_repository.find(&ref_datatype.datatype) {
        Ok(element) => {
            format!("{}", element.name())
        },
        Err(_)      => ref_datatype.datatype.to_string(),
    }
}