use clione_core::{InputEvent, InputState, MouseButton, MouseEventKind, Vec2i};

/// A resource with the state of the mouse in the current tick.
///
/// It is only updated while
/// [`InputSettings::mouse_capture`](crate::InputSettings::mouse_capture) is enabled.
///
/// Positions are terminal cells. The output frame starts at the top left of the
/// terminal, so they are also positions in the output frame.
///
/// ```
/// use clione_core::{MouseButton, SystemContext};
/// use clione_input::MouseInput;
///
/// fn shoot(context: &mut SystemContext) {
///     let mouse = context.resource::<MouseInput>().unwrap();
///     if mouse.just_pressed(MouseButton::Left)
///         && let Some(target) = mouse.position()
///     {
///         println!("Shooting at {target:?}");
///     }
/// }
/// ```
#[derive(Debug, Default)]
pub struct MouseInput {
    position: Option<Vec2i>,
    just_moved: bool,
    scroll: Vec2i,
    pressed: [bool; 3],
    just_pressed: [bool; 3],
    just_released: [bool; 3],
}

const fn index(button: MouseButton) -> usize {
    match button {
        MouseButton::Left => 0,
        MouseButton::Right => 1,
        MouseButton::Middle => 2,
    }
}

impl MouseInput {
    /// Returns the terminal cell under the pointer, or `None` before the first mouse
    /// event.
    pub fn position(&self) -> Option<Vec2i> {
        self.position
    }

    /// Returns whether the pointer moved to another cell this tick.
    pub fn just_moved(&self) -> bool {
        self.just_moved
    }

    /// Returns the wheel steps of this tick. Positive values are right and down.
    pub fn scroll(&self) -> Vec2i {
        self.scroll
    }

    /// Returns the state of a button.
    ///
    /// A press or release in the current tick takes precedence over
    /// [`InputState::Pressed`] and [`InputState::Released`].
    pub fn get(&self, button: MouseButton) -> InputState {
        if self.just_pressed(button) {
            InputState::JustPressed
        } else if self.just_released(button) {
            InputState::JustReleased
        } else if self.pressed(button) {
            InputState::Pressed
        } else {
            InputState::Released
        }
    }

    /// Returns whether a button is currently held, including the tick of the press.
    pub fn pressed(&self, button: MouseButton) -> bool {
        self.pressed[index(button)]
    }

    /// Returns whether a button was pressed this tick, even if it was released again.
    pub fn just_pressed(&self, button: MouseButton) -> bool {
        self.just_pressed[index(button)]
    }

    /// Returns whether a button was released this tick.
    pub fn just_released(&self, button: MouseButton) -> bool {
        self.just_released[index(button)]
    }

    /// Clears the state that only lasts for one tick.
    pub(crate) fn clear_frame(&mut self) {
        self.just_moved = false;
        self.scroll = Vec2i::default();
        self.just_pressed = [false; 3];
        self.just_released = [false; 3];
    }

    pub(crate) fn process_event(&mut self, event: &InputEvent) {
        match event {
            InputEvent::Mouse(mouse) => {
                self.just_moved |= self.position != Some(mouse.position);
                self.position = Some(mouse.position);
                match mouse.kind {
                    MouseEventKind::Pressed(button) => {
                        self.pressed[index(button)] = true;
                        self.just_pressed[index(button)] = true;
                    }
                    MouseEventKind::Released(button) => self.release(index(button)),
                    MouseEventKind::Scrolled(steps) => {
                        self.scroll.x += steps.x;
                        self.scroll.y += steps.y;
                    }
                    MouseEventKind::Moved => {}
                }
            }
            InputEvent::FocusLost => self.release_all(),
            _ => {}
        }
    }

    pub(crate) fn release_all(&mut self) {
        for index in 0..self.pressed.len() {
            self.release(index);
        }
    }

    fn release(&mut self, index: usize) {
        if std::mem::take(&mut self.pressed[index]) {
            self.just_released[index] = true;
        }
    }
}
