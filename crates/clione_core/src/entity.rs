/// A generational handle to an entity in a [`World`](crate::World).
///
/// Handles are small and can be stored in components. When an entity is despawned,
/// its slot may be reused with a different generation, so old handles never refer
/// to the new entity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Entity {
    pub(crate) index: u32,
    pub(crate) generation: u32,
}

impl Entity {
    /// Returns the slot index, which may be reused after the entity is despawned.
    pub fn index(self) -> u32 {
        self.index
    }

    /// Returns the generation used to invalidate stale handles.
    pub fn generation(self) -> u32 {
        self.generation
    }
}
