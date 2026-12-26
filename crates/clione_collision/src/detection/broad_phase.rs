use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

use clione_core::Vec2i;

use crate::detection::{Bounds, ColliderProxy};

const MAX_CELLS_PER_COLLIDER: u64 = 4096;

/// Indices of two colliders whose filters match and whose bounds overlap.
pub(crate) type Candidate = (usize, usize);

#[derive(Clone, Copy)]
struct CellRange {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
    count: u64,
}

/// A small multiplicative hasher for grid coordinates.
///
/// The keys are not attacker-controlled hash-table inputs, so the default
/// hasher's collision resistance is not worth its cost for every occupied cell.
#[derive(Default)]
struct CellHasher(u64);

impl Hasher for CellHasher {
    fn finish(&self) -> u64 {
        // The strongest bits of a product are the high ones, while hash tables
        // select buckets with the low ones.
        self.0.rotate_left(26)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u32(u32::from(byte));
        }
    }

    fn write_u32(&mut self, value: u32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(value)).wrapping_mul(0xf135_7aea_2e62_a9c5);
    }

    fn write_i32(&mut self, value: i32) {
        self.write_u32(value as u32);
    }
}

type Grid = HashMap<Vec2i, Vec<usize>, BuildHasherDefault<CellHasher>>;

/// A spatial hash whose buffers are reused between updates.
#[derive(Default)]
pub(crate) struct BroadPhase {
    grid: Grid,
    bucket_pool: Vec<Vec<usize>>,
    /// Grid cells covered by each collider, or `None` for oversized colliders.
    ranges: Vec<Option<CellRange>>,
    oversized: Vec<usize>,
    candidates: Vec<Candidate>,
}

impl BroadPhase {
    /// Finds every candidate pair exactly once, in no particular order.
    pub fn update(&mut self, colliders: &[ColliderProxy], cell_size: f32) -> &[Candidate] {
        let Self {
            grid,
            bucket_pool,
            ranges,
            oversized,
            candidates,
        } = self;
        for (_, mut bucket) in grid.drain() {
            bucket.clear();
            bucket_pool.push(bucket);
        }
        ranges.clear();
        oversized.clear();
        candidates.clear();

        for (index, collider) in colliders.iter().enumerate() {
            let range = cell_range(collider.shape.bounds, cell_size)
                .filter(|range| range.count <= MAX_CELLS_PER_COLLIDER);
            ranges.push(range);
            let Some(range) = range else {
                oversized.push(index);
                continue;
            };
            for x in range.min_x..=range.max_x {
                for y in range.min_y..=range.max_y {
                    grid.entry(Vec2i::new(x, y))
                        .or_insert_with(|| bucket_pool.pop().unwrap_or_default())
                        .push(index);
                }
            }
        }

        for (cell, bucket) in grid.iter() {
            for (position, &first) in bucket.iter().enumerate() {
                for &second in &bucket[position + 1..] {
                    if is_candidate(&colliders[first], &colliders[second])
                        && is_first_shared_cell(*cell, ranges[first], ranges[second])
                    {
                        candidates.push((first, second));
                    }
                }
            }
        }

        for &large in oversized.iter() {
            for other in 0..colliders.len() {
                // A pair of oversized colliders is visited from both sides.
                let is_duplicate = ranges[other].is_none() && other <= large;
                if !is_duplicate && is_candidate(&colliders[large], &colliders[other]) {
                    candidates.push((large, other));
                }
            }
        }
        candidates
    }
}

fn is_candidate(a: &ColliderProxy, b: &ColliderProxy) -> bool {
    a.shape.bounds.overlaps(b.shape.bounds) && a.filter.allows(b.filter)
}

/// Returns whether `cell` is the minimum corner of the cells shared by two colliders.
///
/// Reporting a pair only from that cell avoids a set for removing duplicates.
fn is_first_shared_cell(cell: Vec2i, a: Option<CellRange>, b: Option<CellRange>) -> bool {
    a.zip(b)
        .is_some_and(|(a, b)| cell.x == a.min_x.max(b.min_x) && cell.y == a.min_y.max(b.min_y))
}

fn cell_range(bounds: Bounds, cell_size: f32) -> Option<CellRange> {
    let min_x = (bounds.min.x / cell_size).floor();
    let min_y = (bounds.min.y / cell_size).floor();
    let max_x = (bounds.max.x / cell_size).ceil() - 1.0;
    let max_y = (bounds.max.y / cell_size).ceil() - 1.0;
    let min_x = grid_coordinate(min_x)?;
    let min_y = grid_coordinate(min_y)?;
    let max_x = grid_coordinate(max_x)?;
    let max_y = grid_coordinate(max_y)?;
    if min_x > max_x || min_y > max_y {
        return None;
    }

    let width = i64::from(max_x) - i64::from(min_x) + 1;
    let height = i64::from(max_y) - i64::from(min_y) + 1;
    let count = u64::try_from(width.checked_mul(height)?).ok()?;
    Some(CellRange {
        min_x,
        min_y,
        max_x,
        max_y,
        count,
    })
}

