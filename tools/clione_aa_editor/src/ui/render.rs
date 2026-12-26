//! The editor view: canvas, cursor, and text rows.

use clione::{clione_render::Camera, prelude::*};

use super::{
    input::handle_editor_input,
    state::{EditorState, Mode, UI_ROWS},
};

pub(super) const HEADER: &str =
    "Ctrl+S Save | Ctrl+Q Quit | Ctrl+Z Undo | Ctrl+Y Redo | Ctrl+L Clear | F1 Help";

/// Marks the camera that scrolls over the canvas. The text rows use another one.
#[derive(Clone, Copy)]
pub(super) struct WorldCamera;

pub(crate) struct EditorPlugin {
    pub(crate) state: EditorState,
    pub(crate) frame_size: Size,
}

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        struct EditorInputSet;
        struct EditorRefreshSet;
        impl SystemSet for EditorInputSet {}
        impl SystemSet for EditorRefreshSet {}

        let mut state = self.state.clone();
        state.display_width = usize::from(self.frame_size.width);
        state.frame_size = self.frame_size;
        state.view_size = Size::new(
            self.frame_size.width,
            self.frame_size.height.saturating_sub(UI_ROWS),
        );
        app.insert_resource(state);

        let camera = app.world_mut().spawn();
        app.world_mut().insert(
            camera,
            Camera {
                target_rect: Rect::new(Vec2i::new(0, 0), self.frame_size),
                layer: std::collections::HashSet::from([Layer(0)]),
                order: 0,
                ..Default::default()
            },
        );
        app.world_mut().insert(camera, Transform::default());
        app.world_mut().insert(camera, WorldCamera);

        let ui_camera = app.world_mut().spawn();
        app.world_mut().insert(
            ui_camera,
            Camera {
                target_rect: Rect::new(Vec2i::new(0, 0), self.frame_size),
                layer: std::collections::HashSet::from([Layer(1)]),
                order: 1,
                ..Default::default()
            },
        );
        app.world_mut().insert(ui_camera, Transform::default());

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

        spawn_label(app, UiElement::Header, 0, 0, 10, Layer(1));
        spawn_label(app, UiElement::FileInfo, 0, 1, 10, Layer(1));
        let instruction_y = i32::from(self.frame_size.height) - 3;
        spawn_label(
            app,
            UiElement::InstructionFirst,
            0,
            instruction_y,
            10,
            Layer(1),
        );
        spawn_label(
            app,
            UiElement::InstructionSecond,
            0,
            instruction_y + 1,
            10,
            Layer(1),
        );
        spawn_label(app, UiElement::Command, 0, instruction_y + 2, 10, Layer(1));
        spawn_label(app, UiElement::Cursor, 0, 2, 100, Layer(0));

        app.add_set_dependency(EditorInputSet, EditorRefreshSet)
            .expect("editor system sets must have an acyclic order");
        app.add_systems_in_set(ScheduleStage::Update, EditorInputSet, handle_editor_input)
            .expect("editor input system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, EditorRefreshSet, refresh_editor_view)
            .expect("editor refresh system must be registered once");
    }
}

/// Identifies the purpose of a text sprite.
#[derive(Clone, Copy)]
pub(super) enum UiElement {
    Header,
    FileInfo,
    InstructionFirst,
    InstructionSecond,
    Command,
    Cursor,
}

pub(super) fn spawn_label(
    app: &mut App,
    element: UiElement,
    x: i32,
    y: i32,
    priority: i32,
    layer: Layer,
) {
    let entity = app.world_mut().spawn();
    let mut sprite = TextSprite::new("");
    sprite.priority = priority;
    sprite.layer = layer;
    sprite.foreground_color = Color::Default;
    sprite.background_color = Color::Default;
    app.world_mut().insert(entity, element);
    app.world_mut().insert(entity, sprite);
    app.world_mut().insert(
        entity,
        Transform::from_translation(Vec2::new(x as f32, y as f32)),
    );
}

