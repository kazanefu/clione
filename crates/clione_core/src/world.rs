use std::{
    any::{Any, TypeId},
    collections::{HashMap, HashSet, hash_map::DefaultHasher},
    fmt,
    hash::{Hash, Hasher},
    sync::RwLock,
};

use crate::{
    Entity,
    commands::Commands,
    events::Events,
    query::{Query, Query2, QueryMut, QueryMutSpec, QuerySpec},
    storage::{Archetype, Column, component_type, typed_column},
    system_param::SystemContext,
};

type ComponentValue = (TypeId, Box<dyn Any + Send + Sync>);
type ColumnTemplates = HashMap<TypeId, Box<dyn Column>>;

/// Errors returned by the fallible `try_*` operations of [`World`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorldError {
    /// The entity handle is stale or does not exist in this world.
    InvalidEntity(Entity),
    /// The entity does not contain the requested component.
    MissingComponent {
        /// Entity on which the operation was attempted.
        entity: Entity,
        /// Type identifier of the missing component.
        component: TypeId,
    },
}

impl fmt::Display for WorldError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEntity(entity) => write!(formatter, "invalid entity: {entity:?}"),
            Self::MissingComponent { entity, component } => {
                write!(
                    formatter,
                    "entity {entity:?} has no component {component:?}"
                )
            }
        }
    }
}

impl std::error::Error for WorldError {}

/// The container for entities, components, resources, and messages.
///
/// Entities with the same set of component types are stored together in an
/// archetype. Any `Send + Sync + 'static` type can be a component or a resource.
///
/// ```
/// use clione_core::World;
///
/// #[derive(Debug, PartialEq)]
/// struct Position {
///     x: i32,
///     y: i32,
/// }
///
/// let mut world = World::new();
/// let entity = world.spawn();
/// world.insert(entity, Position { x: 1, y: 2 });
/// assert_eq!(world.get::<Position>(entity), Some(&Position { x: 1, y: 2 }));
///
/// world.despawn(entity);
/// assert!(!world.is_alive(entity));
/// ```
#[derive(Default)]
pub struct World {
    generations: Vec<u32>,
    free_entities: Vec<u32>,
    reserved_entities: HashSet<Entity>,
    archetypes: HashMap<Vec<TypeId>, Archetype>,
    archetype_transitions: HashMap<(Vec<TypeId>, TypeId, bool), Vec<TypeId>>,
    query_cache: RwLock<HashMap<Vec<TypeId>, Vec<Entity>>>,
    locations: HashMap<Entity, (Vec<TypeId>, usize)>,
    resources: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
    changed_resources: HashSet<TypeId>,
    changed_components: HashSet<TypeId>,
    component_changes: HashMap<(Entity, TypeId), u64>,
    added_components: HashSet<(Entity, TypeId)>,
    next_component_generation: u64,
    message_updaters: Vec<fn(&mut World)>,
    message_cursors: HashMap<(usize, TypeId), usize>,
    commands: Commands,
}

impl World {
    /// Creates an empty world.
    pub fn new() -> Self {
        let mut world = Self::default();
        world.ensure_archetype(Vec::new());
        world
    }

