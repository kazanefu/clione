use std::{any::TypeId, marker::PhantomData};

use crate::{Entity, World};

/// A query filter matching entities that received component `T` this tick.
///
/// Replacing an existing component does not count as adding it. Like for
/// [`Changed`], the flags are cleared at the end of every tick.
#[derive(Debug, Clone, Copy, Default)]
pub struct Added<T>(PhantomData<fn() -> T>);

/// A query filter matching entities whose component `T` was added, replaced, or
/// mutably accessed this tick.
///
/// Fetching `&mut T` counts as a change even if the value stays the same. Flags are
/// cleared at the end of every tick, so a system only sees changes made earlier in
/// the same tick or between ticks.
#[derive(Debug, Clone, Copy, Default)]
pub struct Changed<T>(PhantomData<fn() -> T>);

/// A query filter matching entities that have component `T`, without reading it.
#[derive(Debug, Clone, Copy, Default)]
pub struct With<T>(PhantomData<fn() -> T>);

/// A query filter matching entities that do not have component `T`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Without<T>(PhantomData<fn() -> T>);

impl<T> Added<T> {
    /// Creates an [`Added`] filter.
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> Changed<T> {
    /// Creates a [`Changed`] filter.
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> With<T> {
    /// Creates a [`With`] filter.
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> Without<T> {
    /// Creates a [`Without`] filter.
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

/// The components and filters read by a [`Query`].
///
/// Implemented for `&T`, the filters [`With`], [`Without`], [`Added`], and
/// [`Changed`], and tuples of two to eight of these, such as
/// `(&Position, &Velocity)`.
pub trait QuerySpec<'world> {
    /// The item yielded for one matching entity.
    type Item;

    /// Returns component types required by the query.
    fn component_types() -> Vec<TypeId>;

    /// Fetches the item of one entity, or `None` if it does not match.
    ///
    /// # Safety
    ///
    /// `world` must be a valid reference for `'world`.
    unsafe fn fetch(world: &'world World, entity: Entity) -> Option<Self::Item>;
}

/// The components and filters accessed by a [`QueryMut`].
///
/// Implemented for the same types as [`QuerySpec`] and additionally for `&mut T`,
/// such as in `(&mut Position, &Velocity)`.
pub trait QueryMutSpec<'world> {
    /// The item yielded for one matching entity.
    type Item;

    /// Returns component types required by the query.
    fn component_types() -> Vec<TypeId>;

    /// Returns component types mutably accessed by the query.
    fn mutable_component_types() -> Vec<TypeId> {
        Vec::new()
    }

    /// Fetches the item of one entity, or `None` if it does not match.
    ///
    /// # Safety
    ///
    /// `world` must be uniquely borrowed for `'world` and the query must not
    /// request the same component type twice.
    unsafe fn fetch(world: &'world mut World, entity: Entity) -> Option<Self::Item>;
}

impl<'world, T: 'static + Send + Sync> QuerySpec<'world> for &'world T {
    type Item = &'world T;

    fn component_types() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    unsafe fn fetch(world: &'world World, entity: Entity) -> Option<Self::Item> {
        world.get(entity)
    }
}

impl<'world, T: 'static + Send + Sync> QueryMutSpec<'world> for &'world T {
    type Item = &'world T;

    fn component_types() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    unsafe fn fetch(world: &'world mut World, entity: Entity) -> Option<Self::Item> {
        world.get(entity)
    }
}

impl<'world, T: 'static + Send + Sync> QueryMutSpec<'world> for &'world mut T {
    type Item = &'world mut T;

    fn component_types() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    fn mutable_component_types() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    unsafe fn fetch(world: &'world mut World, entity: Entity) -> Option<Self::Item> {
        world.get_mut_untracked(entity)
    }
}

impl<'world, T: 'static + Send + Sync> QuerySpec<'world> for Added<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        Vec::new()
    }

    unsafe fn fetch(world: &'world World, entity: Entity) -> Option<Self::Item> {
        world.is_component_added::<T>(entity).then(Self::new)
    }
}

impl<'world, T: 'static + Send + Sync> QuerySpec<'world> for Changed<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        Vec::new()
    }

    unsafe fn fetch(world: &'world World, entity: Entity) -> Option<Self::Item> {
        world
            .is_entity_component_changed::<T>(entity)
            .then(Self::new)
    }
}

impl<'world, T: 'static + Send + Sync> QueryMutSpec<'world> for Added<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        Vec::new()
    }

    unsafe fn fetch(world: &'world mut World, entity: Entity) -> Option<Self::Item> {
        world.is_component_added::<T>(entity).then(Self::new)
    }
}

