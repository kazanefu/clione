use std::{
    io::{self, Write},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread::JoinHandle,
};

use clione_core::{Frame, Size};

use super::{TerminalRenderer, panic_report::DeferredPanics};

/// A resource that writes frames to the terminal on its own thread.
///
/// [`TerminalRenderPlugin`](crate::TerminalRenderPlugin) installs it and submits the
/// output frame in every tick. If the terminal is slower than the game, it skips
/// frames and continues with the latest one, so it never slows down the game.
///
/// Dropping it waits for the frame being written and restores the terminal.
pub struct TerminalOutput {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    /// Dropped after the terminal is restored.
    _panics: Option<DeferredPanics>,
}

struct Shared {
    state: Mutex<State>,
    /// Signals changes of [`State`] to the thread and to waiting callers.
    changed: Condvar,
}

struct State {
    /// The next frame. The thread swaps it with its own buffer.
    frame: Frame,
    /// Whether `frame` has not been picked up yet.
    submitted: bool,
    /// Whether the thread is writing a frame.
    writing: bool,
    invalidated: bool,
    terminal_size: Option<Size>,
    closing: bool,
    /// Whether the thread has ended.
    finished: bool,
    error: Option<io::Error>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, state: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        self.changed
            .wait(state)
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl TerminalOutput {
    /// Starts the thread for a renderer whose terminal modes are already set.
    pub(super) fn start<W: Write + Send + 'static>(
        renderer: TerminalRenderer<W>,
        terminal_size: Option<Size>,
        panics: Option<DeferredPanics>,
    ) -> io::Result<Self> {
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                frame: Frame::new(Size::default()),
                submitted: false,
                writing: false,
                invalidated: false,
                terminal_size,
                closing: false,
                finished: false,
                error: None,
            }),
            changed: Condvar::new(),
        });
        let thread = std::thread::Builder::new()
            .name("clione_terminal output".to_owned())
            .spawn({
                let shared = Arc::clone(&shared);
                move || write_frames(renderer, &shared)
            })?;
        Ok(Self {
            shared,
            thread: Some(thread),
            _panics: panics,
        })
    }

    /// Submits a frame, replacing one that has not been written yet.
    ///
    /// Returns without waiting for the terminal.
    pub fn submit(&self, frame: &Frame) {
        let mut state = self.shared.lock();
        state.frame.project_from_frame(frame);
        state.submitted = true;
        self.shared.changed.notify_all();
    }

    /// Clears the terminal and redraws the next frame completely.
    ///
    /// Call this when something else has written to the terminal.
    pub fn invalidate(&self) {
        self.shared.lock().invalidated = true;
    }

    /// Sets the size of the terminal, which is redrawn completely with the next frame.
    ///
    /// Cells outside this size are not written.
    pub fn set_terminal_size(&self, size: Size) {
        let mut state = self.shared.lock();
        state.terminal_size = Some(size);
        state.invalidated = true;
    }

    /// Waits until the last submitted frame has been written.
    ///
    /// Games do not need this. It is useful to measure the rendering speed.
    pub fn flush(&self) {
        let mut state = self.shared.lock();
        while (state.submitted || state.writing) && !state.finished {
            state = self.shared.wait(state);
        }
    }

    /// Returns the error that stopped the output, if any, and clears it.
    pub fn take_error(&self) -> Option<io::Error> {
        self.shared.lock().error.take()
    }

    /// Returns whether the output has stopped because of an error.
    pub fn is_stopped(&self) -> bool {
        self.shared.lock().finished
    }

    /// Stops the thread and restores the terminal. Later frames are ignored.
    pub fn close(&mut self) {
        self.shared.lock().closing = true;
        self.shared.changed.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self._panics = None;
    }
}

impl Drop for TerminalOutput {
    fn drop(&mut self) {
        self.close();
    }
}

/// Marks the thread as finished even if it panics, so that nobody waits forever.
struct FinishGuard<'a>(&'a Shared);

impl Drop for FinishGuard<'_> {
    fn drop(&mut self) {
        self.0.lock().finished = true;
        self.0.changed.notify_all();
    }
}

fn write_frames<W: Write>(mut renderer: TerminalRenderer<W>, shared: &Shared) {
    let _guard = FinishGuard(shared);
    let result = write_until_closed(&mut renderer, shared);
    let result = result.and(renderer.restore_terminal());
    if let Err(error) = result {
        shared.lock().error = Some(error);
    }
}

fn write_until_closed<W: Write>(
    renderer: &mut TerminalRenderer<W>,
    shared: &Shared,
) -> io::Result<()> {
    let mut frame = Frame::new(Size::default());
    loop {
        let mut state = shared.lock();
        state.writing = false;
        shared.changed.notify_all();
        while !state.submitted && !state.closing {
            state = shared.wait(state);
        }
        if state.closing {
            return Ok(());
        }
        std::mem::swap(&mut frame, &mut state.frame);
        state.submitted = false;
        state.writing = true;
        let invalidated = std::mem::take(&mut state.invalidated);
        let terminal_size = state.terminal_size;
        drop(state);

        renderer.set_visible_size(terminal_size);
        if invalidated {
            renderer.invalidate();
        }
        renderer.render(&frame)?;
    }
}
