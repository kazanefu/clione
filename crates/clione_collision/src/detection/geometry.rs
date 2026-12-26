use clione_core::{Vec2, Vec2i, sin_cos};

use crate::{Cells, ColliderShape, CollisionErrorKind};

/// Rotations this close to a multiple of 90 degrees are treated as exact.
///
/// This absorbs the approximation error of `sin_cos` and lets such rectangles
/// use the cheaper axis-aligned tests.
const AXIS_ALIGNED_TOLERANCE: f32 = 5.0e-5;

/// World-space bounds with a positive area.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    pub min: Vec2,
    pub max: Vec2,
}

impl Bounds {
    pub fn new(min: Vec2, max: Vec2) -> Option<Self> {
        (min.is_finite() && max.is_finite() && min.x < max.x && min.y < max.y)
            .then_some(Self { min, max })
    }

    pub const fn center(self) -> Vec2 {
        Vec2::new(
            self.min.x * 0.5 + self.max.x * 0.5,
            self.min.y * 0.5 + self.max.y * 0.5,
        )
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.y < other.max.y
            && self.max.y > other.min.y
    }
}

/// A rectangle that is not aligned to the world axes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OrientedBox {
    pub center: Vec2,
    /// The unit direction of the local X axis. The local Y axis is its perpendicular.
    pub axis: Vec2,
    pub half_size: Vec2,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Geometry<'a> {
    Circle {
        center: Vec2,
        radius: f32,
    },
    /// An axis-aligned box that is fully described by its bounds.
    Aabb,
    OrientedBox(OrientedBox),
    Cells {
        cells: &'a Cells,
        origin: Vec2i,
    },
}

/// A validated shape placed in the world.
///
/// It is computed once per collider and update so that testing a pair needs no
/// validation, trigonometry, or component lookups.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WorldShape<'a> {
    pub bounds: Bounds,
    pub geometry: Geometry<'a>,
}

impl<'a> WorldShape<'a> {
    /// Places a shape at `origin`, with rectangles rotated by the unit vector `axis`.
    ///
    /// Returns `Ok(None)` for valid shapes without any area.
    pub fn new(
        shape: &'a ColliderShape,
        origin: Vec2,
        axis: Vec2,
    ) -> Result<Option<Self>, CollisionErrorKind> {
        if !origin.is_finite() {
            return Err(CollisionErrorKind::NonFiniteBounds);
        }

        let (bounds, geometry) = match shape {
            ColliderShape::Circle(circle) => {
                if !circle.radius.is_finite() || circle.radius < 0.0 {
                    return Err(CollisionErrorKind::InvalidCircleRadius);
                }
                if circle.radius == 0.0 {
                    return Ok(None);
                }
                let radius = Vec2::splat(circle.radius);
                (
                    Bounds::new(origin - radius, origin + radius),
                    Geometry::Circle {
                        center: origin,
                        radius: circle.radius,
                    },
                )
            }
            ColliderShape::Aabb(aabb) => {
                if !aabb.min.is_finite()
                    || !aabb.max.is_finite()
                    || aabb.min.x > aabb.max.x
                    || aabb.min.y > aabb.max.y
                {
                    return Err(CollisionErrorKind::InvalidAabbBounds);
                }
                if aabb.min.x == aabb.max.x || aabb.min.y == aabb.max.y {
                    return Ok(None);
                }
                (
                    Bounds::new(origin + aabb.min, origin + aabb.max),
                    Geometry::Aabb,
                )
            }
            ColliderShape::Rectangle(rectangle) => {
                let size = rectangle.size;
                if !size.is_finite()
                    || size.x < 0.0
                    || size.y < 0.0
                    || !rectangle.rotation.is_finite()
                {
                    return Err(CollisionErrorKind::InvalidRectangle);
                }
                if !axis.is_finite() {
                    return Err(CollisionErrorKind::NonFiniteBounds);
                }
                if size.x == 0.0 || size.y == 0.0 {
                    return Ok(None);
                }
                let axis = if rectangle.rotation == 0.0 {
                    axis
                } else {
                    let (sin, cos) = sin_cos(rectangle.rotation);
                    rotate(axis, Vec2::new(cos, sin))
                };
                oriented_box(origin, axis, size * 0.5)
            }
            ColliderShape::Cells(cells) => {
                if cells.is_empty() {
                    return Ok(None);
                }
                let origin = Vec2i::from(origin);
                (
                    cells_bounds(cells, origin),
                    Geometry::Cells { cells, origin },
                )
            }
        };
        let bounds = bounds.ok_or(CollisionErrorKind::NonFiniteBounds)?;
        Ok(Some(Self { bounds, geometry }))
    }
}

/// Rotates `vector` by the angle of the unit vector `axis`.
pub(crate) fn rotate(vector: Vec2, axis: Vec2) -> Vec2 {
    axis * vector.x + axis.perpendicular() * vector.y
}

fn oriented_box(center: Vec2, axis: Vec2, half_size: Vec2) -> (Option<Bounds>, Geometry<'static>) {
    let (extent, geometry) = if axis.y.abs() < AXIS_ALIGNED_TOLERANCE {
        (half_size, Geometry::Aabb)
    } else if axis.x.abs() < AXIS_ALIGNED_TOLERANCE {
        (Vec2::new(half_size.y, half_size.x), Geometry::Aabb)
    } else {
        let axis_abs = axis.abs();
        let extent = Vec2::new(
            axis_abs.x * half_size.x + axis_abs.y * half_size.y,
            axis_abs.y * half_size.x + axis_abs.x * half_size.y,
        );
        let oriented = OrientedBox {
            center,
            axis,
            half_size,
        };
        (extent, Geometry::OrientedBox(oriented))
    };
    (Bounds::new(center - extent, center + extent), geometry)
}

fn cells_bounds(cells: &Cells, origin: Vec2i) -> Option<Bounds> {
    let first = *cells.cells().first()?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x, first.y);
    for cell in &cells.cells()[1..] {
        min_x = min_x.min(cell.x);
        min_y = min_y.min(cell.y);
        max_x = max_x.max(cell.x);
        max_y = max_y.max(cell.y);
    }

    let origin = Vec2::from(origin);
    Bounds::new(
        origin + Vec2::new(min_x as f32, min_y as f32),
        origin + Vec2::new(max_x as f32 + 1.0, max_y as f32 + 1.0),
    )
}
