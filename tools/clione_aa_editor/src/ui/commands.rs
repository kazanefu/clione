//! Commands of the prompt and the actions shared with key bindings.

use clione::prelude::*;

use super::state::{EditorState, MAX_EDIT_CELLS, Mode, Snapshot};
use crate::file::{self, ImageFormat};

/// Runs the typed command, returning whether the editor should exit.
pub(super) fn execute_command(state: &mut EditorState) -> bool {
    let command = state.command.trim().to_owned();
    let mut words = command.split_whitespace();
    let name = words.next().unwrap_or_default();
    let mut should_exit = false;
    match name {
        "save" | "write" | "w" => save(state),
        "quit" | "q" => should_exit = request_quit(state),
        "q!" | "quit!" => should_exit = true,
        "undo" => undo(state),
        "redo" => redo(state),
        "clear" => clear_canvas(state),
        "format" => {
            let format = match words.next() {
                Some("ron" | "climage") => Some(ImageFormat::Ron),
                Some("binary" | "bclimg") => Some(ImageFormat::Binary),
                _ => None,
            };
            if words.next().is_some() || format.is_none() {
                state.status = "Usage: format ron|binary".to_owned();
            } else if let Some(format) = format {
                set_format(state, format);
            }
        }
        "resize" | "size" => match parse_size(words) {
            Ok(size) => match resize_canvas(state, size) {
                Ok(()) => {}
                Err(error) => state.status = error,
            },
            Err(error) => state.status = error,
        },
        "clear-commands" => clear_commands(state),
        "help" => state.show_help = !state.show_help,
        "mode" => {
            state.mode = match words.next() {
                Some("text") => Mode::Text,
                Some("fg" | "foreground") => Mode::Foreground,
                Some("bg" | "background") => Mode::Background,
                _ => {
                    state.status = "Usage: mode text|fg|bg".to_owned();
                    finish_command(state, command);
                    return false;
                }
            };
        }
        "fg" | "foreground" => match parse_color(words) {
            Ok(color) => state.set_color(true, color),
            Err(error) => state.status = error,
        },
        "bg" | "background" => match parse_color(words) {
            Ok(color) => state.set_color(false, color),
            Err(error) => state.status = error,
        },
        "" => {}
        _ => state.status = format!("Unknown command: {name}"),
    }
    finish_command(state, command);
    should_exit
}

pub(super) fn parse_color(mut words: std::str::SplitWhitespace<'_>) -> Result<Color, String> {
    match words.next() {
        Some("default") => Ok(Color::Default),
        Some("transparent") => Ok(Color::Transparent),
        Some("indexed") => words
            .next()
            .ok_or_else(|| "Usage: fg|bg indexed 0..255".to_owned())?
            .parse::<u8>()
            .map(Color::Indexed)
            .map_err(|_| "Indexed color must be an integer from 0 to 255".to_owned()),
        Some("rgb") => {
            let red = parse_channel(words.next())?;
            let green = parse_channel(words.next())?;
            let blue = parse_channel(words.next())?;
            Ok(Color::Rgb {
                r: red,
                g: green,
                b: blue,
            })
        }
        _ => Err("Use: fg|bg default|transparent|indexed N|rgb R G B".to_owned()),
    }
}

pub(super) fn parse_channel(value: Option<&str>) -> Result<u8, String> {
    value
        .ok_or_else(|| "Usage: fg|bg rgb R G B".to_owned())?
        .parse::<u8>()
        .map_err(|_| "RGB channels must be integers from 0 to 255".to_owned())
}

