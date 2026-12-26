use super::Transform;
use crate::math::{Affine2, Vec2};

/// The transform of an entity relative to the world.
///
/// [`TransformPlugin`](crate::TransformPlugin) inserts and overwrites this component
/// during `PreUpdate`. Change the [`Transform`] instead; changes made during
/// `Update` arrive here in the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalTransform {
    affine: Affine2,
}

impl GlobalTransform {
    /// The transform that places local coordinates directly in the world.
    pub const IDENTITY: Self = Self {
        affine: Affine2::IDENTITY,
    };

    /// Creates the global transform of an entity without a parent.
    pub fn from_transform(transform: &Transform) -> Self {
        Self {
            affine: transform.compute_affine(),
        }
    }

    /// Creates the global transform of a child from its parent's.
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

    /// Transforms a direction or offset, ignoring translation.
    pub fn transform_vector(&self, vector: Vec2) -> Vec2 {
        self.affine.transform_vector(vector)
    }

    /// Transforms a point from world space to local space.
    ///
    /// Returns `None` if the transformation is not invertible.
    pub fn inverse_transform_point(&self, point: Vec2) -> Option<Vec2> {
        self.affine.inverse_transform_point(point)
    }

    /// Returns the inverse, or `None` if the transformation is not invertible.
    pub fn inverse(&self) -> Option<Self> {
        Some(Self {
            affine: self.affine.inverse()?,
        })
    }

    /// Returns the determinant of the linear part.
    pub fn determinant(&self) -> f32 {
        self.affine.determinant()
    }

    /// Returns whether all components are finite.
    pub fn is_finite(&self) -> bool {
        self.affine.is_finite()
    }
}

impl Default for GlobalTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}
