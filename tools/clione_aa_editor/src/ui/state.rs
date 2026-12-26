//! The edited image, cursor, view, and undo history.

use std::path::PathBuf;

use clione::prelude::*;

pub(super) const HISTORY_LIMIT: usize = 100;
pub(super) const MAX_EDIT_CELLS: usize = 65_536;
/// Rows used by the header, file information, two instruction rows, and prompt.
pub(super) const UI_ROWS: u16 = 5;

/// The resource that holds the complete editor state.
#[derive(Clone)]
pub(crate) struct EditorState {
    pub(super) source: ImageSource,
    pub(super) path: PathBuf,
    pub(super) cursor_x: u16,
    pub(super) cursor_y: u16,
    pub(super) mode: Mode,
    /// The mode to return to when the command prompt closes.
    pub(super) previous_mode: Mode,
    pub(super) command: String,
    /// The last executed command, shown when there is no status.
    pub(super) last_command: String,
    pub(super) status: String,
    /// Whether there are unsaved changes.
    pub(super) dirty: bool,
    /// Whether the text rows, cursor, or view must be redrawn.
    pub(super) ui_dirty: bool,
    /// Whether the canvas sprite must be rebuilt.
    pub(super) content_dirty: bool,
    pub(super) display_width: usize,
    pub(super) frame_size: Size,
    /// The part of the frame that shows the canvas.
    pub(super) view_size: Size,
    pub(super) camera_x: u16,
    pub(super) camera_y: u16,
    /// Whether the next quit request discards unsaved changes.
    pub(super) quit_armed: bool,
    pub(super) show_help: bool,
    pub(super) undo: Vec<Snapshot>,
    pub(super) redo: Vec<Snapshot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Text,
    Foreground,
    Background,
    Command,
}

/// One undo or redo step.
#[derive(Clone)]
pub(super) struct Snapshot {
    pub(super) source: ImageSource,
    pub(super) cursor_x: u16,
    pub(super) cursor_y: u16,
    pub(super) camera_x: u16,
    pub(super) camera_y: u16,
}

impl EditorState {
    /// Creates the state for an image, padding or trimming the cells of a single image
    /// to its declared size.
    pub(crate) fn new(mut source: ImageSource, path: PathBuf) -> Result<Self, String> {
        let size = source.size();
        if size.width == 0 || size.height == 0 {
            return Err("image dimensions must be greater than zero".to_owned());
        }
        let tile_area = usize::from(size.width) * usize::from(size.height);
        if tile_area > MAX_EDIT_CELLS {
            return Err(format!("image area must not exceed {MAX_EDIT_CELLS} cells"));
        }
        match &mut source {
            ImageSource::Single(image) => {
                image.cells.resize(tile_area, Cell::transparent());
                image.cells.truncate(tile_area);
            }
            ImageSource::Atlas(atlas) if atlas.cells_at(atlas.index).is_none() => {
                return Err("the selected atlas frame does not contain a full image".to_owned());
            }
            ImageSource::Atlas(_) => {}
        }

        Ok(Self {
            source,
            path,
            cursor_x: 0,
            cursor_y: 0,
            mode: Mode::Text,
            previous_mode: Mode::Text,
            command: String::new(),
            last_command: String::new(),
            status: "Ctrl+P opens the command prompt".to_owned(),
            dirty: false,
            ui_dirty: true,
            content_dirty: false,
            display_width: 80,
            frame_size: Size::new(80, 24),
            view_size: Size::new(80, 19),
            camera_x: 0,
            camera_y: 0,
            quit_armed: false,
            show_help: false,
            undo: Vec::with_capacity(HISTORY_LIMIT),
            redo: Vec::with_capacity(HISTORY_LIMIT),
        })
    }

    pub(super) fn size(&self) -> Size {
        self.source.size()
    }

    /// Returns the index of the cursor cell within the shown image.
    pub(super) fn current_index(&self) -> usize {
        usize::from(self.cursor_y) * usize::from(self.size().width) + usize::from(self.cursor_x)
    }

    pub(super) fn current_cell(&self) -> Cell {
        self.source
            .cells_at(match &self.source {
                ImageSource::Single(_) => 0,
                ImageSource::Atlas(atlas) => atlas.index,
            })
            .and_then(|cells| cells.get(self.current_index()))
            .copied()
            .unwrap_or_else(Cell::transparent)
    }

    pub(super) fn current_cell_mut(&mut self) -> Option<&mut Cell> {
        let size = self.size();
        let index =
            usize::from(self.cursor_y) * usize::from(size.width) + usize::from(self.cursor_x);
        match &mut self.source {
            ImageSource::Single(image) => image.cells.get_mut(index),
            ImageSource::Atlas(atlas) => {
                let atlas_index = atlas.index;
                let tile_area = usize::from(size.width) * usize::from(size.height);
                atlas.cells.get_mut(atlas_index * tile_area + index)
            }
        }
    }

