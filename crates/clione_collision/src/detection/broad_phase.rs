use std::collections::{HashMap, HashSet};

use clione_core::Vec2i;

use crate::detection::{Aabb, ColliderProxy};

const MAX_CELLS_PER_COLLIDER: u64 = 4096;

#[derive(Clone, Copy)]
struct CellRange {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
    count: u64,
}

pub(crate) fn generate_candidates(
    colliders: &[ColliderProxy],
    cell_size: f32,
    grid: &mut HashMap<Vec2i, Vec<usize>>,
    bucket_pool: &mut Vec<Vec<usize>>,
    oversized: &mut Vec<usize>,
    candidates: &mut HashSet<(usize, usize)>,
) {
    for (_, mut bucket) in grid.drain() {
        bucket.clear();
        bucket_pool.push(bucket);
    }
    oversized.clear();
    candidates.clear();

    for (index, collider) in colliders.iter().enumerate() {
        let Some(range) = cell_range(collider.aabb, cell_size) else {
            oversized.push(index);
            continue;
        };
        if range.count > MAX_CELLS_PER_COLLIDER {
            oversized.push(index);
            continue;
        }

        for x in range.min_x..=range.max_x {
            for y in range.min_y..=range.max_y {
                let cell = Vec2i::new(x, y);
                let bucket = grid
                    .entry(cell)
                    .or_insert_with(|| bucket_pool.pop().unwrap_or_default());
                bucket.push(index);
            }
        }
    }

    for bucket in grid.values() {
        for first in 0..bucket.len() {
            for second in first + 1..bucket.len() {
                add_candidate(colliders, bucket[first], bucket[second], candidates);
            }
        }
    }

    for &large_index in oversized.iter() {
        for other_index in 0..colliders.len() {
            if other_index != large_index {
                add_candidate(colliders, large_index, other_index, candidates);
            }
        }
    }
}

fn add_candidate(
    colliders: &[ColliderProxy],
    first: usize,
    second: usize,
    candidates: &mut HashSet<(usize, usize)>,
) {
    if first == second || !colliders[first].filter.allows(colliders[second].filter) {
        return;
    }
    candidates.insert(if first < second {
        (first, second)
    } else {
        (second, first)
    });
}

fn cell_range(aabb: Aabb, cell_size: f32) -> Option<CellRange> {
    let min_x = (aabb.min.x / cell_size).floor();
    let min_y = (aabb.min.y / cell_size).floor();
    let max_x = (aabb.max.x / cell_size).ceil() - 1.0;
    let max_y = (aabb.max.y / cell_size).ceil() - 1.0;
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

    use crate::{CollisionFilter, CollisionLayer, CollisionLayers};

    fn proxy(entity: Entity, aabb: Aabb, filter: CollisionFilter) -> ColliderProxy {
        ColliderProxy {
            entity,
            origin: Vec2::ZERO,
            aabb,
            filter,
        }
    }

    #[test]
    fn spatial_hash_deduplicates_candidates_and_reuses_bucket_storage() {
        let mut world = World::new();
        let entities = [world.spawn(), world.spawn(), world.spawn()];
        let all = CollisionFilter::default();
        let colliders = [
            proxy(
                entities[0],
                Aabb::new(Vec2::ZERO, Vec2::splat(2.0)).unwrap(),
                all,
            ),
            proxy(
                entities[1],
                Aabb::new(Vec2::splat(0.5), Vec2::splat(1.5)).unwrap(),
                all,
            ),
            proxy(
                entities[2],
                Aabb::new(Vec2::splat(4.0), Vec2::splat(5.0)).unwrap(),
                all,
            ),
        ];
        let mut grid = HashMap::new();
        let mut pool = Vec::new();
        let mut oversized = Vec::new();
        let mut candidates = HashSet::new();

        generate_candidates(
            &colliders,
            1.0,
            &mut grid,
            &mut pool,
            &mut oversized,
            &mut candidates,
        );
        assert_eq!(candidates, HashSet::from([(0, 1)]));
        let allocated_buckets: usize = grid.values().map(Vec::capacity).sum();

        generate_candidates(
            &colliders,
            1.0,
            &mut grid,
            &mut pool,
            &mut oversized,
            &mut candidates,
        );
        assert_eq!(candidates, HashSet::from([(0, 1)]));
        assert_eq!(
            allocated_buckets,
            grid.values().map(Vec::capacity).sum::<usize>()
        );
    }

    #[test]
    fn oversized_colliders_and_filters_are_handled() {
        let mut world = World::new();
        let entities = [world.spawn(), world.spawn(), world.spawn()];
        let layer_a = CollisionLayer::new(0);
        let layer_b = CollisionLayer::new(1);
        let colliders = [
            proxy(
                entities[0],
                Aabb::new(Vec2::splat(-100.0), Vec2::splat(100.0)).unwrap(),
                CollisionFilter {
                    membership: layer_a.into(),
                    filters: CollisionLayers::ALL,
                },
            ),
            proxy(
                entities[1],
                Aabb::new(Vec2::ZERO, Vec2::ONE).unwrap(),
                CollisionFilter {
                    membership: layer_b.into(),
                    filters: CollisionLayers::ALL,
                },
            ),
            proxy(
                entities[2],
                Aabb::new(Vec2::ZERO, Vec2::ONE).unwrap(),
                CollisionFilter {
                    membership: layer_b.into(),
                    filters: CollisionLayers::NONE,
                },
            ),
        ];
        let mut candidates = HashSet::new();
        generate_candidates(
            &colliders,
            1.0,
            &mut HashMap::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut candidates,
        );
        assert_eq!(candidates, HashSet::from([(0, 1)]));
    }

    #[test]
    fn configured_cell_size_changes_spatial_partitioning() {
        let mut world = World::new();
        let a = world.spawn();
        let b = world.spawn();
        let colliders = [
            proxy(
                a,
                Aabb::new(Vec2::splat(0.1), Vec2::splat(0.2)).unwrap(),
                CollisionFilter::default(),
            ),
            proxy(
                b,
                Aabb::new(Vec2::splat(0.8), Vec2::splat(0.9)).unwrap(),
                CollisionFilter::default(),
            ),
        ];
        let mut candidates = HashSet::new();
        generate_candidates(
            &colliders,
            1.0,
            &mut HashMap::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut candidates,
        );
        assert_eq!(candidates, HashSet::from([(0, 1)]));

        generate_candidates(
            &colliders,
            0.25,
            &mut HashMap::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut candidates,
        );
        assert!(candidates.is_empty());
    }
}
