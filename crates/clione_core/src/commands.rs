use crate::{Entity, World};

type Command = Box<dyn FnOnce(&mut World) + Send>;

/// A buffer of structural changes that are applied later.
///
/// Changing entities while a query is being iterated is not possible, so systems
/// queue the changes with [`SystemContext::commands`](crate::SystemContext::commands).
/// The schedule applies them in order right after the system finishes, which makes
/// them visible to the next system. Commands that target an entity that is no
/// longer alive are ignored.
#[derive(Default)]
pub struct Commands {
    queued: Vec<Command>,
}

// Commands are only mutated through `&mut World`; queued closures are never
// accessed concurrently by read-only systems.
unsafe impl Sync for Commands {}

impl Commands {
    /// Creates an empty command buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reserves an entity in `world` and queues its activation.
    ///
    /// The activation is queued in the command buffer of `world`, not in `self`.
    /// The returned entity can be used by later commands in that buffer before it
    /// is flushed. Systems normally use
    /// [`SystemContext::spawn`](crate::SystemContext::spawn).
    pub fn spawn(&mut self, world: &mut World) -> Entity {
        world.spawn_deferred()
    }

    /// Queues [`World::despawn`].
    pub fn despawn(&mut self, entity: Entity) {
        self.queued.push(Box::new(move |world| {
            world.despawn(entity);
        }));
    }

    pub(crate) fn spawn_reserved(&mut self, entity: Entity) {
        self.queued.push(Box::new(move |world| {
            world.activate_reserved(entity);
        }));
    }

    /// Queues [`World::insert`], which adds or replaces a component.
    pub fn insert<T: 'static + Send + Sync>(&mut self, entity: Entity, component: T) {
        self.queued.push(Box::new(move |world| {
            world.insert(entity, component);
        }));
    }

    /// Queues [`World::add_child`].
    pub fn add_child(&mut self, parent: Entity, child: Entity) {
        self.queued.push(Box::new(move |world| {
            world.add_child(parent, child);
        }));
    }

    /// Queues [`World::remove`], which removes a component.
    pub fn remove<T: 'static + Send + Sync>(&mut self, entity: Entity) {
        self.queued.push(Box::new(move |world| {
            world.remove::<T>(entity);
        }));
    }

    /// Applies and clears all queued changes in insertion order.
    pub fn apply(&mut self, world: &mut World) {
        let queued = std::mem::take(&mut self.queued);
        for command in queued {
            command(world);
        }
    }

    /// Returns whether commands are waiting to be applied.
    pub fn is_empty(&self) -> bool {
        self.queued.is_empty()
    }
}
