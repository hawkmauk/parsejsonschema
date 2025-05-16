use std::sync::OnceLock;
use super::TraitRepository;
use super::ClassRepository;

/// A manager for multiple type repositories
#[derive(Debug)]
pub struct RepositoryManager {}

static CLASS_REPOSITORY: OnceLock<ClassRepository> = OnceLock::new();
static TRAIT_REPOSITORY: OnceLock<TraitRepository> = OnceLock::new();

impl RepositoryManager {
    
    /// Get the class repository singleton
    pub fn get_class_repository() -> &'static ClassRepository {
        CLASS_REPOSITORY.get_or_init(|| ClassRepository::new())
    }
    
    /// Get the trait repository singleton
    pub fn get_trait_repository() -> &'static TraitRepository {
        TRAIT_REPOSITORY.get_or_init(|| TraitRepository::new())
    }
} 