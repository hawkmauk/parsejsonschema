use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use crate::model::Class;

use super::model::Named;

#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    pub class: Option<Class>,
    pub interface: HashSet<String>,
}

impl Named for DirectoryEntry {
/// Returns the name of the class associated with the directory entry, if available.

    fn name(&self) -> &str {
        match &self.class {
            Some(class) => {
                &class.name()
            },
            None => ""
        }
    }
}

pub struct Directory {
    pub items: Mutex<HashMap<String, DirectoryEntry>>,
}

// Use OnceLock to get a global, initialized-once Directory
static INSTANCE: OnceLock<Directory> = OnceLock::new();

/**
 * The directory keeps a list of elements.
 */
impl Directory {
    fn new() -> Self {
        Directory {
            items: Mutex::new(HashMap::new()),
        }
    }

    pub fn instance() -> &'static Self {
        // get_or_init will create it exactly once, then return a &'static reference
        INSTANCE.get_or_init(|| Directory::new())
    }

    /// Adds a new entry or updates an existing entry's name if it was empty.
    pub fn add(&self, id: String, class: Option<Class>, interface: HashSet<String>) {
        let mut elements = self.items.lock().unwrap();

        // TASK! Extracted the update logic to `update()`
        if let Some(existing_entry) = elements.get_mut(&id) {
            existing_entry.class = class.clone();
        } else {
            // If the entry doesn't exist, insert a new one.
            elements.insert(id.clone(), DirectoryEntry { class: class.clone(), interface });
        }
    }

    pub fn find(&self, id: &str) -> Result<DirectoryEntry, String> {
        let elements = self.items.lock().unwrap();
        elements
            .get(id)
            .cloned()
            .ok_or_else(|| format!("Element with ID '{}' not found.", id))
    }

    /// Adds an interface to an existing entry, or creates a new entry if missing.
    pub fn add_interface(&self, id: &str, new_interface: String) {
        let mut elements = self.items.lock().unwrap();
        if let Some(element) = elements.get_mut(id) {
            if !element.interface.contains(&new_interface) {
                element.interface.insert(new_interface);
            }
        } else {
            drop(elements); // Release the lock before calling `add()`
            let mut interface = HashSet::new();
            interface.insert(new_interface);
            self.add(id.to_string(), None, interface);
        }
    }
}
