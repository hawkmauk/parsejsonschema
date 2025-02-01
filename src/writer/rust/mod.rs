mod cargo;
pub use cargo::CargoWriter;
mod lib;
pub use lib::LibWriter;
mod model;
pub use model::ModelWriter;

use crate::util::add_header;

pub fn add_rust_header( str: String ) -> String {
    add_header( format!("use serde::{{Serialize, Deserialize}};\n\n{}", str) )
}