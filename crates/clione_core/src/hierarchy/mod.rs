use crate::Entity;

/// The parent of an entity.
///
/// Use [`World::add_child`](crate::World::add_child) to set it together with
/// [`Children`]. Transform propagation follows [`Children`]; this component marks
/// entities that are not roots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parent(pub Entity);

/// The children of an entity, whose transforms are relative to it.
///
/// The hierarchy must not contain cycles.
#[derive(Debug, Default, Clone)]
pub struct Children(pub Vec<Entity>);
