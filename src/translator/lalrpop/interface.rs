use crate::directory::Directory;
use crate::model::{Interface, Named};
use crate::translator::rust::ModuleNameDecorator;
pub fn translate(t: &Interface) -> String {
    let dictionary = Directory::instance();

    let mut code = String::new();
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
        format!("abstract {} : {{\n{}\n}}", t.name, implementations).as_ref()
    );
    code
}