use std::collections::HashSet;

pub trait HasProperties {
    fn properties(&self) -> HashSet<super::Property>;
}