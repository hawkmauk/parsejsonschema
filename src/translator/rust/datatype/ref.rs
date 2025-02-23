use crate::directory::Directory;
use crate::model::{Ref, Named};
use crate::util::to_snake_case;
use super::super::ModuleNameDecorator;

pub fn translate(ref_datatype: &Ref) -> String {
    let dictionary = Directory::instance();
    match dictionary.find(&ref_datatype.datatype) {
        Ok(element) => {
            let decorated_def = ModuleNameDecorator::new(element);
            format!("crate::{}::{}", decorated_def.module_name(), decorated_def.name())
        },
        Err(_)      => {
            if let Some(last_word) = ref_datatype.datatype.rsplit('/').next() {
                format!("crate::{}::{}", to_snake_case(last_word), last_word.to_string())
            } else {
                ref_datatype.datatype.to_string()
            }
        },
    }
}