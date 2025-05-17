use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use super::model::Named;

#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    pub name: String,
    pub interface: Vec<String>,
}

impl Named for DirectoryEntry {
    fn name(&self) -> &str {
        &self.name
    }
}

pub struct Directory {
    pub items: Mutex<HashMap<String, DirectoryEntry>>,
}

// Use OnceLock to get a global, initialized-once Directory
static INSTANCE: OnceLock<Directory> = OnceLock::new();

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
    pub fn add(&self, id: String, name: String, interface: Vec<String>) {
        let mut elements = self.items.lock().unwrap();

        // TASK! Extracted the update logic to `update()`
        if let Some(existing_entry) = elements.get_mut(&id) {
            if existing_entry.name.is_empty() {
                existing_entry.name = name.clone();
            }
            return;
        }

        // If the entry doesn't exist, insert a new one.
        elements.insert(id.clone(), DirectoryEntry { name, interface });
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
                element.interface.push(new_interface);
            }
        } else {
            drop(elements); // Release the lock before calling `add()`
            self.add(id.to_string(), "".to_string(), vec![new_interface]);
            println!("Element with ID '{}' not found. Created a new entry.", id);
        }
    }
}
