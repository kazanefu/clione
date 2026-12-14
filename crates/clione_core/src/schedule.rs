use std::{
    any::{Any, TypeId},
    collections::HashMap,
    fmt,
    sync::Arc,
};

use crate::{State, SystemContext, World};

type Transition = Option<Box<dyn Any + Send + Sync>>;
type TransitionConsumer = Box<dyn Fn(&mut World) -> Option<Transition> + Send + Sync>;
type PreviousStateMatcher = Box<dyn Fn(&dyn Any) -> bool + Send + Sync>;

/// Registers systems that run when a state is entered.
pub struct OnEnter<S>(pub S);

/// Registers systems that run when a state is exited.
pub struct OnExit<S>(pub S);

/// Registers systems that run when at least one event of `E` exists.
pub struct OnEvent<E>(std::marker::PhantomData<E>);

/// Alias for an event condition using Bevy's message terminology.
pub type OnMessage<E> = OnEvent<E>;

impl<E> OnEvent<E> {
    /// Creates an event lifecycle target.
    pub const fn new() -> Self {
        Self(std::marker::PhantomData)
    }
}

impl<E> Default for OnEvent<E> {
    fn default() -> Self {
        Self::new()
    }
}

/// Type-erased target used by [`Schedule::add_systems`].
pub enum ScheduleTarget {
    /// A regular execution stage.
    Stage(ScheduleStage),
    /// A state-enter lifecycle target.
    OnEnter {
        /// Type identifier of the state resource.
        state_type: TypeId,
        /// Consumes the pending state transition.
        consume_transition: TransitionConsumer,
        /// Checks whether the current state matches.
        matches: Box<dyn Fn(&World) -> bool + Send + Sync>,
    },
    /// A state-exit lifecycle target.
    OnExit {
        /// Type identifier of the state resource.
        state_type: TypeId,
        /// Checks whether the previous state matches.
        matches: PreviousStateMatcher,
    },
    /// An event lifecycle target.
    OnEvent {
        /// Checks whether an event is pending.
        matches: Box<dyn Fn(&World) -> bool + Send + Sync>,
    },
}

/// A system that obtains its data through [`SystemContext`].
pub trait ParamSystem {
    /// Executes the parameter system.
    fn run(&mut self, world: &mut World);

    /// Executes the system with its stable scheduler identity.
    fn run_with_id(&mut self, world: &mut World, system_id: usize) {
        let _ = system_id;
        self.run(world);
    }
}

impl<F> ParamSystem for F
where
    F: for<'world> FnMut(&'world mut SystemContext<'world>),
{
    fn run(&mut self, world: &mut World) {
        let mut context = world.system_context();
        self(&mut context);
    }

    /// Executes the parameter system with its stable scheduler identity.
    fn run_with_id(&mut self, world: &mut World, system_id: usize) {
        let mut context = world.system_context_for(system_id);
        self(&mut context);
    }
}

pub struct Direct;
pub struct WithContext;

pub trait IntoSystem<M> {
    type System: System;
    fn into_system(self) -> Self::System;
}

impl<F: System> IntoSystem<Direct> for F {
    type System = F;
    fn into_system(self) -> Self::System {
        self
    }
}

impl<F: ParamSystem> IntoSystem<WithContext> for F {
    type System = ParamSystemAdapter<F>;
    fn into_system(self) -> Self::System {
        ParamSystemAdapter { system: self }
    }
}

/// A target accepted by [`Schedule::add_systems`].
pub trait IntoScheduleTarget {
    /// Converts the public target into an internal schedule target.
    fn into_schedule_target(self) -> ScheduleTarget;
}

impl IntoScheduleTarget for ScheduleStage {
    fn into_schedule_target(self) -> ScheduleTarget {
        ScheduleTarget::Stage(self)
    }
}

impl<S> IntoScheduleTarget for OnEnter<S>
where
    S: PartialEq + Clone + Send + Sync + 'static,
{
    fn into_schedule_target(self) -> ScheduleTarget {
        let state = self.0;
        ScheduleTarget::OnEnter {
            state_type: TypeId::of::<S>(),
            consume_transition: Box::new(|world| {
                world
                    .resource_mut::<State<S>>()
                    .and_then(|state| state.take_transition())
                    .map(|previous| {
                        previous.map(|previous| Box::new(previous) as Box<dyn Any + Send + Sync>)
                    })
            }),
            matches: Box::new(move |world| {
                world
                    .resource::<State<S>>()
                    .is_some_and(|current| current.get() == &state)
            }),
        }
    }
}

