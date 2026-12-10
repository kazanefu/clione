use std::path::PathBuf;

use clione::{clione_render::Camera, prelude::*};
use clione_image::save_ron;

const HEADER: &str =
    "Ctrl+S Save | Ctrl+Q Quit | Ctrl+Z Undo | Ctrl+Y Redo | Ctrl+L Clear | F1 Help";
const HISTORY_LIMIT: usize = 100;
const MAX_EDIT_CELLS: usize = 65_536;

pub(crate) struct EditorPlugin {
    pub(crate) state: EditorState,
    pub(crate) frame_size: Size,
}

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        let mut state = self.state.clone();
        state.display_width = usize::from(self.frame_size.width);
        app.insert_resource(state);

        let camera = app.world_mut().spawn();
        app.world_mut().insert(
            camera,
            Camera {
                target_rect: Rect::new(Vec2i::new(0, 0), self.frame_size),
                ..Default::default()
            },
        );
        app.world_mut().insert(camera, Transform::default());

        let size = self.state.source.size();
        let canvas = app.world_mut().spawn();
        app.world_mut().insert(
            canvas,
            CellsSprite {
                cells: canvas_cells(&self.state.source),
                size,
                priority: 0,
                center: Vec2::default(),
                layer: Layer(0),
                active: true,
            },
        );
        app.world_mut()
            .insert(canvas, Transform::from_translation(Vec2::new(0.0, 2.0)));

        spawn_label(app, UiElement::Header, 0, 0, 10);
        spawn_label(app, UiElement::FileInfo, 0, 1, 10);
        spawn_label(
            app,
            UiElement::InstructionFirst,
            0,
            self.state.source.size().height as i32 + 2,
            10,
        );
        spawn_label(
            app,
            UiElement::InstructionSecond,
            0,
            self.state.source.size().height as i32 + 3,
            10,
        );
        spawn_label(
            app,
            UiElement::Command,
            0,
            self.state.source.size().height as i32 + 4,
            10,
        );
        spawn_label(app, UiElement::Cursor, 0, 2, 100);

        app.add_systems(ScheduleStage::Update, handle_editor_input)
            .add_systems(ScheduleStage::Update, refresh_editor_view);
        let input = app
            .system_id(handle_editor_input)
            .expect("editor input system was just added");
        let refresh = app
            .system_id(refresh_editor_view)
            .expect("editor refresh system was just added");
        app.add_dependency(input, refresh)
            .expect("editor refresh must run after input");
    }
}

#[derive(Clone)]
pub(crate) struct EditorState {
    source: ImageSource,
    path: PathBuf,
    cursor_x: u16,
    cursor_y: u16,
    mode: Mode,
    previous_mode: Mode,
    command: String,
    last_command: String,
    status: String,
    dirty: bool,
    ui_dirty: bool,
    content_dirty: bool,
    display_width: usize,
    quit_armed: bool,
    show_help: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Text,
    Foreground,
    Background,
    Command,
}

#[derive(Clone)]
struct Snapshot {
    source: ImageSource,
    cursor_x: u16,
    cursor_y: u16,
}

#[derive(Clone, Copy)]
enum UiElement {
    Header,
    FileInfo,
    InstructionFirst,
    InstructionSecond,
    Command,
    Cursor,
}

