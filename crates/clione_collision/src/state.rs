use std::collections::{HashMap, HashSet};

use clione_core::{GlobalTransform, Parent, Query, Transform, Vec2};

#[cfg(feature = "parallel")]
use rayon::prelude::*;

use crate::{
    Collider, ColliderShape, CollisionContext, CollisionError, CollisionEvent, CollisionPair,
    ParallelCollisionConfig, SpatialHashConfig,
    detection::{ColliderProxy, colliders_intersect, generate_candidates, shape_aabb},
};

/// Persistent collision data maintained by [`CollisionPlugin`](crate::CollisionPlugin).
#[derive(Default)]
pub struct CollisionState {
    previous: HashMap<CollisionPair, CollisionContext>,
    current: HashMap<CollisionPair, CollisionContext>,
    colliders: Vec<ColliderProxy>,
    spatial_hash: HashMap<clione_core::Vec2i, Vec<usize>>,
    bucket_pool: Vec<Vec<usize>>,
    oversized: Vec<usize>,
    candidates: HashSet<(usize, usize)>,
    #[cfg(feature = "parallel")]
    candidate_list: Vec<(usize, usize)>,
    #[cfg(feature = "parallel")]
    parallel_results: Vec<Option<(CollisionPair, CollisionContext)>>,
    pub(crate) pending_events: Vec<CollisionEvent>,
    pub(crate) pending_errors: Vec<CollisionError>,
}

impl CollisionState {
    /// Returns the number of currently active collision pairs.
    pub fn collision_count(&self) -> usize {
        self.previous.len()
    }

    /// Returns whether the given pair is currently colliding.
    pub fn is_colliding(&self, pair: CollisionPair) -> bool {
        CollisionPair::new(pair.a, pair.b).is_some_and(|pair| self.previous.contains_key(&pair))
    }

    /// Iterates over the collision pairs active after the most recent update.
    pub fn collisions(&self) -> impl Iterator<Item = &CollisionPair> {
        self.previous.keys()
    }

    pub(crate) fn update<'world>(
        &mut self,
        collider_query: &Query<'world, &'world Collider>,
        global_query: &Query<'world, &'world GlobalTransform>,
        transform_query: &Query<'world, &'world Transform>,
        parent_query: &Query<'world, &'world Parent>,
        spatial_hash_config: SpatialHashConfig,
        _parallel_config: ParallelCollisionConfig,
    ) {
        self.colliders.clear();
        self.pending_errors.clear();
        for (entity, collider) in collider_query.iter() {
            let local_origin = transform_query.get(entity).map(|t| t.translation);
            let global_origin = global_query.get(entity).map(GlobalTransform::translation);
            let entity_origin = if parent_query.get(entity).is_some() {
                global_origin.or(local_origin)
            } else {
                local_origin.or(global_origin)
            }
            .unwrap_or(Vec2::ZERO);
            let origin = entity_origin + collider.offset;
            let aabb = match shape_aabb(&collider.shape, origin) {
                Ok(Some(aabb)) => aabb,
                Ok(None) => continue,
                Err(kind) => {
                    self.pending_errors.push(CollisionError { entity, kind });
                    continue;
                }
            };
            self.colliders.push(ColliderProxy {
                entity,
                origin,
                aabb,
                filter: collider.filter,
            });
        }

        generate_candidates(
            &self.colliders,
            spatial_hash_config.cell_size(),
            &mut self.spatial_hash,
            &mut self.bucket_pool,
            &mut self.oversized,
            &mut self.candidates,
        );

        self.current.clear();
        #[cfg(feature = "parallel")]
        if self.candidates.len() >= _parallel_config.minimum_candidate_count() {
            self.candidate_list.clear();
            self.candidate_list.extend(self.candidates.iter().copied());
            if self.candidate_list.is_empty() {
                self.parallel_results.clear();
            } else {
                let snapshots: Vec<_> = self
                    .colliders
                    .iter()
                    .map(|proxy| {
                        let shape = &collider_query
                            .get(proxy.entity)
                            .expect("collider query entity remains available")
                            .shape;
                        (proxy, shape)
                    })
                    .collect();
                let candidates = &self.candidate_list;
                let results = &mut self.parallel_results;
                candidates
                    .par_iter()
                    .map(|&(a_index, b_index)| {
                        let (a, a_shape) = snapshots[a_index];
                        let (b, b_shape) = snapshots[b_index];
                        intersecting_pair(*a, a_shape, *b, b_shape)
                    })
                    .collect_into_vec(results);
            }

            for (pair, context) in self.parallel_results.iter().flatten().copied() {
                self.current.insert(pair, context);
            }
        } else {
            for &(a_index, b_index) in &self.candidates {
                if let Some((pair, context)) =
                    detect_candidate(a_index, b_index, &self.colliders, collider_query)
                {
                    self.current.insert(pair, context);
                }
            }
        }
        #[cfg(not(feature = "parallel"))]
        for &(a_index, b_index) in &self.candidates {
            if let Some((pair, context)) =
                detect_candidate(a_index, b_index, &self.colliders, collider_query)
            {
                self.current.insert(pair, context);
            }
        }

        self.pending_events.clear();
        for (&pair, &context) in &self.current {
            if self.previous.contains_key(&pair) {
                self.pending_events
                    .push(CollisionEvent::Persisted(pair, context));
            } else {
                self.pending_events
                    .push(CollisionEvent::Started(pair, context));
            }
        }
        for (&pair, &context) in &self.previous {
            if !self.current.contains_key(&pair) {
                self.pending_events
                    .push(CollisionEvent::Ended(pair, context));
            }
        }
        self.pending_events.sort_by_key(|event| event.pair());

        std::mem::swap(&mut self.previous, &mut self.current);
        self.current.clear();
    }
}

