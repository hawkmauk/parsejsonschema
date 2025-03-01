use crate::directory::Directory;
use crate::model::{Ref, Named};
use crate::util::to_snake_case;
use super::super::ModuleNameDecorator;

pub fn translate(ref_datatype: &Ref) -> String {
    let dictionary = Directory::instance();
    let datatype: String;

    match dictionary.find(&ref_datatype.datatype) {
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