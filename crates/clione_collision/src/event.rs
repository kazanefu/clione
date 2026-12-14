use crate::{CollisionContext, pair::CollisionPair};
#[derive(Debug, Clone)]
/// An event representing a collision between two entities.
pub enum CollisionEvent {
    /// The collision has started between the two entities.
    Started(CollisionPair, CollisionContext),
    /// The collision is persisting between the two entities.
    Persisted(CollisionPair, CollisionContext),
    /// The collision has ended between the two entities.
    Ended(CollisionPair, CollisionContext),
}