impl<S> IntoScheduleTarget for OnExit<S>
where
    S: PartialEq + Clone + Send + Sync + 'static,
{
    fn into_schedule_target(self) -> ScheduleTarget {
        let state = self.0;
        ScheduleTarget::OnExit {
            state_type: TypeId::of::<S>(),
            matches: Box::new(move |previous| {
                previous
                    .downcast_ref::<S>()
                    .is_some_and(|previous| previous == &state)
            }),
        }
    }
}

impl<E> IntoScheduleTarget for OnEvent<E>
where
    E: Send + Sync + 'static,
{
    fn into_schedule_target(self) -> ScheduleTarget {
        ScheduleTarget::OnEvent {
            matches: Box::new(|world| {
                world
                    .events::<E>()
                    .is_some_and(|events| events.iter().next().is_some())
            }),
        }
    }
}

/// A mutable system that runs against the ECS world.
pub trait System {
    /// Executes the system against a mutable world.
    fn run(&mut self, world: &mut World);

    /// Executes the system with its stable scheduler identity.
    fn run_with_id(&mut self, world: &mut World, system_id: usize) {
        let _ = system_id;
        self.run(world);
    }
}

impl<F> System for F
where
    F: FnMut(&mut World),
{
    fn run(&mut self, world: &mut World) {
        self(world);
    }
}

pub struct ParamSystemAdapter<F> {
    system: F,
}

impl<F> System for ParamSystemAdapter<F>
where
    F: ParamSystem,
{
    fn run(&mut self, world: &mut World) {
        self.system.run(world);
    }

    fn run_with_id(&mut self, world: &mut World, system_id: usize) {
        self.system.run_with_id(world, system_id);
    }
}

/// A system that only observes the world and can run in parallel.
pub trait ReadOnlySystem: Send + Sync {
    /// Executes the system while observing an immutable world.
    fn run(&self, world: &World);
}

impl<F> ReadOnlySystem for F
where
    F: Fn(&World) + Send + Sync,
{
    fn run(&self, world: &World) {
        self(world);
    }
}

/// Stable handle for a mutable system in a schedule.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SystemId(usize);

/// A type-level tag used to group systems for ordering constraints.
///
/// System sets do not create execution containers. Systems remain in their
/// registered [`ScheduleStage`] and are ordered by dependencies between sets.
/// The concrete type identifies the set; values of the same type refer to the
/// same set.
///
/// ```
/// use clione_core::{App, ScheduleStage, SystemSet, World};
///
/// struct InputSet;
/// struct GameplaySet;
/// impl SystemSet for InputSet {}
/// impl SystemSet for GameplaySet {}
///
/// let mut app = App::new();
/// app.add_set_dependency(InputSet, GameplaySet).unwrap();
/// app.add_systems_in_set(ScheduleStage::Update, GameplaySet, |_world: &mut World| {});
/// app.add_systems_in_set(ScheduleStage::Update, InputSet, |_world: &mut World| {});
/// ```
pub trait SystemSet: Send + Sync + 'static {}

/// The fixed execution phases of a game tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(usize)]
pub enum ScheduleStage {
    /// Runs once before the first game tick.
    Startup = 0,
    /// Runs before input translation.
    PreInput = 1,
    /// Processes input and maps it to game state.
    Input = 2,
    /// Runs before the update phase.
    PreUpdate = 3,
    /// Runs simulation and game rules.
    Update = 4,
    /// Runs zero or more times per frame at a fixed timestep.
    FixedUpdate = 5,
    /// Applies cleanup and deferred structural changes.
    PostUpdate = 6,
    /// Builds render data from the world.
    RenderPrepare = 7,
    /// Emits render data to the terminal.
    Render = 8,
}

impl fmt::Display for ScheduleStage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Startup => "Startup",
            Self::PreInput => "PreInput",
            Self::Input => "Input",
            Self::PreUpdate => "PreUpdate",
            Self::Update => "Update",
            Self::FixedUpdate => "FixedUpdate",
            Self::PostUpdate => "PostUpdate",
            Self::RenderPrepare => "RenderPrepare",
            Self::Render => "Render",
        };
        formatter.write_str(name)
    }
}