impl<'world, T: 'static + Send + Sync> QueryMutSpec<'world> for Changed<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        Vec::new()
    }

    unsafe fn fetch(world: &'world mut World, entity: Entity) -> Option<Self::Item> {
        world
            .is_entity_component_changed::<T>(entity)
            .then(Self::new)
    }
}

impl<'world, T: 'static + Send + Sync> QuerySpec<'world> for With<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    unsafe fn fetch(world: &'world World, entity: Entity) -> Option<Self::Item> {
        world.get::<T>(entity).map(|_| Self::new())
    }
}

impl<'world, T: 'static + Send + Sync> QuerySpec<'world> for Without<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        Vec::new()
    }

    unsafe fn fetch(world: &'world World, entity: Entity) -> Option<Self::Item> {
        world.get::<T>(entity).is_none().then(Self::new)
    }
}

impl<'world, T: 'static + Send + Sync> QueryMutSpec<'world> for With<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        vec![TypeId::of::<T>()]
    }

    unsafe fn fetch(world: &'world mut World, entity: Entity) -> Option<Self::Item> {
        world.get::<T>(entity).map(|_| Self::new())
    }
}

impl<'world, T: 'static + Send + Sync> QueryMutSpec<'world> for Without<T> {
    type Item = Self;

    fn component_types() -> Vec<TypeId> {
        Vec::new()
    }

    unsafe fn fetch(world: &'world mut World, entity: Entity) -> Option<Self::Item> {
        world.get::<T>(entity).is_none().then(Self::new)
    }
}

macro_rules! impl_query_tuple {
    ($(($($name:ident),+)),+ $(,)?) => {
        $(
            impl<'world, $($name: QuerySpec<'world>),+> QuerySpec<'world>
                for ($($name,)+)
            {
                type Item = ($($name::Item,)+);

                fn component_types() -> Vec<TypeId> {
                    let mut types = Vec::new();
                    $(types.extend($name::component_types());)+
                    types
                }

                unsafe fn fetch(
                    world: &'world World,
                    entity: Entity,
                ) -> Option<Self::Item> {
                    Some(($(unsafe { $name::fetch(world, entity) }?,)+))
                }
            }

            impl<'world, $($name: QueryMutSpec<'world>),+> QueryMutSpec<'world>
                for ($($name,)+)
            {
                type Item = ($($name::Item,)+);

                fn component_types() -> Vec<TypeId> {
                    let mut types = Vec::new();
                    $(types.extend($name::component_types());)+
                    types
                }

                fn mutable_component_types() -> Vec<TypeId> {
                    let mut types = Vec::new();
                    $(types.extend($name::mutable_component_types());)+
                    types
                }

                unsafe fn fetch(
                    world: &'world mut World,
                    entity: Entity,
                ) -> Option<Self::Item> {
                    let world = world as *mut World;
                    Some((
                        $(unsafe { $name::fetch(&mut *world, entity) }?,)+
                    ))
                }
            }
        )+
    };
}

impl_query_tuple! {
    (A, B),
    (A, B, C),
    (A, B, C, D),
    (A, B, C, D, E),
    (A, B, C, D, E, F),
    (A, B, C, D, E, F, G),
    (A, B, C, D, E, F, G, H),
}

/// A read-only query over the entities that match `Q`.
///
/// ```
/// use clione_core::{With, World};
///
/// struct Player;
/// struct Health(u32);
///
/// let mut world = World::new();
/// let player = world.spawn();
/// world.insert(player, Player);
/// world.insert(player, Health(10));
///
/// let query = world.query::<(&Health, With<Player>)>();
/// for (entity, (health, _)) in query.iter() {
///     assert_eq!(entity, player);
///     assert_eq!(health.0, 10);
/// }
/// ```
pub struct Query<'world, Q: QuerySpec<'world>> {
    world: *const World,
    entities: Vec<Entity>,
    marker: PhantomData<&'world Q>,
}

impl<'world, Q: QuerySpec<'world>> Query<'world, Q> {
    pub(crate) fn new(world: &'world World, entities: Vec<Entity>) -> Self {
        Self {
            world: world as *const World,
            entities,
            marker: PhantomData,
        }
    }

    pub(crate) fn from_raw(world: *const World, entities: Vec<Entity>) -> Self {
        Self {
            world,
            entities,
            marker: PhantomData,
        }
    }

    /// Iterates over the matching entities and their items in entity index order.
    pub fn iter(&self) -> impl Iterator<Item = (Entity, Q::Item)> + '_ {
        self.entities
            .iter()
            .filter_map(|&entity| Some((entity, unsafe { Q::fetch(&*self.world, entity) }?)))
    }

    /// Returns the item of one entity, or `None` if it does not match.
    pub fn get(&self, entity: Entity) -> Option<Q::Item> {
        unsafe { Q::fetch(&*self.world, entity) }
    }

    /// Counts the matching entities by evaluating the query.
    pub fn len(&self) -> usize {
        self.iter().count()
    }

    /// Returns whether no entity matches.
    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }
}

