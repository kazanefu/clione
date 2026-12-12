use super::{commands::*, render::*, state::*};
use clione::{clione_render::Camera, prelude::*};
use std::{path::PathBuf, time::Duration};

fn test_app() -> App {
    test_app_with_size(Size::new(3, 2), Size::new(80, 7))
}

fn test_app_with_size(size: Size, frame_size: Size) -> App {
    let source = ImageSource::Single(Image {
        size,
        cells: vec![Cell::transparent(); usize::from(size.width) * usize::from(size.height)],
    });
    let mut app = App::new();
    app.add_plugins(clione::clione_core::CorePlugins)
        .add_plugins(clione::DefaultRenderPlugin {
            output_frame_size: frame_size,
        })
        .add_plugins(clione::InputPlugin)
        .add_plugins(EditorPlugin {
            state: EditorState::new(source, PathBuf::from("test.climage")).unwrap(),
            frame_size,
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
fn cursor_and_camera_coordinates_are_always_in_file_info() {
    let mut state = EditorState::new(
        ImageSource::Single(Image {
            size: Size::new(100, 40),
            cells: vec![Cell::transparent(); 4_000],
        }),
        PathBuf::from("a-very-long-editor-file-name.climage"),
    )
    .unwrap();
    state.display_width = 80;
    state.cursor_x = 99;
    state.cursor_y = 39;
    state.camera_x = 20;
    state.camera_y = 21;

    let info = file_info(&state);
    assert!(info.contains("Cursor:99,39"));
    assert!(info.contains("Camera:20,21"));
    assert!(info.contains("Frame:80x24"));
    assert!(info.chars().count() <= 80);
}

#[test]
fn custom_frame_size_updates_the_editor_viewport() {
    let frame_size = Size::new(100, 30);
    let mut app = test_app_with_size(Size::new(200, 40), frame_size);
    app.update_with_delta(Duration::ZERO);

    let state = app.world().resource::<EditorState>().unwrap();
    assert_eq!(state.frame_size, frame_size);
    assert_eq!(state.view_size, Size::new(100, 25));
    let info = app
        .world()
        .query::<(&UiElement, &TextSprite)>()
        .iter()
        .find_map(|(_, (element, sprite))| {
            matches!(element, UiElement::FileInfo).then_some(&sprite.text)
        })
        .unwrap();
    assert!(info.contains("Frame:100x30"));
}

#[test]
fn control_arrows_pan_and_cursor_movement_keeps_cursor_in_view() {
    let mut app = test_app_with_size(Size::new(100, 30), Size::new(80, 24));
    app.world_mut()
        .send_message(key_event(Key::Right, KeyboardModifiers::CONTROL));
    app.update_with_delta(Duration::ZERO);

    let state = app.world().resource::<EditorState>().unwrap();
    assert_eq!((state.camera_x, state.camera_y), (1, 0));
    let camera = app
        .world()
        .query::<(&WorldCamera, &Camera)>()
        .iter()
        .next()
        .map(|(_, (_, camera))| camera)
        .unwrap();
    assert_eq!(camera.center, Vec2::new(-1.0, 0.0));
    let info = app
        .world()
        .query::<(&UiElement, &TextSprite)>()
        .iter()
        .find_map(|(_, (element, sprite))| {
            matches!(element, UiElement::FileInfo).then_some(&sprite.text)
        })
        .unwrap();
    assert!(info.contains("Cursor:0,0"));
    assert!(info.contains("Camera:1,0"));

    let state = app.world_mut().resource_mut::<EditorState>().unwrap();
    state.cursor_x = 99;
    state.cursor_y = 29;
    state.ensure_cursor_visible();
    assert_eq!((state.camera_x, state.camera_y), (20, 11));
}

#[test]
fn resize_command_preserves_overlap_and_undoes_dimensions() {
    let mut state = EditorState::new(
        ImageSource::Single(Image {
            size: Size::new(3, 2),
            cells: "ABCDEF".chars().map(Cell::new).collect(),
        }),
        PathBuf::from("test.climage"),
    )
    .unwrap();
    state.cursor_x = 2;
    state.cursor_y = 1;
    state.mode = Mode::Command;
    state.command = "resize 2 3".to_owned();

    assert!(!execute_command(&mut state));
    assert_eq!(state.size(), Size::new(2, 3));
    assert_eq!(
        state.source.cells().unwrap(),
        &[
            Cell::new('A'),
            Cell::new('B'),
            Cell::new('D'),
            Cell::new('E'),
            Cell::transparent(),
            Cell::transparent(),
        ]
    );
    assert_eq!((state.cursor_x, state.cursor_y), (1, 1));

    undo(&mut state);
    assert_eq!(state.size(), Size::new(3, 2));
    assert_eq!(state.cursor_x, 2);
    redo(&mut state);
    assert_eq!(state.size(), Size::new(2, 3));
}

#[test]
fn resizing_an_atlas_preserves_each_frame_and_current_index() {
    let mut state = EditorState::new(
        ImageSource::Atlas(ImageAtlas::new(
            1,
            Size::new(2, 1),
            vec![
                Cell::new('A'),
                Cell::new('B'),
                Cell::new('C'),
                Cell::new('D'),
            ],
        )),
        PathBuf::from("test.climage"),
    )
    .unwrap();
    resize_canvas(&mut state, Size::new(3, 2)).unwrap();

    let ImageSource::Atlas(atlas) = &state.source else {
        panic!("expected atlas");
    };
    assert_eq!(atlas.index, 1);
    assert_eq!(
        atlas.current_cells().unwrap(),
        &[
            Cell::new('C'),
            Cell::new('D'),
            Cell::transparent(),
            Cell::transparent(),
            Cell::transparent(),
            Cell::transparent(),
        ]
    );
}

#[test]
fn format_command_switches_extension_and_saves_binary_or_ron() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "clione-aa-editor-format-{}-{nonce}",
        std::process::id()
    ));
    let ron_path = base.with_extension("climage");
    let binary_path = base.with_extension("bclimg");
    let mut state = EditorState::new(
        ImageSource::Single(Image {
            size: Size::new(1, 1),
            cells: vec![Cell::new('F')],
        }),
        ron_path.clone(),
    )
    .unwrap();

    state.mode = Mode::Command;
    state.command = "format binary".to_owned();
    assert!(!execute_command(&mut state));
    assert_eq!(state.path, binary_path);
    assert!(state.dirty);
    save(&mut state);
    assert_eq!(
        clione_image::load_binary(&binary_path).unwrap().size(),
        Size::new(1, 1)
    );

    state.mode = Mode::Command;
    state.command = "format ron".to_owned();
    assert!(!execute_command(&mut state));
    assert_eq!(state.path, ron_path);
    save(&mut state);
    assert_eq!(
        clione_image::load_ron(&ron_path).unwrap().size(),
        Size::new(1, 1)
    );

    std::fs::remove_file(ron_path).unwrap();
    std::fs::remove_file(binary_path).unwrap();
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