/// Errors returned while building a schedule dependency graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScheduleError {
    /// A dependency refers to a system that is not in this schedule.
    UnknownSystem,
    /// A dependency would create a cycle.
    Cycle,
    /// A dependency points from a later stage to an earlier stage.
    InvalidStageOrder,
    /// Requested a system that is not in this schedule.
    SystemNotFound,
    /// Attempted to register a system that already exists in this schedule.
    SystemAlreadyExists,
}

struct SystemNode {
    stage: ScheduleStage,
    set: Option<TypeId>,
    system: Box<dyn System>,
    dependencies: Vec<SystemId>,
}

struct ReadOnlyNode {
    stage: ScheduleStage,
    system: Arc<dyn ReadOnlySystem>,
}

struct OnEnterNode {
    state_type: TypeId,
    consume_transition: TransitionConsumer,
    matches: Box<dyn Fn(&World) -> bool + Send + Sync>,
    system: Box<dyn System>,
}

struct OnExitNode {
    state_type: TypeId,
    matches: PreviousStateMatcher,
    system: Box<dyn System>,
}

struct OnEventNode {
    matches: Box<dyn Fn(&World) -> bool + Send + Sync>,
    system: Box<dyn System>,
}

/// An ordered collection of ECS systems.
#[derive(Default)]
pub struct Schedule {
    systems: Vec<SystemNode>,
    read_only_systems: Vec<ReadOnlyNode>,
    on_enter_systems: Vec<OnEnterNode>,
    on_exit_systems: Vec<OnExitNode>,
    on_event_systems: Vec<OnEventNode>,
    startup_ran: bool,
    system_ids: HashMap<TypeId, SystemId>,
    set_dependencies: Vec<(TypeId, TypeId)>,
    execution_order_cache: [Vec<SystemId>; ScheduleStage::COUNT],
    dirty_stages: [bool; ScheduleStage::COUNT],
}

impl Schedule {
    /// Creates an empty schedule.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a mutable system and returns its handle.
    pub fn add_system<S>(
        &mut self,
        stage: ScheduleStage,
        system: S,
    ) -> Result<SystemId, ScheduleError>
    where
        S: System + 'static,
    {
        let id = self.register_system::<_, S, _>(stage, system, None)?;
        self.system_ids.entry(TypeId::of::<S>()).or_insert(id);
        Ok(id)
    }

