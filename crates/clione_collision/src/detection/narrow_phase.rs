use clione_core::{Vec2, Vec2i};

use crate::{
    Cells, ColliderShape,
    detection::{
        Bounds, WorldShape,
        geometry::{Geometry, OrientedBox},
    },
};

/// Tests whether two shapes overlap with positive area.
///
/// The supplied origins are world-space positions. Rectangles are rotated by
/// their own [`rotation`](crate::Rectangle::rotation) only; add the rotation of
/// an entity to that field to include it.
pub fn colliders_intersect(
    a: &ColliderShape,
    a_origin: Vec2,
    b: &ColliderShape,
    b_origin: Vec2,
) -> bool {
    let (Ok(Some(a)), Ok(Some(b))) = (
        WorldShape::new(a, a_origin, Vec2::X),
        WorldShape::new(b, b_origin, Vec2::X),
    ) else {
        return false;
    };
    a.bounds.overlaps(b.bounds) && world_shapes_intersect(&a, &b)
}

/// Tests two shapes whose bounds are already known to overlap.
pub(crate) fn world_shapes_intersect(a: &WorldShape, b: &WorldShape) -> bool {
    use Geometry::{Aabb, Cells, Circle, OrientedBox};

    match (a.geometry, b.geometry) {
        (Aabb, Aabb) => true,
        (
            Circle {
                center: a_center,
                radius: a_radius,
            },
            Circle {
                center: b_center,
                radius: b_radius,
            },
        ) => {
            let radius = a_radius + b_radius;
            a_center.distance_squared(b_center) < radius * radius
        }
        (Circle { center, radius }, Aabb) => circle_bounds(center, radius, b.bounds),
        (Aabb, Circle { center, radius }) => circle_bounds(center, radius, a.bounds),
        (Circle { center, radius }, OrientedBox(oriented))
        | (OrientedBox(oriented), Circle { center, radius }) => {
            circle_oriented(center, radius, &oriented)
        }
        (Circle { center, radius }, Cells { cells, origin })
        | (Cells { cells, origin }, Circle { center, radius }) => {
            any_cell(cells, origin, |cell| circle_bounds(center, radius, cell))
        }
        (OrientedBox(oriented), Aabb) => {
            OrientedAxes::new(&oriented, half_size(b.bounds)).overlaps(b.bounds.center())
        }
        (Aabb, OrientedBox(oriented)) => {
            OrientedAxes::new(&oriented, half_size(a.bounds)).overlaps(a.bounds.center())
        }
        (OrientedBox(a), OrientedBox(b)) => oriented_oriented(&a, &b),
        (OrientedBox(oriented), Cells { cells, origin }) => {
            oriented_cells(a.bounds, &oriented, cells, origin)
        }
        (Cells { cells, origin }, OrientedBox(oriented)) => {
            oriented_cells(b.bounds, &oriented, cells, origin)
        }
        (Aabb, Cells { cells, origin }) => any_cell(cells, origin, |cell| a.bounds.overlaps(cell)),
        (Cells { cells, origin }, Aabb) => any_cell(cells, origin, |cell| b.bounds.overlaps(cell)),
        (
            Cells {
                cells: a_cells,
                origin: a_origin,
            },
            Cells {
                cells: b_cells,
                origin: b_origin,
            },
        ) => cells_cells(a_cells, a_origin, b_cells, b_origin),
    }
}

fn half_size(bounds: Bounds) -> Vec2 {
    (bounds.max - bounds.min) * 0.5
}

fn circle_bounds(center: Vec2, radius: f32, bounds: Bounds) -> bool {
    let closest = center.clamp(bounds.min, bounds.max);
    center.distance_squared(closest) < radius * radius
}

fn circle_oriented(center: Vec2, radius: f32, oriented: &OrientedBox) -> bool {
    let delta = center - oriented.center;
    // By symmetry, only the distance outside each pair of sides matters.
    let local = Vec2::new(
        delta.dot(oriented.axis),
        delta.dot(oriented.axis.perpendicular()),
    );
    let outside = (local.abs() - oriented.half_size).max(Vec2::ZERO);
    outside.length_squared() < radius * radius
}

/// The separating-axis test between a rotated box and axis-aligned boxes of one size.
///
/// The world axes are already covered by the bounds check, which leaves the two
/// axes of the rotated box. The projected extents are shared by every box tested.
struct OrientedAxes {
    center: Vec2,
    axis: Vec2,
    extent: Vec2,
}

