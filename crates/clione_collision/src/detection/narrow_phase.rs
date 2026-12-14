use clione_core::{Vec2, Vec2i};

use crate::{Cells, Circle, ColliderShape, CollisionErrorKind, Rectangle, detection::Aabb};

/// Tests whether two shapes overlap with positive area.
///
/// The supplied origins are world-space positions. Collider rotation is not
/// applied; rectangles and cells remain axis-aligned.
pub fn colliders_intersect(
    a: &ColliderShape,
    a_origin: Vec2,
    b: &ColliderShape,
    b_origin: Vec2,
) -> bool {
    match (a, b) {
        (ColliderShape::Circle(a), ColliderShape::Circle(b)) => {
            circle_circle(*a, a_origin, *b, b_origin)
        }
        (ColliderShape::Circle(a), ColliderShape::Rectangle(b)) => {
            circle_rectangle(*a, a_origin, *b, b_origin)
        }
        (ColliderShape::Rectangle(a), ColliderShape::Circle(b)) => {
            circle_rectangle(*b, b_origin, *a, a_origin)
        }
        (ColliderShape::Rectangle(a), ColliderShape::Rectangle(b)) => {
            rectangle_rectangle(*a, a_origin, *b, b_origin)
        }
        (ColliderShape::Cells(a), ColliderShape::Cells(b)) => cells_cells(a, a_origin, b, b_origin),
        (ColliderShape::Circle(a), ColliderShape::Cells(b)) => {
            circle_cells(*a, a_origin, b, b_origin)
        }
        (ColliderShape::Cells(a), ColliderShape::Circle(b)) => {
            circle_cells(*b, b_origin, a, a_origin)
        }
        (ColliderShape::Rectangle(a), ColliderShape::Cells(b)) => {
            rectangle_cells(*a, a_origin, b, b_origin)
        }
        (ColliderShape::Cells(a), ColliderShape::Rectangle(b)) => {
            rectangle_cells(*b, b_origin, a, a_origin)
        }
    }
}

pub(crate) fn shape_aabb(
    shape: &ColliderShape,
    origin: Vec2,
) -> Result<Option<Aabb>, CollisionErrorKind> {
    if !origin.is_finite() {
        return Err(CollisionErrorKind::NonFiniteBounds);
    }

    match shape {
        ColliderShape::Circle(circle) if !circle.radius.is_finite() || circle.radius < 0.0 => {
            Err(CollisionErrorKind::InvalidCircleRadius)
        }
        ColliderShape::Circle(circle) if circle.radius == 0.0 => Ok(None),
        ColliderShape::Circle(circle) => {
            let radius = Vec2::splat(circle.radius);
            Aabb::new(origin - radius, origin + radius)
                .map(Some)
                .ok_or(CollisionErrorKind::NonFiniteBounds)
        }
        ColliderShape::Rectangle(rectangle) => {
            if !rectangle.min.is_finite()
                || !rectangle.max.is_finite()
                || rectangle.min.x > rectangle.max.x
                || rectangle.min.y > rectangle.max.y
            {
                return Err(CollisionErrorKind::InvalidRectangleBounds);
            }
            if rectangle.min.x == rectangle.max.x || rectangle.min.y == rectangle.max.y {
                return Ok(None);
            }
            rectangle_aabb(*rectangle, origin)
                .map(Some)
                .ok_or(CollisionErrorKind::NonFiniteBounds)
        }
        ColliderShape::Cells(cells) => {
            let Some(aabb) = cells_aabb(cells, origin) else {
                return if cells.is_empty() {
                    Ok(None)
                } else {
                    Err(CollisionErrorKind::NonFiniteBounds)
                };
            };
            Ok(Some(aabb))
        }
    }
}

fn circle_circle(a: Circle, a_origin: Vec2, b: Circle, b_origin: Vec2) -> bool {
    if !valid_circle(a) || !valid_circle(b) || !a_origin.is_finite() || !b_origin.is_finite() {
        return false;
    }

    let radius = a.radius + b.radius;
    (a_origin - b_origin).length_squared() < radius * radius
}

fn circle_rectangle(circle: Circle, center: Vec2, rectangle: Rectangle, origin: Vec2) -> bool {
    if !valid_circle(circle) || !center.is_finite() {
        return false;
    }
    let Some(rect) = rectangle_aabb(rectangle, origin) else {
        return false;
    };

    let closest = center.clamp(rect.min, rect.max);
    center.distance_squared(closest) < circle.radius * circle.radius
}

fn rectangle_rectangle(a: Rectangle, a_origin: Vec2, b: Rectangle, b_origin: Vec2) -> bool {
    let (Some(a), Some(b)) = (rectangle_aabb(a, a_origin), rectangle_aabb(b, b_origin)) else {
        return false;
    };
    a.overlaps(b)
}

fn rectangle_aabb(rectangle: Rectangle, origin: Vec2) -> Option<Aabb> {
    if !origin.is_finite() || !rectangle.min.is_finite() || !rectangle.max.is_finite() {
        return None;
    }
    Aabb::new(origin + rectangle.min, origin + rectangle.max)
}