    /// Adds a system to a stage and tags it with a type-identified system set.
    ///
    /// The set does not own or execute the system; it only participates in
    /// ordering constraints added with [`Schedule::add_set_dependency`].
    pub fn add_systems_in_set<S, F, M>(
        &mut self,
        stage: ScheduleStage,
        _set: S,
        system: F,
    ) -> Result<SystemId, ScheduleError>
    where
        S: SystemSet,
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        let system = system.into_system();
        let id = self.register_system::<_, F, M>(stage, system, Some(TypeId::of::<S>()))?;
        if let Err(error) = self.validate_ordering() {
            self.systems.pop();
            self.mark_order_dirty();
            return Err(error);
        }
        self.system_ids.entry(TypeId::of::<F>()).or_insert(id);
        Ok(id)
    }

    /// Adds a read-only system for execution by `run_parallel`.
    pub fn add_read_only_system<S>(&mut self, stage: ScheduleStage, system: S)
    where
        S: ReadOnlySystem + 'static,
    {
        self.read_only_systems.push(ReadOnlyNode {
            stage,
            system: Arc::new(system),
        });
    }

    /// Adds a system to a stage or state lifecycle target.
    pub fn add_systems<T, F, M>(&mut self, target: T, system: F) -> Result<(), ScheduleError>
    where
        T: IntoScheduleTarget,
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        let system = system.into_system();
        match target.into_schedule_target() {
            ScheduleTarget::Stage(stage) => {
                let id = self.register_system::<_, F, _>(stage, system, None)?;
                self.system_ids.entry(TypeId::of::<F>()).or_insert(id);
            }
            ScheduleTarget::OnEnter {
                state_type,
                consume_transition,
                matches,
            } => self.on_enter_systems.push(OnEnterNode {
                state_type,
                consume_transition,
                matches,
                system: Box::new(system),
            }),
            ScheduleTarget::OnExit {
                state_type,
                matches,
            } => self.on_exit_systems.push(OnExitNode {
                state_type,
                matches,
                system: Box::new(system),
            }),
            ScheduleTarget::OnEvent { matches } => self.on_event_systems.push(OnEventNode {
                matches,
                system: Box::new(system),
            }),
        }
        Ok(())
    }

    /// Adds a system that receives a [`SystemContext`].
    pub fn add_param_system<F>(&mut self, stage: ScheduleStage, system: F) -> SystemId
    where
        F: ParamSystem + 'static,
    {
        let id = SystemId(self.systems.len());
        self.systems.push(SystemNode {
            stage,
            set: None,
            system: Box::new(ParamSystemAdapter { system }),
            dependencies: Vec::new(),
        });
        self.mark_order_dirty();
        id
    }

    /// Adds a system that runs when the typed state enters `state`.
    pub fn add_on_enter<S, F>(&mut self, state: S, system: F)
    where
        S: PartialEq + Clone + Send + Sync + 'static,
        F: System + 'static,
    {
        self.add_systems(OnEnter(state), system).expect(
            "adding OnEnter system should not fail because it does not depend on other systems",
        );
    }

    /// Adds a system that runs when the typed state exits `state`.
    pub fn add_on_exit<S, F>(&mut self, state: S, system: F)
    where
        S: PartialEq + Clone + Send + Sync + 'static,
        F: System + 'static,
    {
        self.add_systems(OnExit(state), system).expect(
            "adding OnEnter system should not fail because it does not depend on other systems",
        );
    }

    /// Makes `before` run before `after`.
    pub fn add_dependency(
        &mut self,
        before: SystemId,
        after: SystemId,
    ) -> Result<(), ScheduleError> {
        let Some(before_stage) = self.systems.get(before.0).map(|node| node.stage) else {
            return Err(ScheduleError::UnknownSystem);
        };
        let Some(after_stage) = self.systems.get(after.0).map(|node| node.stage) else {
            return Err(ScheduleError::UnknownSystem);
        };
        if before_stage as u8 > after_stage as u8 {
            return Err(ScheduleError::InvalidStageOrder);
        }
        if before == after || self.systems[after.0].dependencies.contains(&before) {
            return Err(ScheduleError::Cycle);
        }
        self.systems[after.0].dependencies.push(before);
        self.mark_order_dirty();
        if self.validate_ordering().is_err() {
            self.systems[after.0].dependencies.pop();
            self.mark_order_dirty();
            return Err(ScheduleError::Cycle);
        }
        Ok(())
    }

    /// Makes every system in `before` run before every system in `after`.
    ///
    /// The constraint can be configured before either set has systems. Systems
    /// added later are checked against the existing constraints.
    pub fn add_set_dependency<Before, After>(
        &mut self,
        _before: Before,
        _after: After,
    ) -> Result<(), ScheduleError>
    where
        Before: SystemSet,
        After: SystemSet,
    {
        let dependency = (TypeId::of::<Before>(), TypeId::of::<After>());
        if dependency.0 == dependency.1 {
            return Err(ScheduleError::Cycle);
        }
        if self.set_dependencies.contains(&dependency) {
            return Ok(());
        }
        self.set_dependencies.push(dependency);
        self.mark_order_dirty();
        if let Err(error) = self.validate_ordering() {
            self.set_dependencies.pop();
            self.mark_order_dirty();
            return Err(error);
        }
        Ok(())
    }

    /// Runs one stage in dependency order.
    pub fn run_stage(&mut self, stage: ScheduleStage, world: &mut World) {
        let _order = self
            .update_execution_order(stage)
            .expect("schedule dependencies must be valid");
        for id in &self.execution_order_cache[stage as usize] {
            self.systems[id.0].system.run_with_id(world, id.0);
            world.flush_commands();
        }
    }

    /// Runs one fixed-update stage.
    pub fn run_fixed_update(&mut self, world: &mut World) {
        self.run_stage(ScheduleStage::FixedUpdate, world);
    }

    /// Runs systems whose event type has pending events.
    pub fn run_on_event(&mut self, world: &mut World) {
        let mut systems = std::mem::take(&mut self.on_event_systems);
        let matching: Vec<_> = (0..systems.len())
            .filter(|&index| (systems[index].matches)(world))
            .collect();
        for index in matching {
            let system_id = systems[index].system.as_mut() as *mut dyn System as *const () as usize;
            systems[index].system.run_with_id(world, system_id);
            world.flush_commands();
        }
        self.on_event_systems = systems;
    }

    /// Runs startup systems once. Repeated calls are no-ops.
    pub fn run_startup(&mut self, world: &mut World) {
        if self.startup_ran {
            return;
        }
        self.run_stage(ScheduleStage::Startup, world);
        self.startup_ran = true;
    }

    /// Runs all systems registered for state enter and exit transitions.
    ///
    /// Each state type is checked once, so callers do not need to name every
    /// registered `State<S>` in the game loop.
    pub fn run_on_enter(&mut self, world: &mut World) {
        let systems = &self.on_enter_systems;
        let mut transitions = HashMap::new();
        for node in systems {
            if transitions.contains_key(&node.state_type) {
                continue;
            }
            if let Some(previous) = (node.consume_transition)(world) {
                transitions.insert(node.state_type, previous);
            }
        }

        let mut systems = std::mem::take(&mut self.on_exit_systems);
        let matching: Vec<_> = (0..systems.len())
            .filter(|&index| {
                transitions
                    .get(&systems[index].state_type)
                    .and_then(|previous| previous.as_ref())
                    .is_some_and(|previous| (systems[index].matches)(previous.as_ref()))
            })
            .collect();
        for index in matching {
            let system_id = systems[index].system.as_mut() as *mut dyn System as *const () as usize;
            systems[index].system.run_with_id(world, system_id);
            world.flush_commands();
        }
        self.on_exit_systems = systems;

        let mut systems = std::mem::take(&mut self.on_enter_systems);
        let matching: Vec<_> = (0..systems.len())
            .filter(|&index| {
                transitions.contains_key(&systems[index].state_type)
                    && (systems[index].matches)(world)
            })
            .collect();
        for index in matching {
            let system_id = systems[index].system.as_mut() as *mut dyn System as *const () as usize;
            systems[index].system.run_with_id(world, system_id);
            world.flush_commands();
        }
        self.on_enter_systems = systems;
    }

    /// Runs mutable systems in each regular tick stage, serially.
    pub fn run(&mut self, world: &mut World) {
        for stage in ScheduleStage::TICK {
            self.run_stage(stage, world);
        }
    }

    /// Runs mutable systems serially and read-only systems concurrently in each
    /// regular tick stage.
    pub fn run_parallel(&mut self, world: &mut World) {
        for stage in ScheduleStage::TICK {
            self.run_stage(stage, world);
            let systems: Vec<_> = self
                .read_only_systems
                .iter()
                .filter(|node| node.stage == stage)
                .map(|node| Arc::clone(&node.system))
                .collect();
            let shared_world: &World = &*world;
            std::thread::scope(|scope| {
                for system in systems {
                    scope.spawn(move || system.run(shared_world));
                }
            });
        }
    }

    fn update_execution_order<'a>(
        &'a mut self,
        stage: ScheduleStage,
    ) -> Result<&'a Vec<SystemId>, ScheduleError> {
        let stage_index = stage as usize;
        if self.dirty_stages[stage_index] {
            let ids: Vec<_> = self
                .systems
                .iter()
                .enumerate()
                .filter_map(|(index, node)| (node.stage == stage).then_some(SystemId(index)))
                .collect();
            let mut order = Vec::with_capacity(ids.len());
            let mut remaining = ids;
            while !remaining.is_empty() {
                let next = remaining.iter().position(|id| {
                    let node = &self.systems[id.0];
                    let direct_dependencies_satisfied = node
                        .dependencies
                        .iter()
                        .all(|dependency| !remaining.contains(dependency));
                    let set_dependencies_satisfied = node.set.map_or(true, |node_set| {
                        self.set_dependencies
                            .iter()
                            .filter(|(_, after)| *after == node_set)
                            .all(|(before, _)| {
                                self.systems.iter().enumerate().all(|(index, candidate)| {
                                    candidate.set != Some(*before)
                                        || !remaining.contains(&SystemId(index))
                                })
                            })
                    });
                    direct_dependencies_satisfied && set_dependencies_satisfied
                });
                let Some(index) = next else {
                    return Err(ScheduleError::Cycle);
                };
                order.push(remaining.remove(index));
            }
            self.execution_order_cache[stage_index] = order;
            self.dirty_stages[stage_index] = false;
        }
        Ok(&self.execution_order_cache[stage_index])
    }

    fn mark_order_dirty(&mut self) {
        self.dirty_stages.fill(true);
    }

    fn validate_ordering(&mut self) -> Result<(), ScheduleError> {
        let mut sets = Vec::new();
        for (before, after) in &self.set_dependencies {
            if !sets.contains(before) {
                sets.push(*before);
            }
            if !sets.contains(after) {
                sets.push(*after);
            }
        }
        let mut remaining = sets;
        while !remaining.is_empty() {
            let next = remaining.iter().position(|set| {
                self.set_dependencies
                    .iter()
                    .all(|(before, after)| after != set || !remaining.contains(before))
            });
            let Some(index) = next else {
                return Err(ScheduleError::Cycle);
            };
            remaining.remove(index);
        }

        for (before_set, after_set) in &self.set_dependencies {
            for before in self
                .systems
                .iter()
                .filter(|system| system.set == Some(*before_set))
            {
                for after in self
                    .systems
                    .iter()
                    .filter(|system| system.set == Some(*after_set))
                {
                    if before.stage as usize > after.stage as usize {
                        return Err(ScheduleError::InvalidStageOrder);
                    }
                }
            }
        }

        for stage in ScheduleStage::ALL {
            self.update_execution_order(stage)?;
        }
        Ok(())
    }

    fn register_system<S, F, M>(
        &mut self,
        stage: ScheduleStage,
        system: S,
        set: Option<TypeId>,
    ) -> Result<SystemId, ScheduleError>
    where
        S: System + 'static,
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        if self.id_from_type::<F, M>().is_ok() {
            return Err(ScheduleError::SystemAlreadyExists);
        }
        let id = SystemId(self.systems.len());
        self.systems.push(SystemNode {
            stage,
            set,
            system: Box::new(system),
            dependencies: Vec::new(),
        });
        self.mark_order_dirty();
        Ok(id)
    }

    /// Returns the stable identifier of a system registered with [`Schedule::add_system`]
    /// or [`Schedule::add_systems`].
    pub fn id<F, M>(&self, _: F) -> Result<SystemId, ScheduleError>
    where
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        self.id_from_type::<F, _>()
    }
    fn id_from_type<F: IntoSystem<M> + 'static, M: 'static>(
        &self,
    ) -> Result<SystemId, ScheduleError> {
        self.system_ids
            .get(&TypeId::of::<F>())
            .copied()
            .ok_or(ScheduleError::SystemNotFound)
    }
}

