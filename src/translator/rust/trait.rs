use crate::{repository::entry::TraitEntry, Config};
use super::class;
use crate::model::Named;

pub fn translate(s: &TraitEntry) -> String {
    
    let mut code = "pub use super::*;\n".to_string();
    code.push_str("use std::marker::PhantomData;\n");
    code.push_str(&class::translate(s.class.as_ref().unwrap()));
    let config = Config::instance();
    // now add to the code the alias
    s.implemented_by.iter().for_each(|c| {
        let signature = format!("{}<{}>", config.identity_trait(), c.name());
        code.push_str(&format!("pub type {}{} = {};\n", c.name, config.identity_trait(), signature));
    });
    code
}
