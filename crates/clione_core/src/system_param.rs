use std::{any::TypeId, marker::PhantomData};

use crate::{
    Commands, Entity, MessageReader, MessageWriter, World,
    events::Messages,
    query::{Query, QueryMut, QueryMutSpec, QuerySpec},
};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum AccessKey {
    Component(TypeId),
    Resource(TypeId),
}

/// Gives a system access to queries, resources, messages, and commands.
///
/// Several queries and resources can be used at the same time. Rust cannot check
/// these borrows, so the context records every requested component and resource type
/// and panics when two requests conflict:
///
/// - [`query_mut`](Self::query_mut) claims all components it names exclusively,
///   including those it only reads. Merge such accesses into one query.
/// - [`resource_mut`](Self::resource_mut) and
///   [`message_writer`](Self::message_writer) claim their type exclusively, so
///   request them once and reuse the result.
/// - [`query`](Self::query), [`resource`](Self::resource), and
///   [`message_reader`](Self::message_reader) can share a type with each other.
///
/// Accesses stay recorded until the system returns, even if the query is dropped.
///
/// ```
/// use clione_core::{App, ScheduleStage, SystemContext, Time};
///
/// struct Age(f32);
///
/// let mut app = App::new();
/// app.add_systems(ScheduleStage::Update, |context: &mut SystemContext| {
///     let delta = context.resource::<Time>().unwrap().delta().as_secs_f32();
///     let mut ages = context.query_mut::<&mut Age>();
///     for (entity, age) in ages.iter_mut() {
///         age.0 += delta;
///         if age.0 > 1.0 {
///             context.commands().despawn(entity);
///         }
///     }
/// });
/// app.update();
/// ```
pub struct SystemContext<'world> {
    world: *mut World,
    system_id: Option<usize>,
    accesses: Vec<(AccessKey, bool)>,
    marker: PhantomData<&'world mut World>,
}

impl<'world> SystemContext<'world> {
    pub(crate) fn new(world: &'world mut World, system_id: Option<usize>) -> Self {
        Self {
            world,
            system_id,
            accesses: Vec::new(),
            marker: PhantomData,
        }
    }

    /// Creates a read-only component query.
    ///
    /// # Panics
    ///
    /// Panics if a component is already claimed by [`Self::query_mut`].
    pub fn query<Q>(&mut self) -> Query<'world, Q>
    where
        Q: QuerySpec<'world>,
    {
        let types = Q::component_types();
        self.register_components(types, false);
        let entities = unsafe { (&*self.world).entities_with_types(&Q::component_types()) };
        Query::from_raw(self.world as *const World, entities)
    }

    /// Creates a query that may mutably access its components.
    ///
    /// # Panics
    ///
    /// Panics if any of its components was already requested by this system or
    /// appears twice in the query.
    pub fn query_mut<Q>(&mut self) -> QueryMut<'world, Q>
    where
        Q: QueryMutSpec<'world>,
    {
        let types = Q::component_types();
        self.register_components(types, true);
        let entities = unsafe { (&*self.world).entities_with_types(&Q::component_types()) };
        QueryMut::from_raw(self.world, entities)
    }

    /// Returns a resource, or `None` if it does not exist.
    ///
    /// # Panics
    ///
    /// Panics if the resource was already requested mutably by this system.
    pub fn resource<T: Send + Sync + 'static>(&mut self) -> Option<&'world T> {
        self.register_resources(vec![TypeId::of::<T>()], false);
        unsafe {
            (&*self.world)
                .resource::<T>()
                .map(|resource| &*(resource as *const T))
        }
    }

    /// Returns a mutable resource, or `None` if it does not exist.
    ///
    /// # Panics
    ///
    /// Panics if the resource was already requested by this system.
    pub fn resource_mut<T: Send + Sync + 'static>(&mut self) -> Option<&'world mut T> {
        self.register_resources(vec![TypeId::of::<T>()], true);
        unsafe {
            (&mut *self.world)
                .resource_mut::<T>()
                .map(|resource| &mut *(resource as *mut T))
        }
    }

    /// Returns a reader for the messages this system has not seen yet.
    ///
    /// Returns `None` if the message type is not registered, or if the context
    /// was created with [`World::system_context`] instead of by a schedule.
    ///
    /// # Panics
    ///
    /// Panics if a writer for the same type was already requested by this system.
    pub fn message_reader<T: Send + Sync + 'static>(&mut self) -> Option<MessageReader<'world, T>> {
        self.register_resources(vec![TypeId::of::<Messages<T>>()], false);
        unsafe {
            let messages = (&*self.world).messages::<T>()?;
            let system_id = self.system_id?;
            let cursor = (&mut *self.world)
                .message_cursors_mut()
                .entry((system_id, TypeId::of::<T>()))
                .or_insert(0);
            Some(MessageReader::from_state(messages, cursor))
        }
    }

    /// Returns a writer for a message queue, registering it when necessary.
    ///
    /// # Panics
    ///
    /// Panics if a reader or writer for the same type was already requested by
    /// this system.
    pub fn message_writer<T: Send + Sync + 'static>(&mut self) -> MessageWriter<'world, T> {
        self.register_resources(vec![TypeId::of::<Messages<T>>()], true);
        unsafe {
            if (&*self.world).messages::<T>().is_none() {
                (&mut *self.world).add_messages::<T>();
            }
            let messages = (&mut *self.world)
                .messages_mut::<T>()
                .expect("message resource was initialized above");
            MessageWriter::new(messages)
        }
    }

    /// Returns the deferred command buffer.
    ///
    /// The commands are applied after this system finishes.
    pub fn commands(&mut self) -> &'world mut Commands {
        unsafe { &mut *(*self.world).commands_raw() }
    }

    /// Reserves an entity that becomes alive when the commands are applied.
    ///
    /// Add its components with [`Self::commands`]:
    ///
    /// ```
    /// use clione_core::{App, ScheduleStage, SystemContext, Transform};
    ///
    /// let mut app = App::new();
    /// app.add_systems(ScheduleStage::Startup, |context: &mut SystemContext| {
    ///     let entity = context.spawn();
    ///     context.commands().insert(entity, Transform::default());
    /// });
    /// app.update();
    /// assert_eq!(app.world().entities_with::<Transform>().len(), 1);
    /// ```
    pub fn spawn(&mut self) -> Entity {
        unsafe { (&mut *self.world).spawn_deferred() }
    }

    fn register_components(&mut self, types: Vec<TypeId>, mutable: bool) {
        self.register(types.into_iter().map(AccessKey::Component), mutable);
    }

    fn register_resources(&mut self, types: Vec<TypeId>, mutable: bool) {
        self.register(types.into_iter().map(AccessKey::Resource), mutable);
    }

    /// Records accesses, panicking when one conflicts with an earlier access.
    fn register(&mut self, types: impl Iterator<Item = AccessKey>, mutable: bool) {
        for type_id in types {
            if let Some((_, previously_mutable)) =
                self.accesses.iter().find(|(key, _)| *key == type_id)
            {
                assert!(
                    !*previously_mutable && !mutable,
                    "system parameters have conflicting access to the same type"
                );
            } else {
                self.accesses.push((type_id, mutable));
            }
        }
    }
}