/// Returns the cells to draw, with partly transparent cells shown in default colors.
pub(super) fn canvas_cells(source: &ImageSource) -> Vec<Cell> {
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

/// Updates the sprites and camera from the editor state when something changed.
pub(super) fn refresh_editor_view(context: &mut SystemContext) {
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

    let mut cameras = context.query_mut::<(&WorldCamera, &mut Camera)>();
    for (_, (_, camera)) in cameras.iter_mut() {
        camera.center = Vec2::new(-f32::from(state.camera_x), -f32::from(state.camera_y));
    }
    state.ui_dirty = false;

    let info = file_info(state);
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

pub(super) fn file_info(state: &EditorState) -> String {
    let size = state.size();
    let details = format!(
        "{}x{}  Frame:{}x{}  Mode:{}  Cursor:{},{}  Camera:{},{}{}",
        size.width,
        size.height,
        state.frame_size.width,
        state.frame_size.height,
        mode_name(state.mode),
        state.cursor_x,
        state.cursor_y,
        state.camera_x,
        state.camera_y,
        if state.dirty { "  [modified]" } else { "" }
    );
    let path = state.path.display().to_string();
    let path_width = state
        .display_width
        .saturating_sub(details.chars().count() + 2);
    let path = if path_width == 0 {
        String::new()
    } else if path.chars().count() > path_width {
        if path_width <= 3 {
            ".".repeat(path_width)
        } else {
            let visible = path_width - 3;
            format!("{}...", path.chars().take(visible).collect::<String>())
        }
    } else {
        path
    };
    if path.is_empty() {
        details
    } else {
        format!("{path}  {details}")
    }
}

pub(super) fn instructions_for(mode: Mode, show_help: bool) -> &'static str {
    if show_help {
        "Ctrl+S save | Ctrl+Q quit | Ctrl+Z/Y undo/redo | Ctrl+M mode | Ctrl+P command | Ctrl+L clear | F1 help | Ctrl+Arrows pan | resize W H | format ron|binary"
    } else {
        match mode {
            Mode::Text => {
                "Text: arrows move | Ctrl+arrows pan | printable keys write | Backspace previous | Delete current | Enter moves down | Ctrl+M modes | Ctrl+P commands"
            }
            Mode::Foreground => {
                "Foreground: arrows move | Ctrl+arrows pan | d Default | t Transparent | [ ] Indexed | RGB 0..255: Ctrl+P, fg rgb 255 80 20, Enter"
            }
            Mode::Background => {
                "Background: arrows move | Ctrl+arrows pan | d Default | t Transparent | [ ] Indexed | RGB 0..255: Ctrl+P, bg rgb 255 80 20, Enter"
            }
            Mode::Command => {
                "Commands: save, quit, undo, redo, clear, resize W H, format ron|binary, mode text|fg|bg | Colors: fg|bg default|transparent|indexed 42|rgb 255 80 20 | Enter"
            }
        }
    }
}

/// Splits text at a word boundary so that the first line fits into `width`.
pub(super) fn wrap_two_lines(text: &str, width: usize) -> (String, String) {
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

pub(super) fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Text => "Text",
        Mode::Foreground => "Foreground",
        Mode::Background => "Background",
        Mode::Command => "Command",
    }
}

/// Returns the glyph and colors of the cursor: the cell with inverted colors, or a
/// block if it is empty or would be invisible.
pub(super) fn cursor_display(cell: Cell) -> (String, Color, Color) {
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

pub(super) fn resolved_color(color: Color) -> Color {
    if color == Color::Transparent {
        Color::Default
    } else {
        color
    }
}

pub(super) fn set_text(sprite: &mut TextSprite, text: &str, foreground: Color, background: Color) {
    sprite.text.clear();
    sprite.text.push_str(text);
    sprite.foreground_color = foreground;
    sprite.background_color = background;
    sprite.update_cells_cache();
}
