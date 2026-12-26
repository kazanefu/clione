use crate::{
    App, Children, Entity, GlobalTransform, Parent, Plugin, ScheduleStage, SystemContext,
    SystemSet, Transform, With, Without,
    schedule::{IntoSystem, WithContext},
};

/// Derives [`GlobalTransform`] from [`Transform`] for whole hierarchies.
///
/// Runs during `PreUpdate` for every entity that has a [`Transform`] and no
/// [`Parent`], and for all of its [`Children`]. Children without a [`Transform`] are
/// placed exactly at their parent.
pub struct TransformPlugin;

/// The set containing transform propagation, in `PreUpdate`.
pub struct TransformPropagationSet;

impl SystemSet for TransformPropagationSet {}

/// Buffers reused between runs to avoid allocations.
#[derive(Default)]
struct TransformHierarchy {
    stack: Vec<(Entity, GlobalTransform)>,
    updates: Vec<(Entity, GlobalTransform)>,
}

impl Plugin for TransformPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems_in_set(
            ScheduleStage::PreUpdate,
            TransformPropagationSet,
            transform_propagate_system(),
        )
        .expect("transform propagation system must be registered once");
    }
}

pub fn transform_propagate_system() -> impl IntoSystem<WithContext> {
    let mut hierarchy = TransformHierarchy::default();
    move |ctx: &mut SystemContext| {
        hierarchy.stack.clear();
        hierarchy.updates.clear();

        let roots = ctx.query::<(With<Transform>, Without<Parent>)>();
        let mut global_transforms = ctx.query_mut::<&mut GlobalTransform>();
        let children_query = ctx.query::<&Children>();
        let local_transforms = ctx.query::<&Transform>();

        for (entity, _) in roots.iter() {
            hierarchy.stack.push((entity, GlobalTransform::IDENTITY));
        }

        while let Some((entity, parent_global)) = hierarchy.stack.pop() {
            let local = local_transforms.get(entity).unwrap_or(&Transform::IDENTITY);

            let global = GlobalTransform::from_parent(&parent_global, local);

            hierarchy.updates.push((entity, global));

            if let Some(children) = children_query.get(entity) {
                for &child in &children.0 {
                    hierarchy.stack.push((child, global));
                }
            }
        }

        for &(entity, global) in &hierarchy.updates {
            if let Some(global_transform) = global_transforms.get_mut(entity) {
                *global_transform = global;
            } else {
                ctx.commands().insert(entity, global);
            }
        }
    }
}
