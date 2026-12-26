use crate::math::{Affine2, Vec2};

/// The position, rotation, and scale of an entity relative to its parent.
///
/// For an entity without a parent this is relative to the world. The
/// [`TransformPlugin`](crate::TransformPlugin) derives a
/// [`GlobalTransform`](crate::GlobalTransform) from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// Position relative to the parent.
    pub translation: Vec2,

    /// Rotation relative to the parent, in radians.
    ///
    /// Positive angles rotate X toward Y, which is clockwise on the screen.
    pub rotation: f32,

    /// Scale relative to the parent.
    pub scale: Vec2,
}

impl Transform {
    /// A transform at the origin, without rotation and with a scale of one.
    pub const IDENTITY: Self = Self {
        translation: Vec2::ZERO,
        rotation: 0.0,
        scale: Vec2::ONE,
    };

    /// Creates a new transform with the given translation, rotation and scale.
    pub const fn new(translation: Vec2, rotation: f32, scale: Vec2) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }

    /// Creates a transform with only a translation.
    pub fn from_translation(translation: Vec2) -> Self {
        Self {
            translation,
            ..Self::IDENTITY
        }
    }

    /// Creates a transform with only a rotation.
    pub fn from_rotation(rotation: f32) -> Self {
        Self {
            rotation,
            ..Self::IDENTITY
        }
    }

    /// Creates a transform with only a scale.
    pub fn from_scale(scale: Vec2) -> Self {
        Self {
            scale,
            ..Self::IDENTITY
        }
    }

    /// Moves the entity in its parent's coordinate space.
    pub fn translate(&mut self, translation: Vec2) -> &mut Self {
        self.translation += translation;
        self
    }

    /// Rotates the entity relative to its parent by an angle in radians.
    pub fn rotate(&mut self, rotation: f32) -> &mut Self {
        self.rotation += rotation;
        self
    }

    /// Multiplies the current scale component-wise.
    pub fn scale_by(&mut self, scale: Vec2) -> &mut Self {
        self.scale = self.scale.component_mul(scale);
        self
    }

    /// Returns the equivalent affine transformation: scale, then rotation, then
    /// translation.
    pub fn compute_affine(&self) -> Affine2 {
        Affine2::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

    /// Transforms a point from local space to parent space.
    pub fn transform_point(&self, point: Vec2) -> Vec2 {
        self.compute_affine().transform_point(point)
    }

    /// Returns whether the translation, rotation, and scale are finite.
    pub fn is_finite(&self) -> bool {
        self.translation.is_finite() && self.rotation.is_finite() && self.scale.is_finite()
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}