impl EditorState {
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
            quit_armed: false,
            show_help: false,
            undo: Vec::with_capacity(HISTORY_LIMIT),
            redo: Vec::with_capacity(HISTORY_LIMIT),
        })
    }

    fn size(&self) -> Size {
        self.source.size()
    }

    fn current_index(&self) -> usize {
        usize::from(self.cursor_y) * usize::from(self.size().width) + usize::from(self.cursor_x)
    }

    fn current_cell(&self) -> Cell {
        self.source
            .cells_at(match &self.source {
                ImageSource::Single(_) => 0,
                ImageSource::Atlas(atlas) => atlas.index,
            })
            .and_then(|cells| cells.get(self.current_index()))
            .copied()
            .unwrap_or_else(Cell::transparent)
    }

    fn current_cell_mut(&mut self) -> Option<&mut Cell> {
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

    fn remember(&mut self) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(Snapshot {
            source: self.source.clone(),
            cursor_x: self.cursor_x,
            cursor_y: self.cursor_y,
        });
        self.redo.clear();
    }

    fn set_glyph(&mut self, glyph: Option<char>) {
        if self.current_cell().glyph == glyph {
            return;
        }
        self.remember();
        if let Some(cell) = self.current_cell_mut() {
            cell.glyph = glyph;
        }
        self.mark_content_changed();
    }

    fn set_color(&mut self, foreground: bool, color: Color) {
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

    fn mark_content_changed(&mut self) {
        self.dirty = true;
        self.content_dirty = true;
        self.ui_dirty = true;
        self.quit_armed = false;
        self.status = "Modified".to_owned();
    }

    fn move_cursor(&mut self, key: Key) {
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
            self.ui_dirty = true;
            self.quit_armed = false;
        }
    }

    fn advance_after_glyph(&mut self) {
        let size = self.size();
        if self.cursor_x + 1 < size.width {
            self.cursor_x += 1;
        } else if self.cursor_y + 1 < size.height {
            self.cursor_x = 0;
            self.cursor_y += 1;
        }
        self.ui_dirty = true;
    }
}

fn spawn_label(app: &mut App, element: UiElement, x: i32, y: i32, priority: i32) {
    let entity = app.world_mut().spawn();
    let mut sprite = TextSprite::new("");
    sprite.priority = priority;
    sprite.foreground_color = Color::Default;
    sprite.background_color = Color::Default;
    app.world_mut().insert(entity, element);
    app.world_mut().insert(entity, sprite);
    app.world_mut().insert(
        entity,
        Transform::from_translation(Vec2::new(x as f32, y as f32)),
    );
}

fn canvas_cells(source: &ImageSource) -> Vec<Cell> {
    source
        .cells()
        .unwrap_or_default()
        .iter()
        .copied()
        .map(|mut cell| {
            if !cell.is_transparent() {
                cell.foreground = resolved_color(cell.foreground);
                cell.background = resolved_color(cell.background);
            }
            cell
        })
        .collect()
}

fn handle_editor_input(context: &mut SystemContext) {
    let Some(mut reader) = context.message_reader::<InputEvent>() else {
        return;
    };
    let Some(state) = context.resource_mut::<EditorState>() else {
        return;
    };
    let mut should_exit = false;
    for event in reader.read() {
        match event {
            InputEvent::Keyboard(keyboard) if keyboard.state == ButtonState::Pressed => {
                should_exit |=
                    handle_key(state, keyboard.key, keyboard.key_code, keyboard.modifiers);
            }
            InputEvent::Text(text) => handle_text(state, text),
            InputEvent::Quit => should_exit |= request_quit(state),
            InputEvent::Resize(_) | InputEvent::Keyboard(_) => {}
        }
    }
    if should_exit {
        context
            .resource_mut::<AppExit>()
            .expect("App installs AppExit")
            .request();
    }
}

