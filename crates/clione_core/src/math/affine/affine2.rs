use core::ops::Mul;

use crate::math::{Mat2, Vec2};

/// A 2D affine transformation represented by a 2x2 matrix and a translation vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine2 {
    /// The linear transformation part of the affine transformation.
    pub matrix2: Mat2,
    /// The translation part of the affine transformation.
    pub translation: Vec2,
}

impl Affine2 {
    /// The identity affine transformation (no transformation).
    pub const IDENTITY: Self = Self::new(Mat2::IDENTITY, Vec2::ZERO);

    /// Creates a new affine transformation from a 2x2 matrix and a translation vector.
    pub const fn new(matrix2: Mat2, translation: Vec2) -> Self {
        Self {
            matrix2,
            translation,
        }
    }

    /// Creates an affine transformation that represents only a translation.
    pub const fn from_translation(translation: Vec2) -> Self {
        Self::new(Mat2::IDENTITY, translation)
    }

    /// Creates an affine transformation that represents only a rotation.
    pub fn from_rotation(angle: f32) -> Self {
        Self::new(Mat2::from_angle(angle), Vec2::ZERO)
    }

    /// Creates an affine transformation that represents only a scaling.
    pub const fn from_scale(scale: Vec2) -> Self {
        Self::new(Mat2::from_scale(scale), Vec2::ZERO)
    }

    /// Creates an affine transform from scale, rotation and translation.
    ///
    /// The transformation order is scale -> rotation -> translation.
    pub fn from_scale_rotation_translation(scale: Vec2, rotation: f32, translation: Vec2) -> Self {
        let matrix = Mat2::from_angle(rotation) * Mat2::from_scale(scale);

        Self::new(matrix, translation)
    }

    /// Transforms a point, including translation.
    pub fn transform_point(self, point: Vec2) -> Vec2 {
        self.matrix2 * point + self.translation
    }

    /// Transforms a vector without translation.
    pub fn transform_vector(self, vector: Vec2) -> Vec2 {
        self.matrix2 * vector
    }

    /// Returns the determinant of the linear transformation part of the affine transform.
    pub fn determinant(self) -> f32 {
        self.matrix2.determinant()
    }

    /// Returns the inverse affine transform.
    pub fn inverse(self) -> Option<Self> {
        let inverse_matrix = self.matrix2.inverse()?;

        Some(Self::new(
            inverse_matrix,
            -(inverse_matrix * self.translation),
        ))
    }

    /// Transforms a point by the inverse of the affine transform.
    pub fn inverse_transform_point(self, point: Vec2) -> Option<Vec2> {
        let inverse = self.inverse()?;

        Some(inverse.transform_point(point))
    }

    /// Returns whether all matrix and translation components are finite.
    pub fn is_finite(self) -> bool {
        self.matrix2.is_finite() && self.translation.is_finite()
    }

    /// Returns the resulting transform after applying rhs first.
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
