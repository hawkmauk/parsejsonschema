mod manager;
mod r#trait;
mod class;
pub mod entry;

use crate::model::Class;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::sync::Mutex;

// use these but don't make them public
use class::ClassRepository;
use entry::Entry;
use r#trait::TraitRepository;

// make this public
pub use manager::RepositoryManager;

pub trait Repository<E: Entry<I> + Clone, I: Clone + Eq + Hash> {
    fn items(&self) -> &Mutex<HashMap<String, E>>;

    fn find(&self, id: &str) -> Result<E, String> {
        let elements = self.items().lock().unwrap();
        elements
            .get(id)
            .cloned()
            .ok_or_else(|| format!("Element with ID '{}' not found.", id))
    }

    /// Adds a new entry or updates an existing entry's name if it was empty.
    fn add(&self, id: String, class: Option<Class>, new_implemented_by: HashSet<I>) {
        let mut elements = self.items().lock().unwrap();

        if let Some(existing_entry) = elements.get_mut(&id) {
            existing_entry.set_class(class);
            for item in new_implemented_by {
                existing_entry.add_implementer(item);
            }
        } else {
            // If the entry doesn't exist, insert a new one.
            elements.insert(id.clone(), E::new(class.clone(), new_implemented_by));
        }
    }

    /// Adds an implementer to an existing entry, or creates a new entry if missing.
    fn add_implementer(&self, id: &str, new_implementer: I) {
        let mut elements = self.items().lock().unwrap();
        if let Some(entry) = elements.get_mut(id) {
            entry.add_implementer(new_implementer);
        } else {
            let mut implemented_by = HashSet::new();
            implemented_by.insert(new_implementer);
            elements.insert(id.to_string(), E::new(None, implemented_by));
        }
    }
}