pub(super) fn parse_size(mut words: std::str::SplitWhitespace<'_>) -> Result<Size, String> {
    let parse_dimension = |value: Option<&str>, name: &str| {
        let value = value.ok_or_else(|| format!("Usage: resize WIDTH HEIGHT (missing {name})"))?;
        let value = value
            .parse::<u16>()
            .map_err(|_| format!("{name} must be an integer from 1 to 65535"))?;
        if value == 0 {
            return Err(format!("{name} must be greater than zero"));
        }
        Ok(value)
    };
    let width = parse_dimension(words.next(), "width")?;
    let height = parse_dimension(words.next(), "height")?;
    if words.next().is_some() {
        return Err("Usage: resize WIDTH HEIGHT".to_owned());
    }
    if usize::from(width) * usize::from(height) > MAX_EDIT_CELLS {
        return Err(format!("image area must not exceed {MAX_EDIT_CELLS} cells"));
    }
    Ok(Size::new(width, height))
}

pub(super) fn resize_canvas(state: &mut EditorState, size: Size) -> Result<(), String> {
    if size == state.size() {
        state.status = "Canvas size unchanged".to_owned();
        state.ui_dirty = true;
        return Ok(());
    }
    let source = resized_source(&state.source, size)?;
    state.remember();
    state.source = source;
    state.cursor_x = state.cursor_x.min(size.width - 1);
    state.cursor_y = state.cursor_y.min(size.height - 1);
    state.clamp_camera();
    state.ensure_cursor_visible();
    state.mark_content_changed();
    state.status = format!("Resized to {}x{}", size.width, size.height);
    Ok(())
}

/// Resizes every image of the source, keeping the top-left part of each.
pub(super) fn resized_source(source: &ImageSource, size: Size) -> Result<ImageSource, String> {
    let old_size = source.size();
    match source {
        ImageSource::Single(image) => Ok(ImageSource::Single(Image {
            size,
            cells: resize_cells(&image.cells, old_size, size)?,
        })),
        ImageSource::Atlas(atlas) => {
            let old_area = usize::from(old_size.width) * usize::from(old_size.height);
            let new_area = usize::from(size.width) * usize::from(size.height);
            let frame_count = atlas.cells.len() / old_area;
            if frame_count == 0 || atlas.index >= frame_count {
                return Err("the selected atlas frame does not contain a full image".to_owned());
            }
            let cell_count = frame_count
                .checked_mul(new_area)
                .ok_or_else(|| "resized atlas is too large".to_owned())?;
            let mut cells = Vec::new();
            cells
                .try_reserve_exact(cell_count)
                .map_err(|error| format!("Cannot allocate resized atlas: {error}"))?;
            cells.resize(cell_count, Cell::transparent());
            for frame_index in 0..frame_count {
                let old_start = frame_index * old_area;
                let new_start = frame_index * new_area;
                copy_overlap(
                    &atlas.cells[old_start..old_start + old_area],
                    old_size,
                    &mut cells[new_start..new_start + new_area],
                    size,
                );
            }
            Ok(ImageSource::Atlas(ImageAtlas {
                index: atlas.index,
                size,
                cells,
            }))
        }
    }
}

pub(super) fn resize_cells(
    cells: &[Cell],
    old_size: Size,
    new_size: Size,
) -> Result<Vec<Cell>, String> {
    let cell_count = usize::from(new_size.width) * usize::from(new_size.height);
    let mut resized = Vec::new();
    resized
        .try_reserve_exact(cell_count)
        .map_err(|error| format!("Cannot allocate resized image: {error}"))?;
    resized.resize(cell_count, Cell::transparent());
    copy_overlap(cells, old_size, &mut resized, new_size);
    Ok(resized)
}

/// Copies the area that both sizes have in common.
pub(super) fn copy_overlap(source: &[Cell], old_size: Size, target: &mut [Cell], new_size: Size) {
    let copy_width = usize::from(old_size.width.min(new_size.width));
    let copy_height = usize::from(old_size.height.min(new_size.height));
    let old_width = usize::from(old_size.width);
    let new_width = usize::from(new_size.width);
    for y in 0..copy_height {
        let source_start = y * old_width;
        let target_start = y * new_width;
        target[target_start..target_start + copy_width]
            .copy_from_slice(&source[source_start..source_start + copy_width]);
    }
}

