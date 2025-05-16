/**
 * This class is used to register elements for serialization
 * and deserialization.
 * When serialized, we should just use the ID of the element.
 * When deserialized, we should use the ID of the element to 
 * retrieve the actual element from the registry.
 */
pub struct Registry {
    elements: HashMap<Uuid, Box<dyn Element>>
}

impl Registry {
    pub fn resolve(&self, id: Uuid) -> Option<Box<dyn Element>> {
        self.elements.get(&id).cloned()
    }
}