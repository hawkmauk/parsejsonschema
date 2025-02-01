use crate::directory::Directory;
use crate::model::{Ref, Named};
use super::super::ModuleNameDecorator;

pub fn translate(ref_datatype: &Ref) -> String {
    let dictionary = Directory::instance();
    match dictionary.find(&ref_datatype.datatype) {
        Ok(element) => {
            let decorated_def = ModuleNameDecorator::new(element);
            format!("crate::{}::{}", decorated_def.module_name(), decorated_def.name())
        },
        Err(_)      => ref_datatype.datatype.to_string(),
    }
}