pub(super) fn finish_command(state: &mut EditorState, command: String) {
    state.last_command = if command.is_empty() {
        String::new()
    } else {
        format!(":{command}")
    };
    state.command.clear();
    if state.mode == Mode::Command {
        state.mode = state.previous_mode;
    }
    state.ui_dirty = true;
}

pub(super) fn save(state: &mut EditorState) {
    match file::save_source(&state.path, &state.source) {
        Ok(()) => {
            state.dirty = false;
            state.quit_armed = false;
            state.status = format!("Saved {}", state.path.display());
        }
        Err(error) => state.status = format!("Save failed: {error}"),
    }
    state.ui_dirty = true;
}

/// Changes the extension of the output path. The new file is written on save.
pub(super) fn set_format(state: &mut EditorState, format: ImageFormat) {
    match file::format_for_path(&state.path) {
        Ok(current) if current == format => {
            state.status = format!("Already using {} format", format.name());
        }
        Ok(_) => {
            state.path = file::path_with_format(&state.path, format);
            state.dirty = true;
            state.quit_armed = false;
            state.status = format!(
                "Output format set to {} (.{}); save to write the new file",
                format.name(),
                match format {
                    ImageFormat::Ron => "climage",
                    ImageFormat::Binary => "bclimg",
                }
            );
        }
        Err(error) => state.status = error,
    }
    state.ui_dirty = true;
}

/// Returns whether the editor may exit.
///
/// The first request with unsaved changes only shows a warning.
pub(super) fn request_quit(state: &mut EditorState) -> bool {
    if state.dirty && !state.quit_armed {
        state.quit_armed = true;
        state.status = "Unsaved changes: Ctrl+Q again to quit without saving".to_owned();
        state.ui_dirty = true;
        false
    } else {
        true
    }
}

pub(super) fn undo(state: &mut EditorState) {
    let Some(snapshot) = state.undo.pop() else {
        state.status = "Nothing to undo".to_owned();
        state.ui_dirty = true;
        return;
    };
    state.redo.push(Snapshot {
        source: state.source.clone(),
        cursor_x: state.cursor_x,
        cursor_y: state.cursor_y,
        camera_x: state.camera_x,
        camera_y: state.camera_y,
    });
    state.source = snapshot.source;
    state.cursor_x = snapshot.cursor_x;
    state.cursor_y = snapshot.cursor_y;
    state.camera_x = snapshot.camera_x;
    state.camera_y = snapshot.camera_y;
    state.clamp_camera();
    state.dirty = true;
    state.content_dirty = true;
    state.ui_dirty = true;
    state.status = "Undo".to_owned();
}

pub(super) fn redo(state: &mut EditorState) {
    let Some(snapshot) = state.redo.pop() else {
        state.status = "Nothing to redo".to_owned();
        state.ui_dirty = true;
        return;
    };
    state.undo.push(Snapshot {
        source: state.source.clone(),
        cursor_x: state.cursor_x,
        cursor_y: state.cursor_y,
        camera_x: state.camera_x,
        camera_y: state.camera_y,
    });
    state.source = snapshot.source;
    state.cursor_x = snapshot.cursor_x;
    state.cursor_y = snapshot.cursor_y;
    state.camera_x = snapshot.camera_x;
    state.camera_y = snapshot.camera_y;
    state.clamp_camera();
    state.dirty = true;
    state.content_dirty = true;
    state.ui_dirty = true;
    state.status = "Redo".to_owned();
}

pub(super) fn clear_canvas(state: &mut EditorState) {
    let size = state.size();
    state.remember();
    match &mut state.source {
        ImageSource::Single(image) => image.cells.fill(Cell::transparent()),
        ImageSource::Atlas(atlas) => {
            let area = usize::from(size.width) * usize::from(size.height);
            let start = atlas.index * area;
            atlas.cells[start..start + area].fill(Cell::transparent());
        }
    }
    state.mark_content_changed();
    state.status = "Canvas cleared".to_owned();
}

pub(super) fn clear_commands(state: &mut EditorState) {
    state.command.clear();
    state.last_command.clear();
    state.status.clear();
    state.ui_dirty = true;
}