    /// Records the current state for undo and discards the redo history.
    ///
    /// Call this before changing the image.
    pub(super) fn remember(&mut self) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(Snapshot {
            source: self.source.clone(),
            cursor_x: self.cursor_x,
            cursor_y: self.cursor_y,
            camera_x: self.camera_x,
            camera_y: self.camera_y,
        });
        self.redo.clear();
    }

    pub(super) fn set_glyph(&mut self, glyph: Option<char>) {
        if self.current_cell().glyph == glyph {
            return;
        }
        self.remember();
        if let Some(cell) = self.current_cell_mut() {
            cell.glyph = glyph;
        }
        self.mark_content_changed();
    }

    pub(super) fn set_color(&mut self, foreground: bool, color: Color) {
        let cell = self.current_cell();
        let current = if foreground {
            cell.foreground
        } else {
            cell.background
        };
        if current == color {
            return;
        }
        self.remember();
        if let Some(cell) = self.current_cell_mut() {
            if foreground {
                cell.foreground = color;
            } else {
                cell.background = color;
            }
        }
        self.mark_content_changed();
    }

    pub(super) fn mark_content_changed(&mut self) {
        self.dirty = true;
        self.content_dirty = true;
        self.ui_dirty = true;
        self.quit_armed = false;
        self.status = "Modified".to_owned();
    }

    pub(super) fn move_cursor(&mut self, key: Key) {
        let size = self.size();
        let (x, y) = (self.cursor_x, self.cursor_y);
        match key {
            Key::Left => self.cursor_x = self.cursor_x.saturating_sub(1),
            Key::Right => self.cursor_x = (self.cursor_x + 1).min(size.width - 1),
            Key::Up => self.cursor_y = self.cursor_y.saturating_sub(1),
            Key::Down => self.cursor_y = (self.cursor_y + 1).min(size.height - 1),
            _ => {}
        }
        if x != self.cursor_x || y != self.cursor_y {
            self.ensure_cursor_visible();
            self.ui_dirty = true;
            self.quit_armed = false;
        }
    }

    /// Moves to the next cell, continuing on the next row at the end of a row.
    pub(super) fn advance_after_glyph(&mut self) {
        let size = self.size();
        if self.cursor_x + 1 < size.width {
            self.cursor_x += 1;
        } else if self.cursor_y + 1 < size.height {
            self.cursor_x = 0;
            self.cursor_y += 1;
        }
        self.ensure_cursor_visible();
        self.ui_dirty = true;
    }

    /// Scrolls the view within the canvas without moving the cursor.
    pub(super) fn pan_camera(&mut self, delta_x: i32, delta_y: i32) {
        let old_position = (self.camera_x, self.camera_y);
        let max_x = self.size().width.saturating_sub(self.view_size.width);
        let max_y = self.size().height.saturating_sub(self.view_size.height);
        self.camera_x = (i32::from(self.camera_x) + delta_x).clamp(0, i32::from(max_x)) as u16;
        self.camera_y = (i32::from(self.camera_y) + delta_y).clamp(0, i32::from(max_y)) as u16;
        if old_position != (self.camera_x, self.camera_y) {
            self.ui_dirty = true;
        }
    }

    /// Scrolls the view just far enough to show the cursor.
    pub(super) fn ensure_cursor_visible(&mut self) {
        let max_x = self.size().width.saturating_sub(self.view_size.width);
        let max_y = self.size().height.saturating_sub(self.view_size.height);
        let view_width = self.view_size.width.max(1);
        let view_height = self.view_size.height.max(1);

        if self.cursor_x < self.camera_x {
            self.camera_x = self.cursor_x;
        } else if u32::from(self.cursor_x) >= u32::from(self.camera_x) + u32::from(view_width) {
            self.camera_x = self.cursor_x.saturating_add(1).saturating_sub(view_width);
        }
        if self.cursor_y < self.camera_y {
            self.camera_y = self.cursor_y;
        } else if u32::from(self.cursor_y) >= u32::from(self.camera_y) + u32::from(view_height) {
            self.camera_y = self.cursor_y.saturating_add(1).saturating_sub(view_height);
        }
        self.camera_x = self.camera_x.min(max_x);
        self.camera_y = self.camera_y.min(max_y);
    }

    /// Keeps the view inside the canvas after its size changed.
    pub(super) fn clamp_camera(&mut self) {
        self.camera_x = self
            .camera_x
            .min(self.size().width.saturating_sub(self.view_size.width));
        self.camera_y = self
            .camera_y
            .min(self.size().height.saturating_sub(self.view_size.height));
    }
}
