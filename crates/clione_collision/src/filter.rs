use std::ops::{BitAnd, BitOr};

/// Decides which colliders can collide, based on layers.
///
/// Two colliders are only checked if each one accepts a layer of the other. By
/// default, a collider belongs to all layers and accepts all layers.
///
/// ```
/// use clione_collision::{CollisionFilter, CollisionLayer};
///
/// const PLAYER: CollisionLayer = CollisionLayer::new(0);
/// const ENEMY: CollisionLayer = CollisionLayer::new(1);
/// const WALL: CollisionLayer = CollisionLayer::new(2);
///
/// let player = CollisionFilter {
///     membership: PLAYER.into(),
///     filters: ENEMY | WALL,
/// };
/// let enemy = CollisionFilter {
///     membership: ENEMY.into(),
///     filters: PLAYER | WALL,
/// };
/// assert!(player.allows(enemy));
/// assert!(!enemy.allows(enemy));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionFilter {
    /// The layers the collider belongs to.
    pub membership: CollisionLayers,
    /// The layers the collider can collide with.
    pub filters: CollisionLayers,
}

/// One of 64 collision layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionLayer(u8);

impl CollisionLayer {
    /// The number of available layers.
    pub const MAX_LAYERS: u8 = 64;

    /// Creates a layer from its index.
    ///
    /// # Panics
    ///
    /// Panics if the index is not less than [`CollisionLayer::MAX_LAYERS`].
    pub const fn new(layer: u8) -> Self {
        assert!(layer < Self::MAX_LAYERS);
        Self(layer)
    }

    /// Returns the layer as a mask with a single bit set.
    pub const fn bits(self) -> u64 {
        1 << self.0
    }
}

/// A set of collision layers.
///
/// Combine layers and sets with `|`, and intersect them with `&`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionLayers(u64);

impl CollisionLayers {
    /// The empty set.
    pub const NONE: Self = Self(0);
    /// The set of all layers.
    pub const ALL: Self = Self(u64::MAX);
    /// Creates a set from a list of layers.
    pub const fn new(layers: &[CollisionLayer]) -> Self {
        let mut bits = 0;
        let mut i = 0;
        while i < layers.len() {
            bits |= layers[i].bits();
            i += 1;
        }
        Self(bits)
    }

    /// Creates a set containing a single layer.
    pub const fn from_layer(layer: CollisionLayer) -> Self {
        Self(layer.bits())
    }

    /// Returns the set as a bit mask.
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Returns whether the set contains a layer.
    pub const fn contains(self, layer: CollisionLayer) -> bool {
        (self.0 & layer.bits()) != 0
    }

    /// Returns whether the sets have a layer in common.
    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }
}

impl CollisionFilter {
    /// Returns whether both filters accept each other.
    pub const fn allows(self, other: Self) -> bool {
        self.filters.intersects(other.membership) && other.filters.intersects(self.membership)
    }
}

impl Default for CollisionFilter {
    fn default() -> Self {
        Self {
            membership: CollisionLayers::ALL,
            filters: CollisionLayers::ALL,
        }
    }
}

impl Default for CollisionLayers {
    fn default() -> Self {
        Self::ALL
    }
}

impl From<CollisionLayer> for CollisionLayers {
    fn from(layer: CollisionLayer) -> Self {
        Self(layer.bits())
    }
}

impl From<u64> for CollisionLayers {
    fn from(bits: u64) -> Self {
        Self(bits)
    }
}

impl BitOr for CollisionLayers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOr<CollisionLayer> for CollisionLayer {
    type Output = CollisionLayers;

    fn bitor(self, rhs: CollisionLayer) -> Self::Output {
        CollisionLayers(self.bits() | rhs.bits())
    }
}

impl BitOr<CollisionLayer> for CollisionLayers {
    type Output = Self;

    fn bitor(self, rhs: CollisionLayer) -> Self::Output {
        Self(self.0 | rhs.bits())
    }
}

impl BitAnd for CollisionLayers {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitAnd<CollisionLayer> for CollisionLayers {
    type Output = Self;

    fn bitand(self, rhs: CollisionLayer) -> Self::Output {
        Self(self.0 & rhs.bits())
    }
}
