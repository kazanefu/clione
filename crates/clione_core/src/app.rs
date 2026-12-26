use crate::{
    FixedTime, FrameRateLimit, IntoScheduleTarget, Plugin, ReadOnlySystem, Schedule, ScheduleError,
    ScheduleStage, State, System, SystemId, SystemSet, Time, VirtualTime, World,
    schedule::IntoSystem,
};
use std::time::{Duration, Instant};

type ExitHook = Box<dyn FnMut(&mut World)>;

/// A resource that stops [`App::run`] when requested.
///
/// [`App::new`] inserts it, so systems can always request an exit.
#[derive(Debug, Default)]
pub struct AppExit {
    requested: bool,
}

impl AppExit {
    /// Requests that [`App::run`] stop after the current tick.
    ///
    /// The current tick still runs to completion.
    pub fn request(&mut self) {
        self.requested = true;
    }

    /// Returns whether application shutdown was requested.
    pub fn is_requested(&self) -> bool {
        self.requested
    }
}

/// The application facade that owns the ECS world and schedule.
///
/// One tick, run by [`App::update`], consists of:
///
/// 1. Pending commands are applied and the clocks advance.
/// 2. `Startup` systems run, on the first tick only.
/// 3. [`OnExit`](crate::OnExit) and [`OnEnter`](crate::OnEnter) systems run for
///    pending state transitions.
/// 4. `FixedUpdate` runs once for every elapsed [`FixedTime`] step.
/// 5. The other stages run in order from `PreInput` to `Render`.
/// 6. [`OnMessage`](crate::OnMessage) systems run.
/// 7. Message queues advance and change flags are cleared.
///
/// Commands queued by a system are applied right after that system.
pub struct App {
    world: World,
    schedule: Schedule,
    last_update: Instant,
    exit_hooks: Vec<ExitHook>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// Creates an application with an empty schedule.
    ///
    /// The world contains the [`AppExit`], [`Time`], [`VirtualTime`],
    /// [`FixedTime`], and [`FrameRateLimit`] resources.
    pub fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(AppExit::default());
        world.insert_resource(Time::default());
        world.insert_resource(VirtualTime::default());
        world.insert_resource(FixedTime::default());
        world.insert_resource(FrameRateLimit::default());
        Self {
            world,
            schedule: Schedule::new(),
            last_update: Instant::now(),
            exit_hooks: Vec::new(),
        }
    }

    /// Adds a system to a stage or state lifecycle target.
    ///
    /// Registration errors are ignored. Use [`App::try_add_systems`] to handle
    /// errors such as duplicate stage-system registration.
    pub fn add_systems<T, F, M>(&mut self, target: T, system: F) -> &mut Self
    where
        T: IntoScheduleTarget,
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        let _ = self.schedule.add_systems(target, system);
        self
    }

    /// Adds a system to a stage or state lifecycle target.
    ///
    /// Returns [`ScheduleError::SystemAlreadyExists`] when the same function is
    /// already registered in a stage.
    pub fn try_add_systems<T, F, M>(
        &mut self,
        target: T,
        system: F,
    ) -> Result<&mut Self, ScheduleError>
    where
        T: IntoScheduleTarget,
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        self.schedule.add_systems(target, system)?;
        Ok(self)
    }

    /// Registers a system that takes `&mut World` and returns its identifier.
    ///
    /// Use the identifier with [`App::add_dependency`] for precise system
    /// ordering, or [`App::add_systems_in_set`] to tag it for set-level
    /// ordering. For systems that take a
    /// [`SystemContext`](crate::SystemContext), use [`App::add_systems`] or
    /// [`App::add_param_system`].
    pub fn add_system<F>(
        &mut self,
        stage: ScheduleStage,
        system: F,
    ) -> Result<SystemId, ScheduleError>
    where
        F: System + 'static,
    {
        self.schedule.add_system(stage, system)
    }

    /// Registers a system in a stage and tags it with a system set.
    ///
    /// The returned identifier can also be used with [`App::add_dependency`].
    pub fn add_systems_in_set<S, F, M>(
        &mut self,
        stage: ScheduleStage,
        set: S,
        system: F,
    ) -> Result<SystemId, ScheduleError>
    where
        S: SystemSet,
        F: IntoSystem<M> + 'static,
        M: 'static,
    {
        self.schedule.add_systems_in_set(stage, set, system)
    }

    /// Adds a system that receives a [`SystemContext`](crate::SystemContext) and returns its ID.
    ///
    /// Unlike [`App::add_systems`], this does not reject duplicates, and the
    /// system cannot be looked up with [`App::system_id`].
    pub fn add_param_system<F>(&mut self, stage: ScheduleStage, system: F) -> SystemId
    where
        F: crate::ParamSystem + 'static,
    {
        self.schedule.add_param_system(stage, system)
    }

    /// Makes the system `before` run before the system `after`.
    ///
    /// Fails when either identifier is unknown, when `before` belongs to a later
    /// stage, or when the dependency is a duplicate or would create a cycle.
    pub fn add_dependency(
        &mut self,
        before: SystemId,
        after: SystemId,
    ) -> Result<&mut Self, ScheduleError> {
        self.schedule.add_dependency(before, after)?;
        Ok(self)
    }

    /// Orders all systems in `before` ahead of all systems in `after`.
    ///
    /// This can be called before systems are registered with either set.
    pub fn add_set_dependency<Before, After>(
        &mut self,
        before: Before,
        after: After,
    ) -> Result<&mut Self, ScheduleError>
    where
        Before: SystemSet,
        After: SystemSet,
    {
        self.schedule.add_set_dependency(before, after)?;
        Ok(self)
    }

    /// Returns the identifier of a system by its function.
    ///
    /// Works for systems added to a stage with [`App::add_system`],
    /// [`App::add_systems`], or [`App::add_systems_in_set`].
    pub fn system_id<F: IntoSystem<M> + 'static, M: 'static>(
        &self,
        system: F,
    ) -> Result<SystemId, ScheduleError> {
        self.schedule.id(system)
    }

    /// Builds a plugin on this application immediately.
    ///
    /// Plugins that use resources of other plugins must be added after them.
    pub fn add_plugins<P>(&mut self, plugin: P) -> &mut Self
    where
        P: Plugin,
    {
        plugin.build(self);
        self
    }

    /// Registers a callback invoked when [`App::run`] exits.
    ///
    /// Hooks run in registration order, even if exit was requested before `run`
    /// started. They do not run when the application is driven with
    /// [`App::update`].
    pub fn add_exit_hook<F>(&mut self, hook: F) -> &mut Self
    where
        F: FnMut(&mut World) + 'static,
    {
        self.exit_hooks.push(Box::new(hook));
        self
    }

    /// Registers a message type if it is not registered yet.
    ///
    /// Readers created before a message type is registered are `None`; writers
    /// register the type automatically.
    pub fn add_message<T: 'static + Send + Sync>(&mut self) -> &mut Self {
        self.world.add_messages::<T>();
        self
    }

    /// Adds a read-only system to a stage.
    ///
    /// Read-only systems of a stage run concurrently, on separate threads, after
    /// its other systems.
    pub fn add_read_only_system<F>(&mut self, stage: crate::ScheduleStage, system: F) -> &mut Self
    where
        F: ReadOnlySystem + 'static,
    {
        self.schedule.add_read_only_system(stage, system);
        self
    }

    /// Inserts or replaces a resource in the application world.
    pub fn insert_resource<T: Send + Sync + 'static>(&mut self, resource: T) -> &mut Self {
        self.world.insert_resource(resource);
        self
    }

    /// Returns an immutable reference to the application world.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Returns a mutable reference to the application world.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Returns an immutable reference to the application schedule.
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// Returns a mutable reference to the application schedule.
    pub fn schedule_mut(&mut self) -> &mut Schedule {
        &mut self.schedule
    }

    /// Runs one complete tick using the real time since the previous one.
    pub fn update(&mut self) {
        let now = Instant::now();
        let delta = now.saturating_duration_since(self.last_update);
        self.last_update = now;
        self.update_with_delta(delta);
    }

    /// Runs one tick with an explicit elapsed duration.
    ///
    /// This makes tests and custom loops deterministic.
    ///
    /// ```
    /// use clione_core::{App, ScheduleStage, Time, World};
    /// use std::time::Duration;
    ///
    /// let mut app = App::new();
    /// app.add_systems(ScheduleStage::Update, |world: &mut World| {
    ///     let delta = world.resource::<Time>().unwrap().delta();
    ///     assert_eq!(delta, Duration::from_millis(16));
    /// });
    /// app.update_with_delta(Duration::from_millis(16));
    /// ```
    pub fn update_with_delta(&mut self, delta: std::time::Duration) {
        self.world.flush_commands();
        self.world.resource_mut::<Time>().unwrap().advance(delta);
        self.world
            .resource_mut::<VirtualTime>()
            .unwrap()
            .advance(delta);
        let virtual_delta = self.world.resource::<VirtualTime>().unwrap().delta();
        self.world
            .resource_mut::<FixedTime>()
            .unwrap()
            .accumulate(virtual_delta);
        self.schedule.run_startup(&mut self.world);
        self.schedule.run_on_enter(&mut self.world);
        while self
            .world
            .resource_mut::<FixedTime>()
            .unwrap()
            .consume_step()
        {
            self.schedule.run_fixed_update(&mut self.world);
        }
        self.schedule.run_parallel(&mut self.world);
        self.schedule.run_on_event(&mut self.world);
        self.world.update_messages();
        self.world.clear_resource_changes();
        self.world.clear_component_changes();
    }

    /// Runs ticks until an [`AppExit`] request is received, then calls the exit hooks.
    ///
    /// Ticks run back to back unless the [`FrameRateLimit`] resource sets a limit.
    pub fn run(&mut self) {
        let mut next_tick = Instant::now();
        while !self
            .world
            .resource::<AppExit>()
            .is_some_and(AppExit::is_requested)
        {
            self.update();

            let limit = self.world.resource::<FrameRateLimit>();
            let interval = limit.map_or(Duration::ZERO, |limit| limit.min_interval);
            let now = Instant::now();
            // Ticks that took too long are not caught up later.
            next_tick = (next_tick + interval).max(now);
            if next_tick > now {
                std::thread::sleep(next_tick - now);
            }
        }
        for hook in &mut self.exit_hooks {
            hook(&mut self.world);
        }
    }

    /// Inserts a [`State`] resource with the given initial value.
    pub fn init_state<S: Clone + PartialEq + Send + Sync + 'static>(
        &mut self,
        state: S,
    ) -> &mut Self {
        self.world.init_state(state);
        self
    }
}

/// Inserts a [`State`] resource with the given initial value.
///
/// Equivalent to [`App::init_state`].
pub fn init_state<S>(app: &mut App, state: S) -> &mut App
where
    S: Clone + PartialEq + Send + Sync + 'static,
{
    app.insert_resource(State::new(state))
}
