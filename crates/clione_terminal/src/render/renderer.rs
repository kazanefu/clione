use clione_core::{Cell, Color, Frame, Vec2i};
use std::fmt::Write as FmtWrite;
use std::io::Write;

/// Writes frames to a terminal, updating only the cells that changed.
///
/// Terminal modes changed through this type are restored when it is dropped.
///
/// ```
/// use clione_core::{Cell, Frame, Size, Vec2i};
/// use clione_terminal::TerminalRenderer;
///
/// let mut output = Vec::new();
/// let mut renderer = TerminalRenderer::new(&mut output);
/// let mut frame = Frame::new(Size::new(10, 2));
/// frame.set(Vec2i::new(3, 1), Cell::new('@'));
/// renderer.render(&frame).unwrap();
/// drop(renderer);
/// assert!(!output.is_empty());
/// ```
pub struct TerminalRenderer<W: Write> {
    pub(crate) writer: W,
    pub(crate) previous_frame: Option<Frame>,
    state: TerminalState,
    modes: TerminalModes,
}

/// The colors and cursor position the terminal currently has, if known.
#[derive(Default)]
struct TerminalState {
    foreground: Option<Color>,
    background: Option<Color>,
    cursor: Option<Vec2i>,
    output_buffer: String,
}

/// The terminal modes that have to be restored.
#[derive(Default)]
struct TerminalModes {
    alternate_screen: bool,
    cursor_hidden: bool,
    wrap_disabled: bool,
}

impl<W: Write> Drop for TerminalRenderer<W> {
    fn drop(&mut self) {
        let _ = self.restore_terminal();
    }
}

impl<W: Write> TerminalRenderer<W> {
    /// Creates a renderer without writing anything yet.
    pub fn new(writer: W) -> Self {
        Self {
            writer,
            previous_frame: None,
            state: TerminalState {
                foreground: None,
                background: None,
                cursor: None,
                output_buffer: String::new(),
            },
            modes: TerminalModes::default(),
        }
    }

    /// Displays a frame, starting at the top-left corner of the terminal.
    ///
    /// The whole frame is written the first time, after its size changes, and
    /// after [`Self::invalidate`]. Otherwise only changed cells are written.
    /// Cells without a glyph, or with a control character, are shown as spaces.
    ///
    /// Every glyph is assumed to be one column wide.
    pub fn render(&mut self, frame: &Frame) -> std::io::Result<()> {
        let size = frame.size();
        let full_redraw = match &self.previous_frame {
            Some(previous) => previous.size() != size,
            None => true,
        };

        self.state.output_buffer.clear();

        if full_redraw {
            self.render_all(frame);
        } else {
            let previous = self.previous_frame.as_ref().unwrap();

            for ((point, cell), (_, prev_cell)) in frame.iter().zip(previous.iter()) {
                if cell == prev_cell {
                    continue;
                }

                Self::move_cursor(&mut self.state, point);
                Self::write_cell(&mut self.state, cell);
            }
        }

        if !self.state.output_buffer.is_empty() {
            if let Err(error) = self
                .writer
                .write_all(self.state.output_buffer.as_bytes())
                .and_then(|_| self.writer.flush())
            {
                self.invalidate();
                return Err(error);
            }
        }

        if let Some(previous) = &mut self.previous_frame {
            previous.project_from_frame(frame);
        } else {
            self.previous_frame = Some(frame.clone());
        }

        Ok(())
    }

    fn write_cell(state: &mut TerminalState, cell: Cell) {
        Self::set_foreground_color(state, cell.foreground.convert_transparent_to_default());
        Self::set_background_color(state, cell.background.convert_transparent_to_default());
        let glyph = cell.glyph.filter(|c| !c.is_control()).unwrap_or(' ');
        state.output_buffer.push(glyph);

        if let Some(cursor) = state.cursor {
            state.cursor = Some(Vec2i::new(cursor.x + 1, cursor.y));
        }
    }

