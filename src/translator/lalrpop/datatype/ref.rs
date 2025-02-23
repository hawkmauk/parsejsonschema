use crate::directory::Directory;
use crate::model::{Ref, Named};

pub fn translate(ref_datatype: &Ref) -> String {
    let dictionary = Directory::instance();
    match dictionary.find(&ref_datatype.datatype) {
        Ok(element) => {
            format!("{}", element.name())
        },
        Err(_)      => ref_datatype.datatype.to_string(),
    }
}