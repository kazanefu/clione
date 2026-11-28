use crate::Entity;

/// A component that represents the parent of an entity in a hierarchy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parent(pub Entity);

/// A component that represents the children of an entity in a hierarchy.
#[derive(Debug, Default, Clone)]
pub struct Children(pub Vec<Entity>);
