use core::ops::Mul;

use crate::math::{Mat2, Vec2};

/// A 2D transformation made of a matrix followed by a translation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine2 {
    /// The linear part: rotation and scale.
    pub matrix2: Mat2,
    /// The translation applied after the linear part.
    pub translation: Vec2,
}

impl Affine2 {
    /// The transformation that changes nothing.
    pub const IDENTITY: Self = Self::new(Mat2::IDENTITY, Vec2::ZERO);

    /// Creates a transformation from its linear part and translation.
    pub const fn new(matrix2: Mat2, translation: Vec2) -> Self {
        Self {
            matrix2,
            translation,
        }
    }

    /// Creates a pure translation.
    pub const fn from_translation(translation: Vec2) -> Self {
        Self::new(Mat2::IDENTITY, translation)
    }

    /// Creates a pure rotation in radians. See [`Mat2::from_angle`].
    pub fn from_rotation(angle: f32) -> Self {
        Self::new(Mat2::from_angle(angle), Vec2::ZERO)
    }

    /// Creates a pure scaling.
    pub const fn from_scale(scale: Vec2) -> Self {
        Self::new(Mat2::from_scale(scale), Vec2::ZERO)
    }

    /// Creates a transformation that scales, then rotates, then translates.
    pub fn from_scale_rotation_translation(scale: Vec2, rotation: f32, translation: Vec2) -> Self {
        let matrix = Mat2::from_angle(rotation) * Mat2::from_scale(scale);

        Self::new(matrix, translation)
    }

    /// Transforms a point, including translation.
    pub fn transform_point(self, point: Vec2) -> Vec2 {
        self.matrix2 * point + self.translation
    }

    /// Transforms a direction or offset, ignoring translation.
    pub fn transform_vector(self, vector: Vec2) -> Vec2 {
        self.matrix2 * vector
    }

    /// Returns the determinant of the linear part.
    pub fn determinant(self) -> f32 {
        self.matrix2.determinant()
    }

    /// Returns the inverse, or `None` if the linear part is not invertible.
    pub fn inverse(self) -> Option<Self> {
        let inverse_matrix = self.matrix2.inverse()?;

        Some(Self::new(
            inverse_matrix,
            -(inverse_matrix * self.translation),
        ))
    }

    /// Transforms a point by the inverse, or returns `None` if there is none.
    ///
    /// To transform many points, store the result of [`Affine2::inverse`].
    pub fn inverse_transform_point(self, point: Vec2) -> Option<Vec2> {
        let inverse = self.inverse()?;

        Some(inverse.transform_point(point))
    }

    /// Returns whether all matrix and translation components are finite.
    pub fn is_finite(self) -> bool {
        self.matrix2.is_finite() && self.translation.is_finite()
    }

    /// Combines two transformations. The result applies `rhs` first.
    pub fn mul_affine2(self, rhs: Self) -> Self {
        Self::new(
            self.matrix2 * rhs.matrix2,
            self.matrix2 * rhs.translation + self.translation,
        )
    }
}

impl Mul for Affine2 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.mul_affine2(rhs)
    }
}
