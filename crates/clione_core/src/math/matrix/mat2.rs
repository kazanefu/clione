use core::ops::Mul;

use crate::math::{Vec2, sin_cos};

/// A 2x2 matrix in column-major order.
///
/// It represents rotation and scale without translation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat2 {
    /// The first column of the matrix.
    pub x_axis: Vec2,
    /// The second column of the matrix.
    pub y_axis: Vec2,
}

impl Mat2 {
    /// The identity matrix.
    pub const IDENTITY: Self = Self::from_cols(Vec2::X, Vec2::Y);

    /// Creates a matrix from its columns.
    pub const fn from_cols(x_axis: Vec2, y_axis: Vec2) -> Self {
        Self { x_axis, y_axis }
    }

    /// Creates a rotation in radians.
    ///
    /// Positive angles rotate X toward Y, which is clockwise on the screen.
    pub fn from_angle(angle: f32) -> Self {
        let (sin, cos) = sin_cos(angle);

        Self::from_cols(Vec2::new(cos, sin), Vec2::new(-sin, cos))
    }

    /// Creates a matrix that scales along the X and Y axes.
    pub const fn from_scale(scale: Vec2) -> Self {
        Self::from_cols(Vec2::new(scale.x, 0.0), Vec2::new(0.0, scale.y))
    }

    /// Returns the determinant of the matrix.
    pub fn determinant(self) -> f32 {
        self.x_axis.x * self.y_axis.y - self.y_axis.x * self.x_axis.y
    }

    /// Returns the transpose of the matrix.
    pub const fn transpose(self) -> Self {
        Self::from_cols(
            Vec2::new(self.x_axis.x, self.y_axis.x),
            Vec2::new(self.x_axis.y, self.y_axis.y),
        )
    }

    /// Returns the inverse, or `None` if the matrix is not invertible.
    pub fn inverse(self) -> Option<Self> {
        let det = self.determinant();

        if det == 0.0 || !det.is_finite() {
            return None;
        }

        let inv_det = 1.0 / det;

        Some(Self::from_cols(
            Vec2::new(self.y_axis.y * inv_det, -self.x_axis.y * inv_det),
            Vec2::new(-self.y_axis.x * inv_det, self.x_axis.x * inv_det),
        ))
    }

    /// Multiplies the matrix by a vector.
    pub fn transform_vector(self, vector: Vec2) -> Vec2 {
        self.x_axis * vector.x + self.y_axis * vector.y
    }

    /// Multiplies two matrices. The result applies `rhs` first.
    pub fn mul_mat2(self, rhs: Self) -> Self {
        Self::from_cols(
            self.transform_vector(rhs.x_axis),
            self.transform_vector(rhs.y_axis),
        )
    }

    /// Returns whether all elements are finite.
    pub fn is_finite(self) -> bool {
        self.x_axis.is_finite() && self.y_axis.is_finite()
    }
}

impl Mul<Vec2> for Mat2 {
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Vec2 {
        self.transform_vector(rhs)
    }
}

impl Mul for Mat2 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.mul_mat2(rhs)
    }
}
