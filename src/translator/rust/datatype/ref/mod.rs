use crate::config::Config;
use crate::model::Ref;
mod embeded_ref;
mod identity_ref;

pub fn translate(ref_datatype: &Ref) -> String {
    let config = Config::instance();
    match config.embed_references() {
        true => embeded_ref::translate(ref_datatype),
        false => identity_ref::translate(ref_datatype),
    }

}