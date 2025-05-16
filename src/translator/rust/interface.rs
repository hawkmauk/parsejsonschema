use crate::repository::{RepositoryManager, Repository};
use crate::model::{Interface, Ref};
use crate::translator::rust::ModuleNameDecorator;
use crate::translator::rust::datatype::r#ref;
use crate::writer::rust::add_rust_header;
use super::DERIVE;

pub fn translate(t: &Interface) -> String {
    let class_repository = RepositoryManager::get_class_repository();

    let mut code = String::new();
    code.push_str(DERIVE);
    let implementations = t
        .implementations
        .iter()
        .map(|id| {
            let r#ref = Ref {
                datatype: id.to_string(),
                is_composite: false
            };
            let reference = r#ref::translate(&r#ref);

            let entry = ModuleNameDecorator::new(class_repository.find(id).unwrap());
            format!("   {}({})", entry.name(), reference)
        })
        .collect::<Vec<_>>()
        .join(",\n");
    code.push_str(
        format!("pub enum {} {{\n{}\n}}", t.name, implementations).as_ref()
    );
    add_rust_header(code)
}