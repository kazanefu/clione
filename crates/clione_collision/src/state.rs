use std::collections::HashMap;

use clione_core::{Entity, GlobalTransform, Parent, Query, Transform, Vec2, sin_cos};

#[cfg(feature = "parallel")]
use rayon::prelude::*;

use crate::{
    Collider, ColliderShape, CollisionContext, CollisionError, CollisionEvent, CollisionPair,
    ParallelCollisionConfig, SpatialHashConfig,
    detection::{BroadPhase, Candidate, ColliderProxy, WorldShape, rotate, world_shapes_intersect},
};

/// Persistent collision data maintained by [`CollisionPlugin`](crate::CollisionPlugin).
#[derive(Default)]
pub struct CollisionState {
    previous: HashMap<CollisionPair, CollisionContext>,
    current: HashMap<CollisionPair, CollisionContext>,
    /// An empty buffer that keeps its allocation between updates.
    collider_buffer: Vec<ColliderProxy<'static>>,
    broad_phase: BroadPhase,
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
        self.pending_errors.clear();
        let mut colliders = recycle(std::mem::take(&mut self.collider_buffer));
        for (entity, collider) in collider_query.iter() {
            let pose = Pose::new(entity, global_query, transform_query, parent_query);
            let (origin, axis) = if matches!(collider.shape, ColliderShape::Rectangle(_)) {
                let axis = pose.axis();
                (pose.translation() + rotate(collider.offset, axis), axis)
            } else {
                (pose.translation() + collider.offset, Vec2::X)
            };
            match WorldShape::new(&collider.shape, origin, axis) {
                Ok(Some(shape)) => colliders.push(ColliderProxy {
                    entity,
                    shape,
                    filter: collider.filter,
                }),
                Ok(None) => {}
                Err(kind) => self.pending_errors.push(CollisionError { entity, kind }),
            }
        }

        let candidates = self
            .broad_phase
            .update(&colliders, spatial_hash_config.cell_size());
        let detect = |&(a, b): &Candidate| intersecting_pair(&colliders[a], &colliders[b]);

        self.current.clear();
        #[cfg(feature = "parallel")]
        if !candidates.is_empty() && candidates.len() >= _parallel_config.minimum_candidate_count()
        {
            candidates
                .par_iter()
                .map(detect)
                .collect_into_vec(&mut self.parallel_results);
            self.current
                .extend(self.parallel_results.iter().flatten().copied());
        } else {
            self.current.extend(candidates.iter().filter_map(detect));
        }
        #[cfg(not(feature = "parallel"))]
        self.current.extend(candidates.iter().filter_map(detect));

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
        self.collider_buffer = recycle(colliders);
    }
}

/// Clears a buffer and changes the lifetime of its items, keeping the allocation.
///
/// Collecting a vector's own iterator into the same item layout reuses its memory.
fn recycle<'a>(mut buffer: Vec<ColliderProxy<'_>>) -> Vec<ColliderProxy<'a>> {
    buffer.clear();
    buffer
        .into_iter()
        .map(|_| unreachable!("the buffer was cleared"))
        .collect()
}