impl OrientedAxes {
    fn new(oriented: &OrientedBox, other_half_size: Vec2) -> Self {
        let axis_abs = oriented.axis.abs();
        Self {
            center: oriented.center,
            axis: oriented.axis,
            extent: Vec2::new(
                oriented.half_size.x + axis_abs.dot(other_half_size),
                oriented.half_size.y
                    + axis_abs.y * other_half_size.x
                    + axis_abs.x * other_half_size.y,
            ),
        }
    }

    fn overlaps(&self, other_center: Vec2) -> bool {
        let delta = other_center - self.center;
        delta.dot(self.axis).abs() < self.extent.x
            && delta.dot(self.axis.perpendicular()).abs() < self.extent.y
    }
}

fn oriented_oriented(a: &OrientedBox, b: &OrientedBox) -> bool {
    let delta = b.center - a.center;
    // Both axis pairs are perpendicular, so the relative rotation needs only
    // these two products.
    let cos = a.axis.dot(b.axis).abs();
    let sin = a.axis.cross(b.axis).abs();
    let separated = |axis: Vec2, own: Vec2, other: Vec2| {
        delta.dot(axis).abs() >= own.x + other.x * cos + other.y * sin
            || delta.dot(axis.perpendicular()).abs() >= own.y + other.x * sin + other.y * cos
    };
    !separated(a.axis, a.half_size, b.half_size) && !separated(b.axis, b.half_size, a.half_size)
}

fn oriented_cells(bounds: Bounds, oriented: &OrientedBox, cells: &Cells, origin: Vec2i) -> bool {
    let axes = OrientedAxes::new(oriented, Vec2::splat(0.5));
    any_cell(cells, origin, |cell| {
        bounds.overlaps(cell) && axes.overlaps(cell.center())
    })
}

/// Tests the world-space bounds of every cell.
fn any_cell(cells: &Cells, origin: Vec2i, mut test: impl FnMut(Bounds) -> bool) -> bool {
    let origin = Vec2::from(origin);
    cells.cells().iter().any(|cell| {
        let min = origin + Vec2::from(*cell);
        test(Bounds {
            min,
            max: min + Vec2::ONE,
        })
    })
}

