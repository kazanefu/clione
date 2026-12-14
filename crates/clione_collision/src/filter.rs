use std::ops::{BitAnd, BitOr};

/// A filter that determines which collision layers an entity belongs to and which layers it can collide with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionFilter {
    /// The collision layers that the entity belongs to.
    pub membership: CollisionLayers,
    /// The collision layers that the entity can collide with.
    pub filters: CollisionLayers,
}

/// A single collision layer represented as a bit in a 64-bit integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionLayer(u8);

impl CollisionLayer {
    /// The maximum number of collision layers supported.
    pub const MAX_LAYERS: u8 = 64;

    /// Creates a new collision layer with the specified index (0 to 63).
    pub const fn new(layer: u8) -> Self {
        assert!(layer < Self::MAX_LAYERS);
        Self(layer)
    }

    /// Returns the bit representation of the collision layer.
    pub const fn bits(self) -> u64 {
        1 << self.0
    }
}

/// A set of collision layers represented as a 64-bit integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionLayers(u64);

impl CollisionLayers {
    /// Represents no collision layers.
    pub const NONE: Self = Self(0);
    /// Represents all collision layers.
    pub const ALL: Self = Self(u64::MAX);
    /// Creates a new set of collision layers from a slice of `CollisionLayer`.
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

    /// Returns the bit representation of the collision layers.
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Checks if the specified collision layer is included in this set.
    pub const fn contains(self, layer: CollisionLayer) -> bool {
        (self.0 & layer.bits()) != 0
    }

    /// Checks if this set of collision layers intersects with another set.
    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }
}

impl CollisionFilter {
    /// Returns whether both filters allow this pair to collide.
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