fn handle_key(
    state: &mut EditorState,
    key: Key,
    key_code: Option<KeyCode>,
    modifiers: KeyboardModifiers,
) -> bool {
    if modifiers.contains(KeyboardModifiers::CONTROL) {
        let control_key = match key {
            Key::Char(character) => Some(character.to_ascii_lowercase()),
            _ => None,
        };
        match control_key {
            Some('s') => save(state),
            Some('q') => return request_quit(state),
            Some('z') => undo(state),
            Some('y') => redo(state),
            Some('l') => clear_commands(state),
            Some('h') => {
                state.show_help = !state.show_help;
                state.ui_dirty = true;
            }
            Some('p') => {
                if state.mode != Mode::Command {
                    state.previous_mode = state.mode;
                    state.mode = Mode::Command;
                    state.command.clear();
                    state.status.clear();
                    state.ui_dirty = true;
                }
            }
            Some('m') => {
                state.mode = match state.mode {
                    Mode::Text => Mode::Foreground,
                    Mode::Foreground => Mode::Background,
                    Mode::Background | Mode::Command => Mode::Text,
                };
                state.ui_dirty = true;
            }
            _ => {}
        }
        return false;
    }

    if key == Key::Escape || key_code == Some(KeyCode::Escape) {
        if state.mode == Mode::Command {
            state.mode = state.previous_mode;
            state.command.clear();
            state.status = "Command cancelled".to_owned();
            state.ui_dirty = true;
        }
        return false;
    }

    if key_code == Some(KeyCode::F1) || key == Key::Code(KeyCode::F1) {
        state.show_help = !state.show_help;
        state.ui_dirty = true;
        return false;
    }

    if state.mode == Mode::Command {
        match key {
            Key::Enter => return execute_command(state),
            Key::Backspace => {
                state.command.pop();
                state.ui_dirty = true;
            }
            _ if key_code == Some(KeyCode::Backspace) => {
                state.command.pop();
                state.ui_dirty = true;
            }
            _ => {}
        }
        return false;
    }

    match key {
        Key::Up | Key::Down | Key::Left | Key::Right => state.move_cursor(key),
        Key::Enter => {
            if state.cursor_y + 1 < state.size().height {
                state.cursor_y += 1;
                state.cursor_x = 0;
                state.ui_dirty = true;
            }
        }
        Key::Backspace | Key::Code(KeyCode::Delete) if state.mode == Mode::Text => {
            if key == Key::Backspace {
                if state.cursor_x > 0 {
                    state.cursor_x -= 1;
                } else if state.cursor_y > 0 {
                    state.cursor_y -= 1;
                    state.cursor_x = state.size().width - 1;
                }
            }
            state.set_glyph(None);
            state.ui_dirty = true;
        }
        _ if key_code == Some(KeyCode::Delete) && state.mode == Mode::Text => {
            state.set_glyph(None);
        }
        _ => {}
    }
    false
}

fn handle_text(state: &mut EditorState, text: &str) {
    if state.mode == Mode::Command {
        state.command.push_str(text);
        state.ui_dirty = true;
        return;
    }

    match state.mode {
        Mode::Text => {
            for character in text.chars().filter(|character| !character.is_control()) {
                state.set_glyph(Some(character));
                state.advance_after_glyph();
            }
        }
        Mode::Foreground | Mode::Background if text.chars().count() == 1 => {
            match text.chars().next().unwrap() {
                'd' | 'D' => state.set_color(state.mode == Mode::Foreground, Color::Default),
                't' | 'T' => state.set_color(state.mode == Mode::Foreground, Color::Transparent),
                '[' | ']' => {
                    let cell = state.current_cell();
                    let foreground = state.mode == Mode::Foreground;
                    let current = if foreground {
                        cell.foreground
                    } else {
                        cell.background
                    };
                    let current = match current {
                        Color::Indexed(index) => index,
                        _ if text == "[" => 1,
                        _ => 0,
                    };
                    let next = if text == "[" {
                        current.saturating_sub(1)
                    } else {
                        current.saturating_add(1)
                    };
                    state.set_color(foreground, Color::Indexed(next));
                }
                _ => {}
            }
        }
        Mode::Foreground | Mode::Background => {}
        Mode::Command => unreachable!(),
    }
}

