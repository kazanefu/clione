use clione_core::{Cell, Color, Frame, Size, Vec2i, char_width};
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
    visible_size: Option<Size>,
    /// Whether the terminal may show something else than `previous_frame`.
    clear_pending: bool,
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
    synchronized: bool,
}

/// What a cell displays after resolving wide characters.
struct Shown {
    glyph: char,
    wide: bool,
}

fn is_wide(cell: &Cell) -> bool {
    cell.glyph.is_some_and(|glyph| char_width(glyph) == 2)
}

/// Returns what to write for the cell at `x`.
///
/// A wide character whose right half is outside the row or hidden by another glyph
/// cannot be shown and becomes a space.
fn resolve(row: &[Cell], x: usize) -> Shown {
    let glyph = row[x].glyph.filter(|c| !c.is_control()).unwrap_or(' ');
    if char_width(glyph) == 1 {
        return Shown { glyph, wide: false };
    }
    let fits = row
        .get(x + 1)
        .is_some_and(|next| matches!(next.glyph, None | Some(Cell::WIDE_TAIL)));
    Shown {
        glyph: if fits { glyph } else { ' ' },
        wide: fits,
    }
}

/// Returns whether the terminal has to redraw the cell at `x`.
///
/// Writing over one half of a wide character also erases the other half.
fn is_dirty(row: &[Cell], previous: &[Cell], x: usize) -> bool {
    let changed = |x: usize| row[x] != previous[x];
    let wide = |x: usize| is_wide(&row[x]) || is_wide(&previous[x]);
    changed(x)
        || (x > 0 && changed(x - 1) && wide(x - 1))
        || (x + 1 < row.len() && changed(x + 1) && wide(x))
}

/// Returns whether every terminal moves the cursor by exactly one column.
///
/// The width of many symbols depends on the terminal and its font.
fn has_reliable_width(glyph: char) -> bool {
    matches!(glyph as u32, 0..=0x2FF | 0x2500..=0x259F | 0x2800..=0x28FF)
}