impl ScheduleStage {
    const ALL: [Self; 9] = [
        Self::Startup,
        Self::PreInput,
        Self::Input,
        Self::PreUpdate,
        Self::Update,
        Self::FixedUpdate,
        Self::PostUpdate,
        Self::RenderPrepare,
        Self::Render,
    ];

    const TICK: [Self; 7] = [
        Self::PreInput,
        Self::Input,
        Self::PreUpdate,
        Self::Update,
        Self::PostUpdate,
        Self::RenderPrepare,
        Self::Render,
    ];
    const COUNT: usize = 9;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct InputSet;
    struct GameplaySet;

    impl SystemSet for InputSet {}
    impl SystemSet for GameplaySet {}

    #[test]
    fn execution_order_cache_is_reused_between_runs_and_refreshed_after_set_changes() {
        let mut world = World::new();
        let mut schedule = Schedule::new();
        let stage_index = ScheduleStage::Update as usize;

        schedule
            .add_systems_in_set(ScheduleStage::Update, InputSet, |_world: &mut World| {})
            .unwrap();
        assert!(!schedule.dirty_stages[stage_index]);

        schedule.run_stage(ScheduleStage::Update, &mut world);
        let cached_order = schedule.execution_order_cache[stage_index].as_ptr();
        schedule.run_stage(ScheduleStage::Update, &mut world);
        assert_eq!(
            schedule.execution_order_cache[stage_index].as_ptr(),
            cached_order
        );
        assert!(!schedule.dirty_stages[stage_index]);

        schedule.add_set_dependency(InputSet, GameplaySet).unwrap();
        schedule
            .add_systems_in_set(ScheduleStage::Update, GameplaySet, |_world: &mut World| {})
            .unwrap();
        assert!(!schedule.dirty_stages[stage_index]);
    }
}