fn execute_command(state: &mut EditorState) -> bool {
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

fn parse_color(mut words: std::str::SplitWhitespace<'_>) -> Result<Color, String> {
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

fn parse_channel(value: Option<&str>) -> Result<u8, String> {
    value
        .ok_or_else(|| "Usage: fg|bg rgb R G B".to_owned())?
        .parse::<u8>()
        .map_err(|_| "RGB channels must be integers from 0 to 255".to_owned())
}

fn finish_command(state: &mut EditorState, command: String) {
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

fn save(state: &mut EditorState) {
    match save_ron(&state.path, &state.source) {
        Ok(()) => {
            state.dirty = false;
            state.quit_armed = false;
            state.status = format!("Saved {}", state.path.display());
        }
        Err(error) => state.status = format!("Save failed: {error}"),
    }
    state.ui_dirty = true;
}

fn request_quit(state: &mut EditorState) -> bool {
    if state.dirty && !state.quit_armed {
        state.quit_armed = true;
        state.status = "Unsaved changes: Ctrl+Q again to quit without saving".to_owned();
        state.ui_dirty = true;
        false
    } else {
        true
    }
}

fn undo(state: &mut EditorState) {
    let Some(snapshot) = state.undo.pop() else {
        state.status = "Nothing to undo".to_owned();
        state.ui_dirty = true;
        return;
    };
    state.redo.push(Snapshot {
        source: state.source.clone(),
        cursor_x: state.cursor_x,
        cursor_y: state.cursor_y,
    });
    state.source = snapshot.source;
    state.cursor_x = snapshot.cursor_x;
    state.cursor_y = snapshot.cursor_y;
    state.dirty = true;
    state.content_dirty = true;
    state.ui_dirty = true;
    state.status = "Undo".to_owned();
}

fn redo(state: &mut EditorState) {
    let Some(snapshot) = state.redo.pop() else {
        state.status = "Nothing to redo".to_owned();
        state.ui_dirty = true;
        return;
    };
    state.undo.push(Snapshot {
        source: state.source.clone(),
        cursor_x: state.cursor_x,
        cursor_y: state.cursor_y,
    });
    state.source = snapshot.source;
    state.cursor_x = snapshot.cursor_x;
    state.cursor_y = snapshot.cursor_y;
    state.dirty = true;
    state.content_dirty = true;
    state.ui_dirty = true;
    state.status = "Redo".to_owned();
}

fn clear_canvas(state: &mut EditorState) {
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

fn clear_commands(state: &mut EditorState) {
    state.command.clear();
    state.last_command.clear();
    state.status.clear();
    state.ui_dirty = true;
}

fn refresh_editor_view(context: &mut SystemContext) {
    let Some(state) = context.resource_mut::<EditorState>() else {
        return;
    };
    if state.content_dirty {
        let cells = canvas_cells(&state.source);
        let size = state.size();
        let mut canvas = context.query_mut::<&mut CellsSprite>();
        for (_, sprite) in canvas.iter_mut() {
            sprite.cells.clone_from(&cells);
            sprite.size = size;
        }
        state.content_dirty = false;
    }
    if !state.ui_dirty {
        return;
    }
    state.ui_dirty = false;

    let size = state.size();
    let info = format!(
        "{}  {}x{}  Mode: {}{}",
        state.path.display(),
        size.width,
        size.height,
        mode_name(state.mode),
        if state.dirty { "  [modified]" } else { "" }
    );
    let instruction = instructions_for(state.mode, state.show_help);
    let (instruction_first, instruction_second) = wrap_two_lines(instruction, state.display_width);
    let command_text = if state.mode == Mode::Command {
        format!(":{}", state.command)
    } else if !state.status.is_empty() {
        state.status.clone()
    } else if !state.last_command.is_empty() {
        state.last_command.clone()
    } else {
        "Ctrl+P command prompt".to_owned()
    };
    let cell = state.current_cell();
    let cursor = cursor_display(cell);

    let mut elements = context.query_mut::<(
        &UiElement,
        &mut TextSprite,
        &mut Transform,
        &mut GlobalTransform,
    )>();
    for (_, (element, sprite, transform, global_transform)) in elements.iter_mut() {
        match element {
            UiElement::Header => set_text(
                sprite,
                HEADER,
                Color::Rgb {
                    r: 255,
                    g: 220,
                    b: 100,
                },
                Color::Default,
            ),
            UiElement::FileInfo => set_text(sprite, &info, Color::Default, Color::Default),
            UiElement::InstructionFirst => set_text(
                sprite,
                &instruction_first,
                Color::Rgb {
                    r: 120,
                    g: 210,
                    b: 255,
                },
                Color::Default,
            ),
            UiElement::InstructionSecond => set_text(
                sprite,
                &instruction_second,
                Color::Rgb {
                    r: 120,
                    g: 210,
                    b: 255,
                },
                Color::Default,
            ),
            UiElement::Command => set_text(
                sprite,
                &command_text,
                Color::Rgb {
                    r: 180,
                    g: 255,
                    b: 180,
                },
                Color::Default,
            ),
            UiElement::Cursor => {
                set_text(sprite, &cursor.0, cursor.1, cursor.2);
                transform.translation =
                    Vec2::new(state.cursor_x as f32, state.cursor_y as f32 + 2.0);
                *global_transform = GlobalTransform::from_transform(transform);
            }
        }
    }
}

fn instructions_for(mode: Mode, show_help: bool) -> &'static str {
    if show_help {
        "Ctrl+S save | Ctrl+Q quit | Ctrl+Z undo | Ctrl+Y redo | Ctrl+M mode | Ctrl+P command | Ctrl+L clear | F1 help | Color: fg rgb 255 80 20 or bg indexed 42"
    } else {
        match mode {
            Mode::Text => {
                "Text: arrows move | printable keys write | Backspace previous | Delete current | Enter moves down | Ctrl+M cycles modes | Ctrl+P commands"
            }
            Mode::Foreground => {
                "Foreground: arrows move | d Default | t Transparent | [ ] cycle Indexed | RGB channels 0..255 | Ctrl+P then type: fg rgb 255 80 20 | Enter"
            }
            Mode::Background => {
                "Background: arrows move | d Default | t Transparent | [ ] cycle Indexed | RGB channels 0..255 | Ctrl+P then type: bg rgb 255 80 20 | Enter"
            }
            Mode::Command => {
                "Commands: save, quit, undo, redo, clear, mode text|fg|bg | Colors: fg|bg default|transparent|indexed 42|rgb 255 80 20 | Enter"
            }
        }
    }
}

fn wrap_two_lines(text: &str, width: usize) -> (String, String) {
    let width = width.max(1);
    let mut first = String::new();
    let mut second = String::new();
    let mut second_line = false;
    for word in text.split_whitespace() {
        if !second_line && !first.is_empty() && first.len() + word.len() + 1 > width {
            second_line = true;
        }
        let line = if second_line { &mut second } else { &mut first };
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    (first, second)
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Text => "Text",
        Mode::Foreground => "Foreground",
        Mode::Background => "Background",
        Mode::Command => "Command",
    }
}

fn cursor_display(cell: Cell) -> (String, Color, Color) {
    let Some(character) = cell.glyph else {
        return ("█".to_owned(), Color::Default, Color::Indexed(8));
    };
    let foreground = resolved_color(cell.background);
    let background = resolved_color(cell.foreground);
    if foreground == background {
        (character.to_string(), Color::Default, Color::Indexed(8))
    } else {
        (character.to_string(), foreground, background)
    }
}

fn resolved_color(color: Color) -> Color {
    if color == Color::Transparent {
        Color::Default
    } else {
        color
    }
}

fn set_text(sprite: &mut TextSprite, text: &str, foreground: Color, background: Color) {
    sprite.text.clear();
    sprite.text.push_str(text);
    sprite.foreground_color = foreground;
    sprite.background_color = background;
    sprite.update_cells_cache();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn test_app() -> App {
        let source = ImageSource::Single(Image {
            size: Size::new(3, 2),
            cells: vec![Cell::transparent(); 6],
        });
        let mut app = App::new();
        app.add_plugins(clione::clione_core::CorePlugins)
            .add_plugins(clione::DefaultRenderPlugin {
                output_frame_size: Size::new(80, 7),
            })
            .add_plugins(clione::InputPlugin)
            .add_plugins(EditorPlugin {
                state: EditorState::new(source, PathBuf::from("test.climage")).unwrap(),
                frame_size: Size::new(80, 7),
            });
        app
    }

    fn key_event(key: Key, modifiers: KeyboardModifiers) -> InputEvent {
        InputEvent::Keyboard(KeyboardEvent {
            key,
            key_code: None,
            modifiers,
            state: ButtonState::Pressed,
        })
    }

    fn type_char(app: &mut App, character: char) {
        app.world_mut()
            .send_message(InputEvent::Text(character.to_string()));
        app.update_with_delta(Duration::ZERO);
    }

    #[test]
    fn text_input_moves_cursor_and_undo_restores_the_cell() {
        let mut app = test_app();
        type_char(&mut app, 'A');

        let state = app.world().resource::<EditorState>().unwrap();
        assert_eq!(state.current_cell().glyph, None);
        assert_eq!(state.cursor_x, 1);
        assert_eq!(
            state.source.cells_at(0).unwrap().first().unwrap().glyph,
            Some('A')
        );
        let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
        let rendered = frame.get(Vec2i::new(0, 2)).unwrap();
        assert_eq!(rendered.glyph, Some('A'));
        assert_ne!(rendered.foreground, Color::Transparent);
        assert_ne!(rendered.background, Color::Transparent);
        let source_cell = app
            .world()
            .resource::<EditorState>()
            .unwrap()
            .source
            .cells_at(0)
            .unwrap()[0];
        assert_eq!(source_cell.foreground, Color::Transparent);
        assert_eq!(source_cell.background, Color::Transparent);

        app.world_mut()
            .send_message(key_event(Key::Char('z'), KeyboardModifiers::CONTROL));
        app.update_with_delta(Duration::ZERO);
        let state = app.world().resource::<EditorState>().unwrap();
        assert_eq!(state.cursor_x, 0);
        assert_eq!(state.current_cell().glyph, None);
    }

    #[test]
    fn command_can_set_rgb_cell_color_and_clear_command_line() {
        let mut app = test_app();
        app.world_mut()
            .send_message(key_event(Key::Char('p'), KeyboardModifiers::CONTROL));
        app.update_with_delta(Duration::ZERO);
        for character in "fg rgb 12 34 56".chars() {
            type_char(&mut app, character);
        }
        app.world_mut()
            .send_message(key_event(Key::Enter, KeyboardModifiers::default()));
        app.update_with_delta(Duration::ZERO);

        let state = app.world().resource::<EditorState>().unwrap();
        assert_eq!(
            state.current_cell().foreground,
            Color::Rgb {
                r: 12,
                g: 34,
                b: 56
            }
        );
        assert_eq!(state.mode, Mode::Text);
    }

    #[test]
    fn wraps_instructions_without_clipping_or_reordering() {
        let instruction = "12345678 xx a";
        let (first, second) = wrap_two_lines(instruction, 10);

        assert!(first.chars().count() <= 10);
        assert!(second.chars().count() <= 10);
        assert_eq!(format!("{first} {second}"), instruction);

        assert!(HEADER.len() <= 80);
        for instruction in [
            instructions_for(Mode::Text, false),
            instructions_for(Mode::Foreground, false),
            instructions_for(Mode::Background, false),
            instructions_for(Mode::Command, false),
            instructions_for(Mode::Text, true),
        ] {
            let (first, second) = wrap_two_lines(instruction, 80);
            assert!(first.len() <= 80, "{first}");
            assert!(second.len() <= 80, "{second}");
            let wrapped = if second.is_empty() {
                first
            } else {
                format!("{first} {second}")
            };
            assert_eq!(wrapped, instruction);
        }
    }

    #[test]
    fn save_writes_climage_and_marks_document_clean() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "clione-aa-editor-{}-{nonce}.climage",
            std::process::id()
        ));
        let mut state = EditorState::new(
            ImageSource::Single(Image {
                size: Size::new(1, 1),
                cells: vec![Cell::transparent()],
            }),
            path.clone(),
        )
        .unwrap();
        state.set_glyph(Some('X'));

        save(&mut state);
        let loaded = clione_image::load_ron(&path).unwrap();
        std::fs::remove_file(path).unwrap();

        assert!(!state.dirty);
        assert_eq!(loaded.cells().unwrap()[0].glyph, Some('X'));
    }

    #[test]
    fn quit_requires_confirmation_when_there_are_unsaved_changes() {
        let mut app = test_app();
        type_char(&mut app, 'X');
        let ctrl_q = key_event(Key::Char('q'), KeyboardModifiers::CONTROL);

        app.world_mut().send_message(ctrl_q.clone());
        app.update_with_delta(Duration::ZERO);
        assert!(!app.world().resource::<AppExit>().unwrap().is_requested());

        app.world_mut().send_message(ctrl_q);
        app.update_with_delta(Duration::ZERO);
        assert!(app.world().resource::<AppExit>().unwrap().is_requested());
    }
}