fn cells_cells(a: &Cells, a_origin: Vec2i, b: &Cells, b_origin: Vec2i) -> bool {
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

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

    use super::*;
    use crate::{Aabb, Circle, Rectangle};

    fn aabb(min: Vec2, max: Vec2) -> ColliderShape {
        ColliderShape::Aabb(Aabb::new(min, max))
    }

    fn rect(width: f32, height: f32, rotation: f32) -> ColliderShape {
        ColliderShape::Rectangle(Rectangle::new(Vec2::new(width, height)).with_rotation(rotation))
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
            aabb(Vec2::ZERO, Vec2::splat(1.0)),
            rect(1.0, 1.0, 0.0),
            rect(1.0, 1.0, 0.5),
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
            &aabb(Vec2::ZERO, Vec2::ONE),
            Vec2::ZERO,
            &aabb(Vec2::ZERO, Vec2::ONE),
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
            &aabb(Vec2::ZERO, Vec2::ONE),
            Vec2::ZERO,
        ));
        assert!(!colliders_intersect(
            &aabb(Vec2::ONE, Vec2::ZERO),
            Vec2::ZERO,
            &aabb(Vec2::ZERO, Vec2::ONE),
            Vec2::ZERO,
        ));
    }

    #[test]
    fn rectangles_rotate_around_their_center() {
        let target = circle(0.25);
        let hits = |rotation, x, y| {
            colliders_intersect(
                &rect(4.0, 1.0, rotation),
                Vec2::ZERO,
                &target,
                Vec2::new(x, y),
            )
        };
        assert!(hits(0.0, 1.9, 0.0) && !hits(0.0, 0.0, 1.9));
        assert!(!hits(FRAC_PI_2, 1.9, 0.0) && hits(FRAC_PI_2, 0.0, 1.9));
        assert!(hits(FRAC_PI_4, 1.3, 1.3) && !hits(FRAC_PI_4, 1.3, -1.3));
    }

    #[test]
    fn overlapping_bounds_are_not_enough_for_rotated_rectangles() {
        let diamond = rect(2.0, 2.0, FRAC_PI_4);
        let corner = Vec2::splat(1.25);
        for other in [
            rect(1.0, 1.0, 0.0),
            aabb(Vec2::splat(-0.5), Vec2::splat(0.5)),
            circle(0.4),
        ] {
            assert!(!colliders_intersect(&diamond, Vec2::ZERO, &other, corner));
            assert!(colliders_intersect(
                &diamond,
                Vec2::ZERO,
                &other,
                Vec2::splat(0.9)
            ));
        }
        let cell = cells(&[Vec2i::new(0, 0)]);
        assert!(!colliders_intersect(
            &diamond,
            Vec2::splat(-0.8),
            &cell,
            Vec2::ZERO
        ));
        assert!(colliders_intersect(
            &diamond,
            Vec2::splat(-0.6),
            &cell,
            Vec2::ZERO
        ));
    }

    #[test]
    fn right_angle_rotations_keep_exact_boundaries() {
        for turns in 0..8 {
            let rectangle = rect(20.0, 20.0, turns as f32 * FRAC_PI_2);
            assert!(!colliders_intersect(
                &rectangle,
                Vec2::ZERO,
                &rectangle,
                Vec2::new(20.0, 0.0)
            ));
        }
    }

    #[test]
    fn invalid_rectangles_do_not_collide() {
        for invalid in [
            rect(0.0, 1.0, 0.0),
            rect(-1.0, 1.0, 0.0),
            rect(f32::NAN, 1.0, 0.0),
            rect(1.0, 1.0, f32::INFINITY),
        ] {
            assert!(!colliders_intersect(
                &invalid,
                Vec2::ZERO,
                &circle(5.0),
                Vec2::ZERO
            ));
        }
    }

    /// Overlap area computed by clipping one convex polygon with the other.
    fn clipped_area(subject: [Vec2; 4], clip: [Vec2; 4]) -> f32 {
        let mut polygon = subject.to_vec();
        for index in 0..4 {
            let (start, end) = (clip[index], clip[(index + 1) % 4]);
            let side = |point: Vec2| (end - start).cross(point - start);
            let input = std::mem::take(&mut polygon);
            for (i, &current) in input.iter().enumerate() {
                let previous = input[(i + input.len() - 1) % input.len()];
                let (from, to) = (side(previous), side(current));
                if (from >= 0.0) != (to >= 0.0) {
                    polygon.push(previous.lerp(current, from / (from - to)));
                }
                if to >= 0.0 {
                    polygon.push(current);
                }
            }
        }
        let doubled: f32 = (0..polygon.len())
            .map(|i| polygon[i].cross(polygon[(i + 1) % polygon.len()]))
            .sum();
        doubled * 0.5
    }

    fn corners(center: Vec2, size: Vec2, rotation: f32) -> [Vec2; 4] {
        let x = Vec2::new(rotation.cos(), rotation.sin()) * (size.x * 0.5);
        let y = Vec2::new(-rotation.sin(), rotation.cos()) * (size.y * 0.5);
        [
            center - x - y,
            center + x - y,
            center + x + y,
            center - x + y,
        ]
    }

    #[test]
    fn rotated_boxes_match_polygon_clipping() {
        let mut seed = 1_u32;
        let mut random = |min: f32, max: f32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            min + (max - min) * ((seed >> 8) as f32 / 16_777_216.0)
        };
        let mut outcomes = [0; 2];
        for _ in 0..5_000 {
            let a_size = Vec2::new(random(0.5, 6.0), random(0.5, 6.0));
            let b_size = Vec2::new(random(0.5, 6.0), random(0.5, 6.0));
            let (a_rotation, b_rotation) = (random(-TAU, TAU), random(-TAU, TAU));
            let position = Vec2::new(random(-6.0, 6.0), random(-6.0, 6.0));
            let a = rect(a_size.x, a_size.y, a_rotation);

            let others = [
                (
                    rect(b_size.x, b_size.y, b_rotation),
                    position,
                    position,
                    b_size,
                    b_rotation,
                ),
                (
                    aabb(b_size * -0.5, b_size * 0.5),
                    position,
                    position,
                    b_size,
                    0.0,
                ),
                (
                    cells(&[Vec2i::new(0, 0)]),
                    position,
                    Vec2::from(Vec2i::from(position)) + Vec2::splat(0.5),
                    Vec2::ONE,
                    0.0,
                ),
            ];
            for (b, origin, center, size, rotation) in others {
                let other = corners(center, size, rotation);
                let overlaps_when_resized = |delta: f32| {
                    let size = a_size + Vec2::splat(delta);
                    clipped_area(corners(Vec2::ZERO, size, a_rotation), other) > 0.0
                };
                // Skip near-touching cases, which depend on rounding.
                let expected = overlaps_when_resized(0.01);
                if expected != overlaps_when_resized(-0.01) {
                    continue;
                }
                outcomes[usize::from(expected)] += 1;
                assert_eq!(
                    colliders_intersect(&a, Vec2::ZERO, &b, origin),
                    expected,
                    "{a:?} {b:?} at {origin:?}"
                );
                assert_eq!(colliders_intersect(&b, origin, &a, Vec2::ZERO), expected);
            }
        }
        assert!(outcomes.iter().all(|&count| count > 1_000));
    }
}