    fn set_foreground_color(state: &mut TerminalState, color: Color) {
        let color = match color {
            Color::Transparent => unreachable!("Transparent color in final frame"),
            color => color,
        };
        if state.foreground == Some(color) {
            return;
        }

        match color {
            Color::Default => {
                write!(state.output_buffer, "\x1b[39m").unwrap();
            }
            Color::Transparent => {
                unreachable!("Transparent color should be replaced with Default color")
            }

            Color::Indexed(index) => {
                write!(state.output_buffer, "\x1b[38;5;{}m", index).unwrap();
            }
            Color::Rgb { r, g, b } => {
                write!(state.output_buffer, "\x1b[38;2;{};{};{}m", r, g, b).unwrap();
            }
        }

        state.foreground = Some(color);
    }

    fn set_background_color(state: &mut TerminalState, color: Color) {
        let color = match color {
            Color::Transparent => unreachable!("Transparent color in final frame"),
            color => color,
        };
        if state.background == Some(color) {
            return;
        }

        match color {
            Color::Default => {
                write!(state.output_buffer, "\x1b[49m").unwrap();
            }
            Color::Transparent => {
                unreachable!("Transparent color should be replaced with Default color")
            }

            Color::Indexed(index) => {
                write!(state.output_buffer, "\x1b[48;5;{}m", index).unwrap();
            }
            Color::Rgb { r, g, b } => {
                write!(state.output_buffer, "\x1b[48;2;{};{};{}m", r, g, b).unwrap();
            }
        }

        state.background = Some(color);
    }

    /// Forgets what the terminal shows, so that the next frame is fully redrawn.
    ///
    /// Call this when something else has written to the terminal.
    pub fn invalidate(&mut self) {
        self.previous_frame = None;
        self.state = TerminalState::default();
    }

    /// Switches to the alternate screen, keeping the previous contents intact.
    pub fn enter_alternate_screen(&mut self) -> std::io::Result<()> {
        if self.modes.alternate_screen {
            return Ok(());
        }
        self.modes.alternate_screen = true;
        self.writer
            .write_all(b"\x1b[?1049h")
            .and_then(|_| self.writer.flush())
    }

    /// Hides the cursor.
    pub fn hide_cursor(&mut self) -> std::io::Result<()> {
        if self.modes.cursor_hidden {
            return Ok(());
        }
        self.modes.cursor_hidden = true;
        self.writer
            .write_all(b"\x1b[?25l")
            .and_then(|_| self.writer.flush())
    }

    /// Disables line wrapping.
    pub fn disable_wrap(&mut self) -> std::io::Result<()> {
        if self.modes.wrap_disabled {
            return Ok(());
        }
        self.modes.wrap_disabled = true;
        self.writer
            .write_all(b"\x1b[?7l")
            .and_then(|_| self.writer.flush())
    }

    /// Resets colors and restores all modes changed by this renderer.
    pub fn restore_terminal(&mut self) -> std::io::Result<()> {
        let mut buffer = String::new();

        buffer.push_str("\x1b[0m"); // Reset colors

        if self.modes.alternate_screen {
            buffer.push_str("\x1b[?1049l");
        }

        if self.modes.cursor_hidden {
            buffer.push_str("\x1b[?25h");
        }

        if self.modes.wrap_disabled {
            buffer.push_str("\x1b[?7h");
        }
        self.writer
            .write_all(buffer.as_bytes())
            .and_then(|_| self.writer.flush())?;

        self.invalidate();
        self.modes = TerminalModes::default();

        Ok(())
    }

    fn render_all(&mut self, frame: &Frame) {
        Self::move_cursor(&mut self.state, Vec2i::new(0, 0));
        for (point, cell) in frame.iter() {
            Self::move_cursor(&mut self.state, point);
            Self::write_cell(&mut self.state, cell);
        }
    }

    fn move_cursor(state: &mut TerminalState, position: Vec2i) {
        if state.cursor == Some(position) {
            return;
        }

        write!(
            state.output_buffer,
            "\x1b[{};{}H",
            position.y + 1,
            position.x + 1,
        )
        .unwrap();

        state.cursor = Some(position);
    }
}
