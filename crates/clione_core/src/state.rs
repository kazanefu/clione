/// A resource that holds the current value of an application state machine.
///
/// Insert it with [`App::init_state`](crate::App::init_state). Transitions run the
/// systems registered for [`OnExit`](crate::OnExit) and [`OnEnter`](crate::OnEnter)
/// at the start of the next tick. The initial value also counts as entered on the
/// first tick.
///
/// ```
/// use clione_core::{App, OnEnter, State, World};
///
/// #[derive(Clone, PartialEq)]
/// enum GameState {
///     Menu,
///     Playing,
/// }
///
/// let mut app = App::new();
/// app.init_state(GameState::Menu);
/// app.insert_resource(0_u32);
/// app.add_systems(OnEnter(GameState::Playing), |world: &mut World| {
///     *world.resource_mut::<u32>().unwrap() += 1;
/// });
///
/// app.update();
/// app.world_mut()
///     .resource_mut::<State<GameState>>()
///     .unwrap()
///     .set(GameState::Playing);
/// app.update();
/// assert_eq!(app.world().resource::<u32>(), Some(&1));
/// ```
#[derive(Debug)]
pub struct State<S: Clone + PartialEq> {
    current: S,
    changed_from: Option<S>,
    pending: bool,
}

impl<S: Clone + PartialEq> State<S> {
    /// Creates a state whose initial value is entered on the first tick.
    pub fn new(initial: S) -> Self {
        Self {
            current: initial,
            changed_from: None,
            pending: true,
        }
    }

    /// Returns the current state value.
    pub fn get(&self) -> &S {
        &self.current
    }

    /// Changes the state, returning whether the value was different.
    ///
    /// [`State::get`] returns the new value immediately. If the state changes
    /// several times before the transition runs, only the last change is reported.
    pub fn set(&mut self, next: S) -> bool
    where
        S: PartialEq,
    {
        if self.current == next {
            return false;
        }
        self.changed_from = Some(std::mem::replace(&mut self.current, next));
        self.pending = true;
        true
    }

    /// Takes the pending transition as `Some(previous value)`.
    ///
    /// The previous value is `None` for the initial state.
    pub(crate) fn take_transition(&mut self) -> Option<Option<S>> {
        self.pending.then(|| {
            self.pending = false;
            self.changed_from.take()
        })
    }
}