fn grid_coordinate(value: f32) -> Option<i32> {
    if !value.is_finite() || value < i32::MIN as f32 || value >= (i32::MAX as f32) + 1.0 {
        None
    } else {
        Some(value as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clione_core::{Entity, Vec2, World};

    use crate::{
        CollisionFilter, CollisionLayer, CollisionLayers,
        detection::{WorldShape, geometry::Geometry},
    };

    fn proxy(
        entity: Entity,
        min: Vec2,
        max: Vec2,
        filter: CollisionFilter,
    ) -> ColliderProxy<'static> {
        ColliderProxy {
            entity,
            shape: WorldShape {
                bounds: Bounds::new(min, max).unwrap(),
                geometry: Geometry::Aabb,
            },
            filter,
        }
    }

    fn sorted(candidates: &[Candidate]) -> Vec<Candidate> {
        let mut candidates: Vec<_> = candidates
            .iter()
            .map(|&(a, b)| (a.min(b), a.max(b)))
            .collect();
        candidates.sort_unstable();
        candidates
    }

    #[test]
    fn candidates_match_an_exhaustive_search_without_duplicates() {
        let entity = World::new().spawn();
        let mut seed = 7_u32;
        let mut random = |max: f32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            max * ((seed >> 8) as f32 / 16_777_216.0)
        };
        let colliders: Vec<_> = (0..300)
            .map(|index| {
                let min = Vec2::new(random(60.0) - 30.0, random(60.0) - 30.0);
                // Include several colliders that exceed the cell limit.
                let scale = if index % 60 == 0 { 100.0 } else { 5.0 };
                let size = Vec2::new(random(scale) + 0.1, random(scale) + 0.1);
                proxy(entity, min, min + size, CollisionFilter::default())
            })
            .collect();
        let mut expected = Vec::new();
        for a in 0..colliders.len() {
            for b in a + 1..colliders.len() {
                if colliders[a]
                    .shape
                    .bounds
                    .overlaps(colliders[b].shape.bounds)
                {
                    expected.push((a, b));
                }
            }
        }

        let mut broad_phase = BroadPhase::default();
        for cell_size in [0.5, 1.0, 7.0] {
            assert_eq!(sorted(broad_phase.update(&colliders, cell_size)), expected);
        }
        assert_eq!(sorted(broad_phase.update(&colliders, 0.5)), expected);
        assert!(broad_phase.oversized.len() > 1);
    }

    #[test]
    fn bucket_storage_is_reused() {
        let entity = World::new().spawn();
        let filter = CollisionFilter::default();
        let colliders = [
            proxy(entity, Vec2::ZERO, Vec2::splat(2.0), filter),
            proxy(entity, Vec2::splat(0.5), Vec2::splat(1.5), filter),
            proxy(entity, Vec2::splat(4.0), Vec2::splat(5.0), filter),
        ];
        let mut broad_phase = BroadPhase::default();
        assert_eq!(sorted(broad_phase.update(&colliders, 1.0)), [(0, 1)]);
        let capacity: usize = broad_phase.grid.values().map(Vec::capacity).sum();
        assert_eq!(sorted(broad_phase.update(&colliders, 1.0)), [(0, 1)]);
        assert_eq!(
            capacity,
            broad_phase.grid.values().map(Vec::capacity).sum::<usize>()
        );
    }

    #[test]
    fn filters_apply_to_oversized_colliders() {
        let entity = World::new().spawn();
        let filter = |layer, filters| CollisionFilter {
            membership: CollisionLayer::new(layer).into(),
            filters,
        };
        let colliders = [
            proxy(
                entity,
                Vec2::splat(-100.0),
                Vec2::splat(100.0),
                filter(0, CollisionLayers::ALL),
            ),
            proxy(
                entity,
                Vec2::ZERO,
                Vec2::ONE,
                filter(1, CollisionLayers::ALL),
            ),
            proxy(
                entity,
                Vec2::ZERO,
                Vec2::ONE,
                filter(1, CollisionLayers::NONE),
            ),
        ];
        assert_eq!(
            sorted(BroadPhase::default().update(&colliders, 1.0)),
            [(0, 1)]
        );
    }
}
