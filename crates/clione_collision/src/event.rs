use crate::{CollisionContext, pair::CollisionPair};

/// A message about the collision of two entities.
///
/// Exactly one event is sent per update for every colliding pair, and one more when
/// the collision ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollisionEvent {
    /// The entities overlap and did not in the previous update.
    Started(CollisionPair, CollisionContext),
    /// The entities still overlap.
    Persisted(CollisionPair, CollisionContext),
    /// The entities no longer overlap, or one of them has lost its collider or was
    /// despawned. The context is that of the last overlap.
    Ended(CollisionPair, CollisionContext),
}

impl CollisionEvent {
    /// Returns the entities involved.
    pub const fn pair(self) -> CollisionPair {
        match self {
            Self::Started(pair, _) | Self::Persisted(pair, _) | Self::Ended(pair, _) => pair,
        }
    }
}
