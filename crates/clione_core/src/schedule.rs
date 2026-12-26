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

/// A target for systems that run when [`State<S>`](State) changes to this value.
///
/// They run at the start of the next tick, after [`OnExit`] systems.
pub struct OnEnter<S>(pub S);

/// A target for systems that run when [`State<S>`](State) changes away from this value.
///
/// They run at the start of the next tick, before [`OnEnter`] systems. The state
/// already has its new value at that point.
pub struct OnExit<S>(pub S);

/// A target for systems that run at the end of a tick in which messages of type `E`
/// are retained.
///
/// [`Messages`](crate::Messages) retains a message until the end of the following
/// tick, so the systems run in both ticks. Use a message reader to handle each
/// message only once.
pub struct OnEvent<E>(std::marker::PhantomData<E>);

/// The preferred name of [`OnEvent`].
pub type OnMessage<E> = OnEvent<E>;

impl<E> OnEvent<E> {
    /// Creates a target for messages of type `E`.
    pub const fn new() -> Self {
        Self(std::marker::PhantomData)
    }
}

impl<E> Default for OnEvent<E> {
    fn default() -> Self {
        Self::new()
    }
}

/// The type-erased form of a target accepted by [`Schedule::add_systems`].
///
/// Use [`ScheduleStage`], [`OnEnter`], [`OnExit`], or [`OnMessage`] instead of
/// creating this directly.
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
        /// Consumes the pending state transition.
        consume_transition: TransitionConsumer,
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
///
/// Implemented for functions and closures that take `&mut SystemContext`.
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

/// Marks an [`IntoSystem`] conversion of a system that takes `&mut World`.
pub struct Direct;
/// Marks an [`IntoSystem`] conversion of a system that takes a [`SystemContext`].
pub struct WithContext;

/// Converts functions of either supported signature into a [`System`].
///
/// `M` only keeps the two implementations apart and is always inferred.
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
    /// Converts the target into its type-erased form.
    fn into_schedule_target(self) -> ScheduleTarget;
}

impl IntoScheduleTarget for ScheduleStage {
    fn into_schedule_target(self) -> ScheduleTarget {
        ScheduleTarget::Stage(self)
    }
}

/// Creates a function that takes the pending transition of [`State<S>`](State).
fn transition_consumer<S>() -> TransitionConsumer
where
    S: PartialEq + Clone + Send + Sync + 'static,
{
    Box::new(|world| {
        world
            .resource_mut::<State<S>>()
            .and_then(|state| state.take_transition())
            .map(|previous| {
                previous.map(|previous| Box::new(previous) as Box<dyn Any + Send + Sync>)
            })
    })
}

