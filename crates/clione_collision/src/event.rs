use crate::{CollisionContext, pair::CollisionPair};

/// An event representing a collision between two entities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollisionEvent {
    /// The collision has started between the two entities.
    Started(CollisionPair, CollisionContext),
    /// The collision is persisting between the two entities.
    Persisted(CollisionPair, CollisionContext),
    /// The collision has ended between the two entities.
    Ended(CollisionPair, CollisionContext),
}

impl CollisionEvent {
    /// Returns the pair associated with this event.
    pub const fn pair(self) -> CollisionPair {
        match self {
            Self::Started(pair, _) | Self::Persisted(pair, _) | Self::Ended(pair, _) => pair,
        }
    }
}