/// The transform that determines where a collider is placed.
enum Pose<'a> {
    Local(&'a Transform),
    Global(&'a GlobalTransform),
    Origin,
}

impl<'a> Pose<'a> {
    fn new(
        entity: Entity,
        global_query: &Query<'a, &'a GlobalTransform>,
        transform_query: &Query<'a, &'a Transform>,
        parent_query: &Query<'a, &'a Parent>,
    ) -> Self {
        let local = || transform_query.get(entity).map(Self::Local);
        let global = || global_query.get(entity).map(Self::Global);
        // The local transform of a root entity is newer than its global one,
        // which is propagated before the update stage.
        if parent_query.get(entity).is_some() {
            global().or_else(local)
        } else {
            local().or_else(global)
        }
        .unwrap_or(Self::Origin)
    }

    fn translation(&self) -> Vec2 {
        match self {
            Self::Local(transform) => transform.translation,
            Self::Global(transform) => transform.translation(),
            Self::Origin => Vec2::ZERO,
        }
    }

    /// Returns the unit direction of the rotated X axis, ignoring scale.
    fn axis(&self) -> Vec2 {
        match self {
            Self::Local(transform) if transform.rotation != 0.0 => {
                let (sin, cos) = sin_cos(transform.rotation);
                Vec2::new(cos, sin)
            }
            Self::Global(transform) => {
                let axis = transform.affine().matrix2.x_axis;
                let length = axis.length();
                if length == 0.0 {
                    Vec2::X
                } else {
                    axis / length
                }
            }
            Self::Local(_) | Self::Origin => Vec2::X,
        }
    }
}

fn intersecting_pair(
    a: &ColliderProxy,
    b: &ColliderProxy,
) -> Option<(CollisionPair, CollisionContext)> {
    if !world_shapes_intersect(&a.shape, &b.shape) {
        return None;
    }

    let pair =
        CollisionPair::new(a.entity, b.entity).expect("broad phase does not produce self-pairs");
    let point = a.shape.bounds.center() * 0.5 + b.shape.bounds.center() * 0.5;
    Some((pair, CollisionContext { point }))
}

#[cfg(test)]
mod tests {
    use clione_core::{App, Transform, TransformPlugin, Vec2};

    use crate::{
        Circle, Collider, ColliderShape, CollisionError, CollisionErrorKind, CollisionEvent,
        CollisionPlugin, CollisionState, Rectangle, SpatialHashConfig,
    };

    fn collision_count(app: &App) -> usize {
        app.world()
            .resource::<CollisionState>()
            .unwrap()
            .collision_count()
    }

    /// A long rectangle and a small circle at `target`.
    fn rectangle_app(offset: Vec2, target: Vec2) -> (App, clione_core::Entity) {
        let mut app = App::new();
        app.add_plugins(TransformPlugin)
            .add_plugins(CollisionPlugin);
        let world = app.world_mut();
        let rectangle = world.spawn();
        world.insert(
            rectangle,
            Collider::new(ColliderShape::Rectangle(Rectangle::new(Vec2::new(
                6.0, 1.0,
            ))))
            .with_offset(offset),
        );
        world.insert(rectangle, Transform::IDENTITY);
        let circle = world.spawn();
        world.insert(
            circle,
            Collider::new(ColliderShape::Circle(Circle::new(0.25))),
        );
        world.insert(circle, Transform::from_translation(target));
        (app, rectangle)
    }

    #[test]
    fn rectangles_follow_entity_rotation() {
        let (mut app, rectangle) = rectangle_app(Vec2::ZERO, Vec2::splat(1.8));
        app.update_with_delta(std::time::Duration::ZERO);
        assert_eq!(collision_count(&app), 0);

        app.world_mut()
            .get_mut::<Transform>(rectangle)
            .unwrap()
            .rotation = std::f32::consts::FRAC_PI_4;
        app.update_with_delta(std::time::Duration::ZERO);
        assert_eq!(collision_count(&app), 1);
    }

    #[test]
    fn rectangle_offsets_rotate_with_the_entity() {
        let (mut app, rectangle) = rectangle_app(Vec2::new(10.0, 0.0), Vec2::new(0.0, 10.0));
        app.update_with_delta(std::time::Duration::ZERO);
        assert_eq!(collision_count(&app), 0);

        app.world_mut()
            .get_mut::<Transform>(rectangle)
            .unwrap()
            .rotation = std::f32::consts::FRAC_PI_2;
        app.update_with_delta(std::time::Duration::ZERO);
        assert_eq!(collision_count(&app), 1);
    }

    #[test]
    fn rectangles_inherit_parent_rotation_without_scale() {
        for (target, expected) in [(1.8, 1), (4.0, 0)] {
            let (mut app, rectangle) = rectangle_app(Vec2::ZERO, Vec2::splat(target));
            let parent = app.world_mut().spawn();
            app.world_mut().insert(
                parent,
                Transform::new(Vec2::ZERO, std::f32::consts::FRAC_PI_4, Vec2::splat(3.0)),
            );
            app.world_mut().add_child(parent, rectangle);
            // The first update inserts the propagated global transforms.
            app.update_with_delta(std::time::Duration::ZERO);
            app.update_with_delta(std::time::Duration::ZERO);
            assert_eq!(collision_count(&app), expected);
        }
    }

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