/// A query over the entities that match `Q`, with mutable access where requested.
///
/// ```
/// use clione_core::World;
///
/// struct Position(f32);
/// struct Velocity(f32);
///
/// let mut world = World::new();
/// let entity = world.spawn();
/// world.insert(entity, Position(0.0));
/// world.insert(entity, Velocity(2.0));
///
/// let mut query = world.query_mut::<(&mut Position, &Velocity)>();
/// for (_entity, (position, velocity)) in query.iter_mut() {
///     position.0 += velocity.0;
/// }
/// assert_eq!(world.get::<Position>(entity).unwrap().0, 2.0);
/// ```
pub struct QueryMut<'world, Q: QueryMutSpec<'world>> {
    world: *mut World,
    entities: Vec<Entity>,
    /// The mutably accessed types, listed once instead of for every item.
    mutable_types: Vec<TypeId>,
    marker: PhantomData<&'world mut Q>,
}

impl<'world, Q: QueryMutSpec<'world>> QueryMut<'world, Q> {
    pub(crate) fn new(world: &'world mut World, entities: Vec<Entity>) -> Self {
        assert_unique_types(&Q::component_types());
        Self {
            world: world as *mut World,
            entities,
            mutable_types: Q::mutable_component_types(),
            marker: PhantomData,
        }
    }

    pub(crate) fn from_raw(world: *mut World, entities: Vec<Entity>) -> Self {
        assert_unique_types(&Q::component_types());
        Self {
            world,
            entities,
            mutable_types: Q::mutable_component_types(),
            marker: PhantomData,
        }
    }

    /// Iterates over the matching entities and their items in entity index order.
    ///
    /// Every component fetched as `&mut T` is marked as changed.
    pub fn iter_mut(&mut self) -> QueryMutIter<'_, 'world, Q> {
        QueryMutIter {
            world: self.world,
            entities: self.entities.iter().copied(),
            mutable_types: &self.mutable_types,
            marker: PhantomData,
        }
    }

    /// Returns the item of one entity, or `None` if it does not match.
    pub fn get_mut(&mut self, entity: Entity) -> Option<Q::Item> {
        unsafe { fetch_mut_at::<Q>(self.world, entity, &self.mutable_types) }
    }

    /// Returns the number of candidate entities captured when the query was created.
    ///
    /// Filters such as [`Added`] and [`Changed`] are not evaluated by this count.
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Returns whether the captured candidate list is empty.
    ///
    /// Filters such as [`Added`] and [`Changed`] are not evaluated here.
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }
}

/// Iterator returned by [`QueryMut::iter_mut`].
pub struct QueryMutIter<'query, 'world, Q: QueryMutSpec<'world>> {
    world: *mut World,
    entities: std::iter::Copied<std::slice::Iter<'query, Entity>>,
    mutable_types: &'query [TypeId],
    marker: PhantomData<&'world mut Q>,
}

impl<'query, 'world, Q: QueryMutSpec<'world>> Iterator for QueryMutIter<'query, 'world, Q> {
    type Item = (Entity, Q::Item);

    fn next(&mut self) -> Option<Self::Item> {
        // Skip entities rejected by a filter instead of ending the iteration.
        let (world, mutable_types) = (self.world, self.mutable_types);
        self.entities.find_map(|entity| {
            let item = unsafe { fetch_mut_at::<Q>(world, entity, mutable_types) }?;
            Some((entity, item))
        })
    }
}

/// Fetches one item and marks its mutable components as changed.
///
/// # Safety
///
/// `world` must be valid for `'world`, and the components of `Q` on `entity` must
/// not be borrowed elsewhere.
unsafe fn fetch_mut_at<'world, Q: QueryMutSpec<'world>>(
    world: *mut World,
    entity: Entity,
    mutable_types: &[TypeId],
) -> Option<Q::Item> {
    let item = unsafe { Q::fetch(&mut *world, entity) }?;
    for &type_id in mutable_types {
        unsafe { (&mut *world).mark_component_type_changed(entity, type_id) };
    }
    Some(item)
}

fn assert_unique_types(types: &[TypeId]) {
    for (index, type_id) in types.iter().enumerate() {
        assert!(
            !types[index + 1..].contains(type_id),
            "a query cannot borrow the same component type more than once"
        );
    }
}

/// A query over two components, retained for compatibility.
pub type Query2<'world, A, B> = Query<'world, (&'world A, &'world B)>;