fn detect_candidate<'world>(
    a_index: usize,
    b_index: usize,
    colliders: &[ColliderProxy],
    collider_query: &Query<'world, &'world Collider>,
) -> Option<(CollisionPair, CollisionContext)> {
    let a = colliders[a_index];
    let b = colliders[b_index];
    let a_shape = &collider_query
        .get(a.entity)
        .expect("collider query entity remains available")
        .shape;
    let b_shape = &collider_query
        .get(b.entity)
        .expect("collider query entity remains available")
        .shape;
    intersecting_pair(a, a_shape, b, b_shape)
}

fn intersecting_pair(
    a: ColliderProxy,
    a_shape: &ColliderShape,
    b: ColliderProxy,
    b_shape: &ColliderShape,
) -> Option<(CollisionPair, CollisionContext)> {
    if !colliders_intersect(a_shape, a.origin, b_shape, b.origin) {
        return None;
    }

    let pair =
        CollisionPair::new(a.entity, b.entity).expect("broad phase does not produce self-pairs");
    let point = a.aabb.center() * 0.5 + b.aabb.center() * 0.5;
    Some((pair, CollisionContext { point }))
}

#[cfg(test)]
mod tests {
    use clione_core::{App, Transform, TransformPlugin, Vec2};

    use crate::{
        Circle, Collider, ColliderShape, CollisionError, CollisionErrorKind, CollisionEvent,
        CollisionPlugin, SpatialHashConfig,
    };

    #[test]
    fn plugin_emits_started_persisted_and_ended_messages() {
        let mut app = App::new();
        app.add_plugins(CollisionPlugin);
        let a = app.world_mut().spawn();
        let b = app.world_mut().spawn();
        app.world_mut()
            .insert(a, Collider::new(ColliderShape::Circle(Circle::new(1.0))));
        app.world_mut().insert(
            b,
            Collider::new(ColliderShape::Circle(Circle::new(1.0))).with_offset(Vec2::new(1.0, 0.0)),
        );

        app.update_with_delta(std::time::Duration::ZERO);
        let messages = app.world().messages::<CollisionEvent>().unwrap();
        assert!(matches!(
            messages.iter().last(),
            Some(CollisionEvent::Started(_, _))
        ));

        app.update_with_delta(std::time::Duration::ZERO);
        let messages = app.world().messages::<CollisionEvent>().unwrap();
        assert!(matches!(
            messages.iter().last(),
            Some(CollisionEvent::Persisted(_, _))
        ));

        app.world_mut().despawn(b);
        app.update_with_delta(std::time::Duration::ZERO);
        let messages = app.world().messages::<CollisionEvent>().unwrap();
        assert!(matches!(
            messages.iter().last(),
            Some(CollisionEvent::Ended(_, _))
        ));
    }

    #[test]
    fn a_single_collider_does_not_collide_with_itself() {
        let mut app = App::new();
        app.add_plugins(CollisionPlugin);
        let entity = app.world_mut().spawn();
        app.world_mut().insert(
            entity,
            Collider::new(ColliderShape::Circle(Circle::new(1.0))),
        );
        app.update_with_delta(std::time::Duration::ZERO);
        let state = app.world().resource::<super::CollisionState>().unwrap();
        assert_eq!(state.collision_count(), 0);
    }

    #[test]
    fn plugin_reports_invalid_collider_geometry() {
        let mut app = App::new();
        app.add_plugins(CollisionPlugin);
        let entity = app.world_mut().spawn();
        app.world_mut().insert(
            entity,
            Collider::new(ColliderShape::Circle(Circle::new(-1.0))),
        );
        app.update_with_delta(std::time::Duration::ZERO);
        let messages = app.world().messages::<CollisionError>().unwrap();
        assert!(matches!(
            messages.iter().last(),
            Some(CollisionError {
                entity: actual,
                kind: CollisionErrorKind::InvalidCircleRadius
            }) if *actual == entity
        ));
    }

    #[test]
    fn plugin_uses_global_transforms_after_core_transform_propagation() {
        let mut app = App::new();
        app.add_plugins(CollisionPlugin);
        app.add_plugins(TransformPlugin);
        let a = app.world_mut().spawn();
        let b = app.world_mut().spawn();
        let collider = || Collider::new(ColliderShape::Circle(Circle::new(1.0)));
        app.world_mut().insert(a, collider());
        app.world_mut().insert(b, collider());
        app.world_mut()
            .insert(a, Transform::from_translation(Vec2::ZERO));
        app.world_mut()
            .insert(b, Transform::from_translation(Vec2::X));

        app.update_with_delta(std::time::Duration::ZERO);
        let state = app.world().resource::<super::CollisionState>().unwrap();
        assert_eq!(state.collision_count(), 1);
    }

    #[test]
    fn plugin_preserves_user_spatial_hash_configuration() {
        let mut app = App::new();
        app.insert_resource(SpatialHashConfig::new(0.5).unwrap());
        app.add_plugins(CollisionPlugin);
        assert_eq!(
            app.world()
                .resource::<SpatialHashConfig>()
                .unwrap()
                .cell_size(),
            0.5
        );
    }
}