fn push_number(buffer: &mut String, number: u32) {
    if number >= 10 {
        push_number(buffer, number / 10);
    }
    buffer.push(char::from(b'0' + (number % 10) as u8));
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
            state: TerminalState::default(),
            modes: TerminalModes::default(),
            visible_size: None,
            clear_pending: false,
        }
    }

    /// Displays a frame, starting at the top-left corner of the terminal.
    ///
    /// The whole frame is written the first time, after its size changes, and
    /// after [`Self::invalidate`]. Otherwise only changed cells are written.
    /// Cells without a glyph, or with a control character, are shown as spaces.
    ///
    /// A character that is two columns wide covers the next cell, which must have no
    /// glyph or [`Cell::WIDE_TAIL`]. Otherwise it is shown as a space.
    pub fn render(&mut self, frame: &Frame) -> std::io::Result<()> {
        if self
            .previous_frame
            .as_ref()
            .is_some_and(|previous| previous.size() != frame.size())
        {
            self.invalidate();
        }

        self.state.output_buffer.clear();
        if std::mem::take(&mut self.clear_pending) {
            self.state.output_buffer.push_str("\x1b[0m\x1b[2J");
            // Resizing makes some terminals show the cursor again.
            if self.modes.cursor_hidden {
                self.state.output_buffer.push_str("\x1b[?25l");
            }
        }
        self.write_rows(frame);

        if !self.state.output_buffer.is_empty() {
            let result = if self.modes.synchronized {
                // The terminal shows everything up to the end mark at once.
                self.state.output_buffer.insert_str(0, "\x1b[?2026h");
                self.state.output_buffer.push_str("\x1b[?2026l");
                self.writer.write_all(self.state.output_buffer.as_bytes())
            } else {
                self.writer.write_all(self.state.output_buffer.as_bytes())
            };
            if let Err(error) = result.and_then(|()| self.writer.flush()) {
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

    /// Writes the visible cells that differ from the previous frame.
    fn write_rows(&mut self, frame: &Frame) {
        let size = frame.size();
        let stride = usize::from(size.width);
        let visible = self.visible_size.unwrap_or(size);
        let width = stride.min(usize::from(visible.width));
        let height = usize::from(size.height.min(visible.height));
        if width == 0 {
            return;
        }

        let previous = self.previous_frame.as_ref().map(Frame::cells);
        for y in 0..height {
            let range = y * stride..y * stride + width;
            let row = &frame.cells()[range.clone()];
            let previous_row = previous.map(|cells| &cells[range]);
            if previous_row == Some(row) {
                continue;
            }

            let mut x = 0;
            while x < width {
                let shown = resolve(row, x);
                if previous_row.is_none_or(|previous| is_dirty(row, previous, x)) {
                    Self::move_cursor(&mut self.state, Vec2i::new(x as i32, y as i32));
                    Self::write_cell(&mut self.state, &row[x], &shown);
                }
                x += if shown.wide { 2 } else { 1 };
            }
        }
    }

    fn write_cell(state: &mut TerminalState, cell: &Cell, shown: &Shown) {
        let foreground = cell.foreground.convert_transparent_to_default();
        let background = cell.background.convert_transparent_to_default();
        Self::set_background_color(state, background);

        // Without a visible glyph, the foreground does not matter.
        let invisible = shown.glyph == ' '
            || (!shown.wide && foreground == background && foreground != Color::Default);
        if invisible {
            state.output_buffer.push(' ');
        } else {
            Self::set_foreground_color(state, foreground);
            state.output_buffer.push(shown.glyph);
        }

        state.cursor = state
            .cursor
            .filter(|_| invisible || has_reliable_width(shown.glyph))
            .map(|cursor| Vec2i::new(cursor.x + 1, cursor.y));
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
                state.output_buffer.push_str("\x1b[39m");
            }
            Color::Transparent => {
                unreachable!("Transparent color should be replaced with Default color")
            }

            Color::Indexed(index) => {
                state.output_buffer.push_str("\x1b[38;5;");
                push_number(&mut state.output_buffer, u32::from(index));
                state.output_buffer.push('m');
            }
            Color::Rgb { r, g, b } => {
                state.output_buffer.push_str("\x1b[38;2;");
                push_number(&mut state.output_buffer, u32::from(r));
                state.output_buffer.push(';');
                push_number(&mut state.output_buffer, u32::from(g));
                state.output_buffer.push(';');
                push_number(&mut state.output_buffer, u32::from(b));
                state.output_buffer.push('m');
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
                state.output_buffer.push_str("\x1b[49m");
            }
            Color::Transparent => {
                unreachable!("Transparent color should be replaced with Default color")
            }

            Color::Indexed(index) => {
                state.output_buffer.push_str("\x1b[48;5;");
                push_number(&mut state.output_buffer, u32::from(index));
                state.output_buffer.push('m');
            }
            Color::Rgb { r, g, b } => {
                state.output_buffer.push_str("\x1b[48;2;");
                push_number(&mut state.output_buffer, u32::from(r));
                state.output_buffer.push(';');
                push_number(&mut state.output_buffer, u32::from(g));
                state.output_buffer.push(';');
                push_number(&mut state.output_buffer, u32::from(b));
                state.output_buffer.push('m');
            }
        }

        state.background = Some(color);
    }

    /// Forgets what the terminal shows, so that the next frame clears the terminal and
    /// is fully redrawn.
    ///
    /// Call this when something else has written to the terminal or its size changed.
    pub fn invalidate(&mut self) {
        self.previous_frame = None;
        self.forget_terminal_state();
        self.clear_pending = true;
    }

    fn forget_terminal_state(&mut self) {
        self.state.foreground = None;
        self.state.background = None;
        self.state.cursor = None;
    }

    /// Limits drawing to the part of the frame that fits into the terminal.
    ///
    /// `None`, the default, draws the whole frame, which garbles the last row and
    /// column if the terminal is smaller. A change redraws the next frame completely.
    pub fn set_visible_size(&mut self, size: Option<Size>) {
        if self.visible_size != size {
            self.visible_size = size;
            self.invalidate();
        }
    }

    /// Selects whether terminals that support synchronized updates show every frame
    /// at once, which prevents tearing. Other terminals ignore it.
    ///
    /// Disabled by default. [`Self::restore_terminal`] disables it again.
    pub fn set_synchronized(&mut self, enabled: bool) {
        self.modes.synchronized = enabled;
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

        if self.modes.synchronized {
            // An interrupted write may have left an update open.
            buffer.push_str("\x1b[?2026l");
        }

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

        self.previous_frame = None;
        self.forget_terminal_state();
        self.clear_pending = false;
        self.modes = TerminalModes::default();

        Ok(())
    }

    fn move_cursor(state: &mut TerminalState, position: Vec2i) {
        if state.cursor == Some(position) {
            return;
        }

        let buffer = &mut state.output_buffer;
        buffer.push_str("\x1b[");
        match state.cursor {
            // Moving forward in a row needs fewer bytes than an absolute position.
            Some(cursor) if cursor.y == position.y && cursor.x < position.x => {
                let distance = (position.x - cursor.x) as u32;
                if distance > 1 {
                    push_number(buffer, distance);
                }
                buffer.push('C');
            }
            _ => {
                push_number(buffer, position.y as u32 + 1);
                buffer.push(';');
                push_number(buffer, position.x as u32 + 1);
                buffer.push('H');
            }
        }

        state.cursor = Some(position);
    }
}