impl<S> IntoScheduleTarget for OnEnter<S>
where
    S: PartialEq + Clone + Send + Sync + 'static,
{
    fn into_schedule_target(self) -> ScheduleTarget {
        let state = self.0;
        ScheduleTarget::OnEnter {
            state_type: TypeId::of::<S>(),
            consume_transition: transition_consumer::<S>(),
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
            consume_transition: transition_consumer::<S>(),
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

/// A system with exclusive access to the world.
///
/// Implemented for functions and closures that take `&mut World`.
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

/// Runs a [`ParamSystem`] as a [`System`].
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

/// A system that only observes the world, so several can run concurrently.
///
/// Implemented for thread-safe functions and closures that take `&World`.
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

/// A handle for a system registered in a schedule.
///
/// It is only meaningful for the schedule that returned it.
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

/// The execution phases of a game tick.
///
/// Stages run in declaration order, with two exceptions: `Startup` runs only once,
/// and `FixedUpdate` runs before `PreInput`. See [`App`](crate::App) for the whole
/// tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(usize)]
pub enum ScheduleStage {
    /// Runs once before the first game tick.
    Startup = 0,
    /// Collects raw input and resets per-tick input state.
    PreInput = 1,
    /// Turns collected input into input state.
    Input = 2,
    /// Runs before the update stage. Transforms are propagated here.
    PreUpdate = 3,
    /// Runs game logic. This is the default place for game systems.
    Update = 4,
    /// Runs zero or more times per tick with a constant timestep.
    ///
    /// It runs before `PreInput`, so it sees the input of the previous tick.
    /// [`FixedTime`](crate::FixedTime) sets the timestep.
    FixedUpdate = 5,
    /// Reacts to the results of the update stage. Collisions are detected here.
    PostUpdate = 6,
    /// Draws the world into the output frame.
    RenderPrepare = 7,
    /// Writes the output frame to the terminal.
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

/// Errors returned while registering or ordering systems.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScheduleError {
    /// A dependency refers to a system that is not in this schedule.
    UnknownSystem,
    /// A dependency already exists or would create a cycle.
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
    id: usize,
    state_type: TypeId,
    consume_transition: TransitionConsumer,
    matches: Box<dyn Fn(&World) -> bool + Send + Sync>,
    system: Box<dyn System>,
}

struct OnExitNode {
    id: usize,
    state_type: TypeId,
    consume_transition: TransitionConsumer,
    matches: PreviousStateMatcher,
    system: Box<dyn System>,
}

struct OnEventNode {
    id: usize,
    matches: Box<dyn Fn(&World) -> bool + Send + Sync>,
    system: Box<dyn System>,
}

/// An ordered collection of systems.
///
/// Within a stage, systems run in registration order unless dependencies require
/// otherwise. Most applications use the equivalent methods of
/// [`App`](crate::App).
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

    /// Adds a system that takes `&mut World` and returns its identifier.
    ///
    /// Fails if the same function is already registered in a stage.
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

    /// Adds a system to a stage and tags it with a system set.
    ///
    /// The set does not own or execute the system; it only participates in
    /// ordering constraints added with [`Schedule::add_set_dependency`]. Fails if
    /// the function is already registered or the constraints cannot be met.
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

    /// Adds a read-only system, which only runs in [`Schedule::run_parallel`].
    pub fn add_read_only_system<S>(&mut self, stage: ScheduleStage, system: S)
    where
        S: ReadOnlySystem + 'static,
    {
        self.read_only_systems.push(ReadOnlyNode {
            stage,
            system: Arc::new(system),
        });
    }

    /// Adds a system to a stage or lifecycle target.
    ///
    /// Accepts systems that take `&mut World` or `&mut SystemContext`. Fails if
    /// the function is already registered in a stage; lifecycle targets do not
    /// check for duplicates.
    pub fn add_systems<T, F, M>(&mut self, target: T, system: F) -> Result<(), ScheduleError>
    where
        T: IntoScheduleTarget,
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        let system = system.into_system();
        let lifecycle_id = self.next_lifecycle_id();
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
                id: lifecycle_id,
                state_type,
                consume_transition,
                matches,
                system: Box::new(system),
            }),
            ScheduleTarget::OnExit {
                state_type,
                consume_transition,
                matches,
            } => self.on_exit_systems.push(OnExitNode {
                id: lifecycle_id,
                state_type,
                consume_transition,
                matches,
                system: Box::new(system),
            }),
            ScheduleTarget::OnEvent { matches } => self.on_event_systems.push(OnEventNode {
                id: lifecycle_id,
                matches,
                system: Box::new(system),
            }),
        }
        Ok(())
    }

    /// Adds a system that receives a [`SystemContext`].
    ///
    /// Does not check for duplicates, and the system is not found by
    /// [`Schedule::id`].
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

    /// Adds a system that runs when the state changes to `state`.
    pub fn add_on_enter<S, F>(&mut self, state: S, system: F)
    where
        S: PartialEq + Clone + Send + Sync + 'static,
        F: System + 'static,
    {
        self.add_systems(OnEnter(state), system).expect(
            "adding OnEnter system should not fail because it does not depend on other systems",
        );
    }

    /// Adds a system that runs when the state changes away from `state`.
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
    ///
    /// Fails when either system is unknown, when `before` belongs to a later
    /// stage, or when the dependency is a duplicate or would create a cycle.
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

    /// Runs the systems of one stage, except read-only ones, in dependency order.
    ///
    /// Deferred commands are applied after each system.
    pub fn run_stage(&mut self, stage: ScheduleStage, world: &mut World) {
        let _order = self
            .update_execution_order(stage)
            .expect("schedule dependencies must be valid");
        for id in &self.execution_order_cache[stage as usize] {
            self.systems[id.0].system.run_with_id(world, id.0);
            world.flush_commands();
        }
    }

    /// Runs the `FixedUpdate` stage once.
    pub fn run_fixed_update(&mut self, world: &mut World) {
        self.run_stage(ScheduleStage::FixedUpdate, world);
    }

    /// Runs the [`OnEvent`] systems whose message type has retained messages.
    pub fn run_on_event(&mut self, world: &mut World) {
        let mut systems = std::mem::take(&mut self.on_event_systems);
        let matching: Vec<_> = (0..systems.len())
            .filter(|&index| (systems[index].matches)(world))
            .collect();
        for index in matching {
            let system_id = systems[index].id;
            systems[index].system.run_with_id(world, system_id);
            world.flush_commands();
        }
        self.on_event_systems = systems;
    }

    /// Runs the `Startup` stage once. Repeated calls are no-ops.
    pub fn run_startup(&mut self, world: &mut World) {
        if self.startup_ran {
            return;
        }
        self.run_stage(ScheduleStage::Startup, world);
        self.startup_ran = true;
    }

    /// Runs the [`OnExit`] and then the [`OnEnter`] systems of pending state
    /// transitions.
    pub fn run_on_enter(&mut self, world: &mut World) {
        let consumers = self
            .on_enter_systems
            .iter()
            .map(|node| (node.state_type, &node.consume_transition))
            .chain(
                self.on_exit_systems
                    .iter()
                    .map(|node| (node.state_type, &node.consume_transition)),
            );
        let mut transitions = HashMap::new();
        for (state_type, consume_transition) in consumers {
            if transitions.contains_key(&state_type) {
                continue;
            }
            if let Some(previous) = consume_transition(world) {
                transitions.insert(state_type, previous);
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
            let system_id = systems[index].id;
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
            let system_id = systems[index].id;
            systems[index].system.run_with_id(world, system_id);
            world.flush_commands();
        }
        self.on_enter_systems = systems;
    }

    /// Runs every stage of a tick except `Startup` and `FixedUpdate`.
    ///
    /// State transitions, [`OnEvent`] systems, and read-only systems are not run.
    pub fn run(&mut self, world: &mut World) {
        for stage in ScheduleStage::TICK {
            self.run_stage(stage, world);
        }
    }

    /// Like [`Schedule::run`], but also runs the read-only systems.
    ///
    /// In each stage, the read-only systems run concurrently after the others.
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

    /// Recomputes the cached order of one stage if it is outdated.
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

    /// Returns an unused identity for a lifecycle system.
    ///
    /// Message read positions are stored by identity. These count down from the
    /// maximum so that they never match the index of a stage system.
    fn next_lifecycle_id(&self) -> usize {
        usize::MAX
            - self.on_enter_systems.len()
            - self.on_exit_systems.len()
            - self.on_event_systems.len()
    }

    /// Invalidates the cached execution order of every stage.
    fn mark_order_dirty(&mut self) {
        self.dirty_stages.fill(true);
    }

    /// Checks that set and system dependencies can be satisfied in every stage.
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

    /// Returns the identifier of a system by its function.
    ///
    /// Finds systems added with [`Schedule::add_system`],
    /// [`Schedule::add_systems`], or [`Schedule::add_systems_in_set`].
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

    /// The stages run by [`Schedule::run`]. The others are run separately.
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
