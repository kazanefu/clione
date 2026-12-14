use clione_core::{Plugin, ScheduleStage, SystemContext, SystemSet, TransformPropagationSet};

use crate::{
    Collider, CollisionError, CollisionEvent, ParallelCollisionConfig, SpatialHashConfig,
    state::CollisionState,
};

/// Adds collision detection, persistent collision state, and collision messages.
pub struct CollisionPlugin;

/// The system set containing collision broad- and narrow-phase detection.
pub struct CollisionSet;

impl SystemSet for CollisionSet {}

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut clione_core::App) {
        app.add_message::<CollisionEvent>();
        app.add_message::<CollisionError>();
        app.insert_resource(CollisionState::default());
        if app.world().resource::<SpatialHashConfig>().is_none() {
            app.insert_resource(SpatialHashConfig::default());
        }
        if app.world().resource::<ParallelCollisionConfig>().is_none() {
            app.insert_resource(ParallelCollisionConfig::default());
        }
        app.add_set_dependency(TransformPropagationSet, CollisionSet)
            .expect("transform propagation must precede collision detection");
        app.add_systems_in_set(
            ScheduleStage::PostUpdate,
            CollisionSet,
            collision_detection_system,
        )
        .expect("collision detection system must be registered once");
    }
}

fn collision_detection_system(ctx: &mut SystemContext<'_>) {
    let collider_query = ctx.query::<&Collider>();
    let global_query = ctx.query::<&clione_core::GlobalTransform>();
    let transform_query = ctx.query::<&clione_core::Transform>();
    let parent_query = ctx.query::<&clione_core::Parent>();
    let spatial_hash_config = *ctx
        .resource::<SpatialHashConfig>()
        .expect("CollisionPlugin must insert SpatialHashConfig");
    let parallel_config = *ctx
        .resource::<ParallelCollisionConfig>()
        .expect("CollisionPlugin must insert ParallelCollisionConfig");
    let state = ctx
        .resource_mut::<CollisionState>()
        .expect("CollisionPlugin must insert CollisionState");
    state.update(
        &collider_query,
        &global_query,
        &transform_query,
        &parent_query,
        spatial_hash_config,
        parallel_config,
    );

    let mut writer = ctx.message_writer::<CollisionEvent>();
    for event in state.pending_events.iter().copied() {
        writer.write(event);
    }
    let mut error_writer = ctx.message_writer::<CollisionError>();
    for error in state.pending_errors.iter().copied() {
        error_writer.write(error);
    }
}
