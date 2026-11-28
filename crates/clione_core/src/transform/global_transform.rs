use super::Transform;
use crate::math::{Affine2, Vec2};

/// Represents the global transformation of an entity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalTransform {
    affine: Affine2,
}

impl GlobalTransform {
    /// The identity global transform, with no translation, rotation or scale.
    pub const IDENTITY: Self = Self {
        affine: Affine2::IDENTITY,
    };

    /// Creates a global transform from a local transform.
    pub fn from_transform(transform: &Transform) -> Self {
        Self {
            affine: transform.compute_affine(),
        }
    }

    /// Creates a global transform using a parent's global transform.
    pub fn from_parent(parent: &Self, local: &Transform) -> Self {
        Self {
            affine: parent.affine * local.compute_affine(),
        }
    }

    /// Returns the underlying affine transformation.
    pub const fn affine(&self) -> &Affine2 {
        &self.affine
    }

    /// Returns a copy of the underlying affine transformation.
    pub const fn compute_affine(&self) -> Affine2 {
        self.affine
    }

    /// Returns the global translation.
    pub const fn translation(&self) -> Vec2 {
        self.affine.translation
    }

    /// Transforms a point from local space to world space.
    pub fn transform_point(&self, point: Vec2) -> Vec2 {
        self.affine.transform_point(point)
    }

    /// Transforms a vector without applying translation.
    pub fn transform_vector(&self, vector: Vec2) -> Vec2 {
        self.affine.transform_vector(vector)
    }

    /// Transforms a point from world space to local space.
    ///
    /// Returns None if the affine transformation is not invertible.
    pub fn inverse_transform_point(&self, point: Vec2) -> Option<Vec2> {
        self.affine.inverse_transform_point(point)
    }

    /// Returns the inverse global transformation.
    pub fn inverse(&self) -> Option<Self> {
        Some(Self {
            affine: self.affine.inverse()?,
        })
    }

    /// Returns the determinant of the global transformation.
    pub fn determinant(&self) -> f32 {
        self.affine.determinant()
    }

    /// Returns whether the global transformation is finite.
    pub fn is_finite(&self) -> bool {
        self.affine.is_finite()
    }
}

impl Default for GlobalTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}