fn cells_cells(a: &Cells, a_origin: Vec2, b: &Cells, b_origin: Vec2) -> bool {
    if a.is_empty() || b.is_empty() || !a_origin.is_finite() || !b_origin.is_finite() {
        return false;
    }

    let a_origin = Vec2i::from(a_origin);
    let b_origin = Vec2i::from(b_origin);
    let (scan, lookup, scan_origin, lookup_origin) = if a.len() <= b.len() {
        (a, b, a_origin, b_origin)
    } else {
        (b, a, b_origin, a_origin)
    };

    let delta_x = i64::from(scan_origin.x) - i64::from(lookup_origin.x);
    let delta_y = i64::from(scan_origin.y) - i64::from(lookup_origin.y);
    scan.cells().iter().any(|cell| {
        let x = i64::from(cell.x) + delta_x;
        let y = i64::from(cell.y) + delta_y;
        i32::try_from(x)
            .ok()
            .zip(i32::try_from(y).ok())
            .is_some_and(|(x, y)| lookup.contains(Vec2i::new(x, y)))
    })
}

fn circle_cells(circle: Circle, circle_origin: Vec2, cells: &Cells, cells_origin: Vec2) -> bool {
    if !valid_circle(circle) || !circle_origin.is_finite() || !cells_origin.is_finite() {
        return false;
    }
    let cells_origin = Vec2::from(Vec2i::from(cells_origin));
    cells.cells().iter().any(|cell| {
        let min = cells_origin + Vec2::from(*cell);
        circle_rectangle(
            circle,
            circle_origin,
            Rectangle::new(min, min + Vec2::ONE),
            Vec2::ZERO,
        )
    })
}

fn rectangle_cells(
    rectangle: Rectangle,
    rectangle_origin: Vec2,
    cells: &Cells,
    cells_origin: Vec2,
) -> bool {
    let Some(rectangle) = rectangle_aabb(rectangle, rectangle_origin) else {
        return false;
    };
    if !cells_origin.is_finite() {
        return false;
    }
    let cells_origin = Vec2::from(Vec2i::from(cells_origin));
    cells.cells().iter().any(|cell| {
        let min = cells_origin + Vec2::from(*cell);
        Aabb::new(min, min + Vec2::ONE).is_some_and(|cell| rectangle.overlaps(cell))
    })
}

fn cells_aabb(cells: &Cells, origin: Vec2) -> Option<Aabb> {
    let first = *cells.cells().first()?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x, first.y);
    for cell in &cells.cells()[1..] {
        min_x = min_x.min(cell.x);
        min_y = min_y.min(cell.y);
        max_x = max_x.max(cell.x);
        max_y = max_y.max(cell.y);
    }

    let origin = Vec2::from(Vec2i::from(origin));
    Aabb::new(
        origin + Vec2::new(min_x as f32, min_y as f32),
        origin + Vec2::new(max_x as f32 + 1.0, max_y as f32 + 1.0),
    )
}

fn valid_circle(circle: Circle) -> bool {
    circle.radius.is_finite() && circle.radius > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(min: Vec2, max: Vec2) -> ColliderShape {
        ColliderShape::Rectangle(Rectangle::new(min, max))
    }

    fn circle(radius: f32) -> ColliderShape {
        ColliderShape::Circle(Circle::new(radius))
    }

    fn cells(positions: &[Vec2i]) -> ColliderShape {
        ColliderShape::Cells(Cells::new(positions))
    }

    #[test]
    fn detects_all_shape_combinations_symmetrically() {
        let shapes = [
            circle(1.0),
            rect(Vec2::ZERO, Vec2::splat(1.0)),
            cells(&[Vec2i::new(0, 0)]),
        ];
        for a in &shapes {
            for b in &shapes {
                assert!(colliders_intersect(a, Vec2::ZERO, b, Vec2::new(0.25, 0.25)));
                assert_eq!(
                    colliders_intersect(a, Vec2::ZERO, b, Vec2::new(0.25, 0.25)),
                    colliders_intersect(b, Vec2::new(0.25, 0.25), a, Vec2::ZERO),
                );
            }
        }
    }

    #[test]
    fn touching_boundaries_do_not_overlap() {
        assert!(!colliders_intersect(
            &circle(1.0),
            Vec2::ZERO,
            &circle(1.0),
            Vec2::new(2.0, 0.0),
        ));
        assert!(!colliders_intersect(
            &rect(Vec2::ZERO, Vec2::ONE),
            Vec2::ZERO,
            &rect(Vec2::ZERO, Vec2::ONE),
            Vec2::X,
        ));
        assert!(!colliders_intersect(
            &cells(&[Vec2i::new(0, 0)]),
            Vec2::ZERO,
            &cells(&[Vec2i::new(0, 0)]),
            Vec2::X,
        ));
    }

    #[test]
    fn cell_origins_are_floored_and_invalid_shapes_do_not_collide() {
        assert!(!colliders_intersect(
            &cells(&[Vec2i::new(0, 0)]),
            Vec2::new(0.9, 0.9),
            &cells(&[Vec2i::new(0, 0)]),
            Vec2::new(1.1, 0.9),
        ));
        assert!(!colliders_intersect(
            &circle(0.0),
            Vec2::ZERO,
            &rect(Vec2::ZERO, Vec2::ONE),
            Vec2::ZERO,
        ));
        assert!(!colliders_intersect(
            &rect(Vec2::ONE, Vec2::ZERO),
            Vec2::ZERO,
            &rect(Vec2::ZERO, Vec2::ONE),
            Vec2::ZERO,
        ));
    }
}
