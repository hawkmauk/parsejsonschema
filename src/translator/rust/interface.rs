use crate::directory::Directory;
use crate::model::{Interface, Named};
use crate::translator::rust::ModuleNameDecorator;
use crate::writer::rust::add_rust_header;
use super::DERIVE;
pub fn translate(t: &Interface) -> String {
    let dictionary = Directory::instance();

    let mut code = String::new();
    code.push_str(DERIVE);
    let implementations = t
        .implementations
        .iter()
        .map(|id| {
            let entry = ModuleNameDecorator::new(dictionary.find(id).unwrap());
            format!("   {}(crate::{}::{})", entry.name(), entry.module_name(), entry.name())
        })
        .collect::<Vec<_>>()
        .join(",\n");
    code.push_str(
        format!("pub enum {} {{\n{}\n}}", t.name, implementations).as_ref()
    );
    add_rust_header(code)
}