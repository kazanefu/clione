use crate::{
    FixedTime, IntoScheduleTarget, Plugin, ReadOnlySystem, Schedule, ScheduleError, ScheduleStage,
    State, System, SystemId, SystemSet, Time, VirtualTime, World, schedule::IntoSystem,
};
use std::time::Instant;

type ExitHook = Box<dyn FnMut(&mut World)>;

/// A resource that stops the application loop when requested.
#[derive(Debug, Default)]
pub struct AppExit {
    requested: bool,
}

impl AppExit {
    /// Requests that [`App::run`] stop after the current tick.
    pub fn request(&mut self) {
        self.requested = true;
    }

    /// Returns whether application shutdown was requested.
    pub fn is_requested(&self) -> bool {
        self.requested
    }
}

/// The application facade that owns the ECS world and schedule.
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
    /// Creates an application with an empty world and schedule.
    pub fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(AppExit::default());
        world.insert_resource(Time::default());
        world.insert_resource(VirtualTime::default());
        world.insert_resource(FixedTime::default());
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
    /// Adds a system to a stage or state lifecycle target, returning an error if the system conflicts with existing systems.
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

    /// Registers a mutable system and returns its identifier.
    ///
    /// Use the identifier with [`App::add_dependency`] for precise system
    /// ordering, or [`App::add_systems_in_set`] to tag it for set-level
    /// ordering.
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

    /// Registers a mutable system in a stage and tags it with a system set.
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
    pub fn add_param_system<F>(&mut self, stage: ScheduleStage, system: F) -> SystemId
    where
        F: crate::ParamSystem + 'static,
    {
        self.schedule.add_param_system(stage, system)
    }

    /// Makes one regular stage system run before another.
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

    /// Returns the identifier of a system that was previously added to the schedule.
    pub fn system_id<F: IntoSystem<M> + 'static, M: 'static>(
        &self,
        system: F,
    ) -> Result<SystemId, ScheduleError> {
        self.schedule.id(system)
    }

    /// Builds and registers a plugin on this application.
    pub fn add_plugins<P>(&mut self, plugin: P) -> &mut Self
    where
        P: Plugin,
    {
        plugin.build(self);
        self
    }

    /// Registers a callback invoked when [`App::run`] exits.
    ///
    /// Exit hooks are also run when an exit request exists before `run` starts.
    pub fn add_exit_hook<F>(&mut self, hook: F) -> &mut Self
    where
        F: FnMut(&mut World) + 'static,
    {
        self.exit_hooks.push(Box::new(hook));
        self
    }

    /// Adds a message type to the application world.
    pub fn add_message<T: 'static + Send + Sync>(&mut self) -> &mut Self {
        self.world.add_messages::<T>();
        self
    }

    /// Adds a read-only system to a stage.
    pub fn add_read_only_system<F>(&mut self, stage: crate::ScheduleStage, system: F) -> &mut Self
    where
        F: ReadOnlySystem + 'static,
    {
        self.schedule.add_read_only_system(stage, system);
        self
    }

    /// Inserts a resource into the application world.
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

    /// Runs one complete application tick.
    pub fn update(&mut self) {
        let now = Instant::now();
        let delta = now.saturating_duration_since(self.last_update);
        self.last_update = now;
        self.update_with_delta(delta);
    }

    /// Runs one application tick with an explicit elapsed duration.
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

    /// Runs application ticks until an [`AppExit`] request is received.
    pub fn run(&mut self) {
        while !self
            .world
            .resource::<AppExit>()
            .is_some_and(AppExit::is_requested)
        {
            self.update();
        }
        for hook in &mut self.exit_hooks {
            hook(&mut self.world);
        }
    }

    /// Initializes the application state resource with a given value.
    pub fn init_state<S: Clone + PartialEq + Send + Sync + 'static>(
        &mut self,
        state: S,
    ) -> &mut Self {
        self.world.init_state(state);
        self
    }
}

/// Convenience constructor for registering a typed state resource.
pub fn init_state<S>(app: &mut App, state: S) -> &mut App
where
    S: Clone + PartialEq + Send + Sync + 'static,
{
    app.insert_resource(State::new(state))
}
