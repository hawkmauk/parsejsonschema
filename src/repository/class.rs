use std::collections::HashMap;
use std::sync::Mutex;
use super::Repository;
use crate::repository::entry::ClassEntry;

/// A repository for storing and retrieving classes
#[derive(Debug)]
pub struct ClassRepository {
    pub items: Mutex<HashMap<String, ClassEntry>>,
}

impl ClassRepository {
    /// Create a new class repository
    pub fn new() -> Self {
        Self {
            items: Mutex::new(HashMap::new()),
        }
    }
}

/**
 * The directory keeps a list of elements.
 */
impl Repository<ClassEntry, String> for ClassRepository {
    fn items(&self) -> &Mutex<HashMap<String, ClassEntry>> {
        &self.items
    }
}
