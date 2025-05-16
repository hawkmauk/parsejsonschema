use std::collections::HashMap;
use std::sync::Mutex;
use crate::model::Class;
use crate::repository::Repository;
use crate::repository::entry::TraitEntry;

#[derive(Debug)]
pub struct TraitRepository {
    pub items: Mutex<HashMap<String, TraitEntry>>,
}


impl TraitRepository {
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
impl Repository<TraitEntry, Class> for TraitRepository {

    fn items(&self) -> &Mutex<HashMap<String, TraitEntry>> {
        &self.items
    }
}