    /// Creates a context for using several queries and resources at once.
    ///
    /// Message readers are only available in contexts created by a schedule.
    pub fn system_context(&mut self) -> SystemContext<'_> {
        SystemContext::new(self, None)
    }

    pub(crate) fn system_context_for(&mut self, system_id: usize) -> SystemContext<'_> {
        SystemContext::new(self, Some(system_id))
    }

    pub(crate) fn message_cursors_mut(&mut self) -> &mut HashMap<(usize, TypeId), usize> {
        &mut self.message_cursors
    }

    /// Creates an entity without components.
    pub fn spawn(&mut self) -> Entity {
        let entity = self.allocate_entity();
        self.activate_reserved(entity);
        entity
    }

    /// Reserves an entity that becomes alive when the commands are flushed.
    pub fn spawn_deferred(&mut self) -> Entity {
        let entity = self.allocate_entity();
        self.reserved_entities.insert(entity);
        self.commands.spawn_reserved(entity);
        entity
    }

    fn allocate_entity(&mut self) -> Entity {
        let index = self.free_entities.pop().unwrap_or_else(|| {
            let index = self.generations.len() as u32;
            self.generations.push(0);
            index
        });
        Entity {
            index,
            generation: self.generations[index as usize],
        }
    }

    pub(crate) fn activate_reserved(&mut self, entity: Entity) {
        self.invalidate_query_cache();
        self.reserved_entities.remove(&entity);
        let archetype = self.archetypes.get_mut(&Vec::new()).unwrap();
        archetype.add_entity(entity, []);
        self.locations
            .insert(entity, (Vec::new(), archetype.entities.len() - 1));
    }

    /// Removes an entity and all of its components, returning whether it was alive.
    ///
    /// Children are not despawned, and [`Parent`](crate::Parent) and
    /// [`Children`](crate::Children) components of other entities are not updated.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.is_alive(entity) {
            return false;
        }
        self.invalidate_query_cache();
        self.remove_from_current_archetype(entity);
        self.generations[entity.index as usize] =
            self.generations[entity.index as usize].wrapping_add(1);
        self.free_entities.push(entity.index);
        true
    }

    /// Removes an entity, returning [`WorldError::InvalidEntity`] if it is not alive.
    pub fn try_despawn(&mut self, entity: Entity) -> Result<(), WorldError> {
        self.despawn(entity)
            .then_some(())
            .ok_or(WorldError::InvalidEntity(entity))
    }

    /// Returns whether an entity handle points to a live entity.
    ///
    /// Reserved entities are not alive until the commands are flushed.
    pub fn is_alive(&self, entity: Entity) -> bool {
        !self.reserved_entities.contains(&entity)
            && self
                .generations
                .get(entity.index as usize)
                .is_some_and(|generation| *generation == entity.generation)
    }

    /// Inserts or replaces a component, returning whether the entity is alive.
    pub fn insert<T: 'static + Send + Sync>(&mut self, entity: Entity, component: T) -> bool {
        if !self.is_alive(entity) {
            return false;
        }
        let type_id = component_type::<T>();
        let has_component = self
            .locations
            .get(&entity)
            .is_some_and(|(types, _)| types.contains(&type_id));
        if has_component {
            self.mark_component_changed(entity, type_id, false);
            let (signature, row) = self.locations.get(&entity).unwrap().clone();
            let archetype = self.archetypes.get_mut(&signature).unwrap();
            let column = archetype.columns.get_mut(&type_id).unwrap();
            column
                .as_any_mut()
                .downcast_mut::<crate::storage::TypedColumn<T>>()
                .expect("column type matches TypeId")
                .values[row] = component;
            return true;
        }

        self.mark_component_changed(entity, type_id, true);
        let (mut values, mut columns) = self.remove_from_current_archetype(entity);
        let current_types = values
            .iter()
            .map(|(type_id, _)| *type_id)
            .collect::<Vec<_>>();
        let types = self.transition_signature(&current_types, type_id, true);
        columns.insert(type_id, typed_column::<T>());
        values.push((type_id, Box::new(component)));
        self.move_entity(entity, types, values, columns);
        true
    }

    /// Appends a child to the parent's [`Children`](crate::Children) list,
    /// creating it if needed.
    ///
    /// Sets the child's [`Parent`](crate::Parent) only if it does not already have one; this
    /// does not reparent existing children. Invalid entities are ignored.
    pub fn add_child(&mut self, parent: Entity, child: Entity) {
        use crate::{Children, Parent};
        if !self.is_alive(parent) || !self.is_alive(child) {
            return;
        }
        let parent_type_id = component_type::<Parent>();
        let child_type_id = component_type::<Children>();

        // Add Parent component to child
        if !self
            .locations
            .get(&child)
            .is_some_and(|(types, _)| types.contains(&parent_type_id))
        {
            self.insert(child, Parent(parent));
        }

        // Add Children component to parent
        if !self
            .locations
            .get(&parent)
            .is_some_and(|(types, _)| types.contains(&child_type_id))
        {
            self.insert(parent, Children(vec![child]));
        } else {
            let children = self.get_mut::<Children>(parent).unwrap();
            children.0.push(child);
        }
    }

    /// Inserts or replaces a component, returning [`WorldError::InvalidEntity`]
    /// if the entity is not alive.
    pub fn try_insert<T: 'static + Send + Sync>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<(), WorldError> {
        self.insert(entity, component)
            .then_some(())
            .ok_or(WorldError::InvalidEntity(entity))
    }

    /// Removes and returns a component, or `None` if the entity does not have it.
    pub fn remove<T: 'static + Send + Sync>(&mut self, entity: Entity) -> Option<T> {
        if !self.is_alive(entity) {
            return None;
        }
        let type_id = component_type::<T>();
        if !self
            .locations
            .get(&entity)
            .is_some_and(|(types, _)| types.contains(&type_id))
        {
            return None;
        }
        self.mark_component_changed(entity, type_id, false);
        self.added_components.remove(&(entity, type_id));
        let (mut values, mut columns) = self.remove_from_current_archetype(entity);
        let position = values.iter().position(|(id, _)| *id == type_id)?;
        let (_, value) = values.swap_remove(position);
        columns.remove(&type_id);
        let current_types = values.iter().map(|(id, _)| *id).collect::<Vec<_>>();
        let types = self.transition_signature(&current_types, type_id, false);
        self.move_entity(entity, types, values, columns);
        Some(*value.downcast::<T>().expect("column type matches TypeId"))
    }

    /// Removes and returns a component, or an error that tells whether the entity
    /// or the component is missing.
    pub fn try_remove<T: 'static + Send + Sync>(
        &mut self,
        entity: Entity,
    ) -> Result<T, WorldError> {
        if !self.is_alive(entity) {
            return Err(WorldError::InvalidEntity(entity));
        }
        self.remove::<T>(entity)
            .ok_or(WorldError::MissingComponent {
                entity,
                component: TypeId::of::<T>(),
            })
    }

    /// Returns a component reference for an entity.
    pub fn get<T: 'static + Send + Sync>(&self, entity: Entity) -> Option<&T> {
        let (signature, row) = self.locations.get(&entity)?;
        let column = self
            .archetypes
            .get(signature)?
            .columns
            .get(&component_type::<T>())?;
        let pointer = column.get_ptr(*row) as *const T;
        // The row is owned by this world and remains valid for this shared borrow.
        Some(unsafe { &*pointer })
    }

    /// Returns a mutable component reference and marks the component as changed.
    pub fn get_mut<T: 'static + Send + Sync>(&mut self, entity: Entity) -> Option<&mut T> {
        let type_id = component_type::<T>();
        let has_component = self.locations.get(&entity).is_some_and(|(signature, _)| {
            self.archetypes
                .get(signature)
                .is_some_and(|archetype| archetype.columns.contains_key(&type_id))
        });
        if !has_component {
            return None;
        }
        self.mark_component_changed(entity, type_id, false);
        self.get_mut_untracked(entity)
    }

    /// Returns a mutable component reference without marking a change.
    pub(crate) fn get_mut_untracked<T: 'static + Send + Sync>(
        &mut self,
        entity: Entity,
    ) -> Option<&mut T> {
        let (signature, row) = self.locations.get(&entity)?.clone();
        let type_id = component_type::<T>();
        let column = self
            .archetypes
            .get_mut(&signature)?
            .columns
            .get_mut(&type_id)?;
        let pointer = column.get_mut_ptr(row) as *mut T;
        // The mutable world borrow prevents structural changes while this reference exists.
        Some(unsafe { &mut *pointer })
    }

    /// Returns the live entities that have the component, in index order.
    pub fn entities_with<T: 'static + Send + Sync>(&self) -> Vec<Entity> {
        self.entities_with_types(&[component_type::<T>()])
    }

    /// Creates a read-only query over two components, retained for compatibility.
    pub fn query2<A: 'static + Send + Sync, B: 'static + Send + Sync>(&self) -> Query2<'_, A, B> {
        self.query::<(&A, &B)>()
    }

    /// Creates a read-only [`Query`].
    pub fn query<'world, Q>(&'world self) -> Query<'world, Q>
    where
        Q: QuerySpec<'world>,
    {
        Query::new(self, self.entities_with_types(&Q::component_types()))
    }

    /// Creates a [`QueryMut`] that can read or mutate components.
    ///
    /// # Panics
    ///
    /// Panics if `Q` names the same component twice.
    pub fn query_mut<'world, Q>(&'world mut self) -> QueryMut<'world, Q>
    where
        Q: QueryMutSpec<'world>,
    {
        let entities = self.entities_with_types(&Q::component_types());
        QueryMut::new(self, entities)
    }

    pub(crate) fn entities_with_types(&self, required: &[TypeId]) -> Vec<Entity> {
        let mut key = required.to_vec();
        key.sort_by_key(type_id_key);
        key.dedup();
        if let Some(entities) = self.query_cache.read().unwrap().get(&key) {
            return entities.clone();
        }
        let mut entities = self
            .archetypes
            .values()
            .filter(|archetype| {
                required
                    .iter()
                    .all(|type_id| archetype.types.contains(type_id))
            })
            .flat_map(|archetype| archetype.entities.iter().copied())
            .collect::<Vec<_>>();
        entities.sort_by_key(|entity| (entity.index, entity.generation));
        self.query_cache
            .write()
            .unwrap()
            .insert(key, entities.clone());
        entities
    }

    fn invalidate_query_cache(&self) {
        self.query_cache.write().unwrap().clear();
    }

    /// Returns the archetype reached by adding or removing one component type.
    fn transition_signature(
        &mut self,
        current: &[TypeId],
        component: TypeId,
        adding: bool,
    ) -> Vec<TypeId> {
        let mut key = current.to_vec();
        key.sort_by_key(type_id_key);
        let cache_key = (key.clone(), component, adding);
        if let Some(signature) = self.archetype_transitions.get(&cache_key) {
            return signature.clone();
        }

        if adding {
            key.push(component);
        } else {
            key.retain(|type_id| *type_id != component);
        }
        key.sort_by_key(type_id_key);
        self.archetype_transitions.insert(cache_key, key.clone());
        key
    }

    /// Inserts or replaces a resource, the single world-wide value of its type.
    pub fn insert_resource<T: 'static + Send + Sync>(&mut self, resource: T) {
        self.resources.insert(TypeId::of::<T>(), Box::new(resource));
        self.changed_resources.insert(TypeId::of::<T>());
    }

    /// Returns a resource, or `None` if it does not exist.
    pub fn resource<T: 'static + Send + Sync>(&self) -> Option<&T> {
        self.resources
            .get(&TypeId::of::<T>())
            .and_then(|resource| resource.downcast_ref::<T>())
    }

    /// Returns a mutable resource and marks it as changed.
    pub fn resource_mut<T: 'static + Send + Sync>(&mut self) -> Option<&mut T> {
        let resource = self.resources.get_mut(&TypeId::of::<T>())?;
        self.changed_resources.insert(TypeId::of::<T>());
        resource.downcast_mut::<T>()
    }

    /// Returns whether a resource was inserted or mutably accessed this tick.
    pub fn is_resource_changed<T: 'static + Send + Sync>(&self) -> bool {
        self.changed_resources.contains(&TypeId::of::<T>())
    }

    /// Clears the change flag for one resource.
    pub fn clear_resource_changed<T: 'static + Send + Sync>(&mut self) {
        self.changed_resources.remove(&TypeId::of::<T>());
    }

    /// Clears all resource change flags. [`App`](crate::App) calls this after every tick.
    pub fn clear_resource_changes(&mut self) {
        self.changed_resources.clear();
    }

    /// Returns whether component `T` changed on any entity this tick.
    ///
    /// Removing a component also counts as a change.
    pub fn is_component_changed<T: 'static + Send + Sync>(&self) -> bool {
        self.changed_components.contains(&TypeId::of::<T>())
    }

    /// Returns whether an entity received this component this tick.
    pub fn is_component_added<T: 'static + Send + Sync>(&self, entity: Entity) -> bool {
        self.added_components.contains(&(entity, TypeId::of::<T>()))
    }

    /// Returns whether an entity's component was added, replaced, mutably
    /// accessed, or removed this tick.
    pub fn is_entity_component_changed<T: 'static + Send + Sync>(&self, entity: Entity) -> bool {
        self.component_changes
            .contains_key(&(entity, TypeId::of::<T>()))
    }

    /// Returns the generation of the latest change this tick, or `None` if the
    /// component did not change.
    ///
    /// Generations increase with every component change in the world, so they can
    /// be used to compare the order of two changes.
    pub fn component_change_generation<T: 'static + Send + Sync>(
        &self,
        entity: Entity,
    ) -> Option<u64> {
        self.component_changes
            .get(&(entity, TypeId::of::<T>()))
            .copied()
    }

    /// Clears all component change flags. [`App`](crate::App) calls this after every tick.
    pub fn clear_component_changes(&mut self) {
        self.changed_components.clear();
        self.component_changes.clear();
        self.added_components.clear();
    }

    /// Returns the deferred command buffer.
    ///
    /// Apply it with [`World::flush_commands`]; schedules do so after every system.
    pub fn commands(&mut self) -> &mut Commands {
        &mut self.commands
    }

    pub(crate) fn commands_raw(&mut self) -> *mut Commands {
        &mut self.commands
    }

    /// Applies all deferred changes.
    pub fn flush_commands(&mut self) {
        let mut commands = std::mem::take(&mut self.commands);
        commands.apply(self);
        self.commands = commands;
    }

    /// Inserts a [`State`](crate::State) resource with the given initial value.
    pub fn init_state<S: Clone + PartialEq + Send + Sync + 'static>(&mut self, state: S) {
        self.insert_resource(crate::state::State::new(state));
    }

    /// Registers a message type. Legacy name of [`World::add_messages`].
    pub fn add_events<T: 'static + Send + Sync>(&mut self) {
        if self.resource::<Events<T>>().is_none() {
            self.insert_resource(Events::<T>::default());
            self.message_updaters.push(update_messages::<T>);
        }
    }

    /// Registers a message queue if it is not already present.
    pub fn add_messages<T: 'static + Send + Sync>(&mut self) {
        self.add_events::<T>();
    }

    /// Advances all message queues, discarding messages outside their retention
    /// window. [`App`](crate::App) calls this after every tick.
    pub fn update_messages(&mut self) {
        let updaters = self.message_updaters.clone();
        for update in updaters {
            update(self);
        }
    }

    /// Sends a message. Legacy name of [`World::send_message`].
    pub fn add_event<T: 'static + Send + Sync>(&mut self, event: T) {
        self.send_event(event);
    }

    /// Sends a message. Legacy name of [`World::send_message`].
    pub fn send_event<T: 'static + Send + Sync>(&mut self, event: T) {
        self.add_events::<T>();
        self.events_mut::<T>()
            .expect("event resource was initialized above")
            .send(event);
    }

    /// Sends a message, creating its queue when necessary.
    pub fn send_message<T: 'static + Send + Sync>(&mut self, message: T) {
        self.add_messages::<T>();
        self.messages_mut::<T>()
            .expect("message resource was initialized above")
            .write(message);
    }

    /// Returns a message queue. Legacy name of [`World::messages`].
    pub fn events<T: 'static + Send + Sync>(&self) -> Option<&Events<T>> {
        self.resource::<Events<T>>()
    }

    /// Returns a mutable message queue. Legacy name of [`World::messages_mut`].
    pub fn events_mut<T: 'static + Send + Sync>(&mut self) -> Option<&mut Events<T>> {
        self.resource_mut::<Events<T>>()
    }

    /// Returns the queue of a message type, or `None` if it is not registered.
    pub fn messages<T: 'static + Send + Sync>(&self) -> Option<&Events<T>> {
        self.events::<T>()
    }

    /// Returns the mutable queue of a message type, or `None` if it is not registered.
    pub fn messages_mut<T: 'static + Send + Sync>(&mut self) -> Option<&mut Events<T>> {
        self.events_mut::<T>()
    }

    fn ensure_archetype(&mut self, signature: Vec<TypeId>) {
        if self.archetypes.contains_key(&signature) {
            return;
        }
        self.archetypes
            .insert(signature.clone(), Archetype::new(signature, HashMap::new()));
    }

    /// Takes an entity out of its archetype.
    ///
    /// Returns its component values and empty columns of the same types, which can be
    /// used to create the next archetype.
    fn remove_from_current_archetype(
        &mut self,
        entity: Entity,
    ) -> (Vec<ComponentValue>, ColumnTemplates) {
        let (signature, _) = self
            .locations
            .remove(&entity)
            .expect("live entity has a location");
        let archetype = self.archetypes.get_mut(&signature).unwrap();
        let columns = archetype
            .columns
            .iter()
            .map(|(type_id, column)| (*type_id, column.empty()))
            .collect();
        let values = archetype.remove_entity(entity).unwrap();
        self.refresh_locations(&signature);
        (values, columns)
    }

    fn move_entity(
        &mut self,
        entity: Entity,
        signature: Vec<TypeId>,
        values: Vec<ComponentValue>,
        columns: ColumnTemplates,
    ) {
        self.invalidate_query_cache();
        self.ensure_archetype_with_columns(&signature, columns);
        let archetype = self.archetypes.get_mut(&signature).unwrap();
        archetype.add_entity(entity, values);
        self.locations
            .insert(entity, (signature.clone(), archetype.entities.len() - 1));
    }

    fn ensure_archetype_with_columns(&mut self, signature: &[TypeId], columns: ColumnTemplates) {
        if self.archetypes.contains_key(signature) {
            return;
        }
        for type_id in signature {
            assert!(
                columns.contains_key(type_id),
                "every archetype component has a column"
            );
        }
        self.archetypes.insert(
            signature.to_vec(),
            Archetype::new(signature.to_vec(), columns),
        );
    }

    /// Updates the stored rows of all entities in one archetype.
    fn refresh_locations(&mut self, signature: &[TypeId]) {
        let archetype = self.archetypes.get(signature).unwrap();
        for (row, entity) in archetype.entities.iter().copied().enumerate() {
            self.locations.insert(entity, (signature.to_vec(), row));
        }
    }

    fn mark_component_changed(&mut self, entity: Entity, type_id: TypeId, added: bool) {
        self.next_component_generation = self.next_component_generation.wrapping_add(1);
        self.component_changes
            .insert((entity, type_id), self.next_component_generation);
        if added {
            self.added_components.insert((entity, type_id));
        }
        self.changed_components.insert(type_id);
    }

    pub(crate) fn mark_component_type_changed(&mut self, entity: Entity, type_id: TypeId) {
        self.mark_component_changed(entity, type_id, false);
    }
}

fn update_messages<T: 'static + Send + Sync>(world: &mut World) {
    if let Some(events) = world.resources.get_mut(&TypeId::of::<Events<T>>()) {
        events
            .downcast_mut::<Events<T>>()
            .expect("event resource type matches")
            .update();
    }
}

/// A sort key that gives component signatures a canonical order.
fn type_id_key(type_id: &TypeId) -> u64 {
    let mut hasher = DefaultHasher::new();
    type_id.hash(&mut hasher);
    hasher.finish()
}
