use std::time::Duration;

use crate::*;
use clione_core::*;

#[test]
fn sprite_from_image() {
    let image = Image::from_raw_text(
        r#"test
image"#,
    );
    let sprite = Sprite::from_image(Handle::<ImageSource> {
        asset: std::sync::Arc::new(ImageSource::Single(image.clone())),
    });
    assert_eq!(sprite.image.asset.size().width, 5);
    for (a, b) in sprite
        .image
        .asset
        .cells()
        .unwrap()
        .iter()
        .zip("test\nimage".chars())
    {
        assert_eq!(a.glyph, if b == '\n' { None } else { Some(b) });
    }
}

#[test]
fn image_atlas_from_images_sets_size_and_wraps_indices() {
    let images = [
        Image {
            size: Size::new(1, 1),
            cells: vec![Cell::new('A')],
        },
        Image {
            size: Size::new(1, 1),
            cells: vec![Cell::new('B')],
        },
    ];
    let mut atlas = ImageAtlas::from_images(0, &images);

    assert_eq!(atlas.size, Size::new(1, 1));
    assert_eq!(atlas.current_cells(), Some(&[Cell::new('A')][..]));
    atlas.step_index();
    assert_eq!(atlas.current_cells(), Some(&[Cell::new('B')][..]));
    atlas.step_index();
    assert_eq!(atlas.current_cells(), Some(&[Cell::new('A')][..]));
    atlas.back_index();
    assert_eq!(atlas.current_cells(), Some(&[Cell::new('B')][..]));

    let mut empty = ImageAtlas::from_images(0, &[]);
    empty.step_index();
    empty.back_index();
    assert_eq!(empty.current_cells(), None);
}

#[test]
fn text_sprite_size_matches_its_cell_count() {
    let mut sprite = TextSprite::new("界");
    sprite.update_cells_cache();

    assert_eq!(sprite.size(), Size::new(2, 1));
    assert_eq!(sprite.cells().unwrap().len(), 2);
}

#[test]
fn default_render_plugin_has_assets_for_images() {
    let mut app = App::new();
    app.add_plugins(DefaultRenderPlugin {
        output_frame_size: Size {
            width: 80,
            height: 24,
        },
    });
    app.add_systems(ScheduleStage::Startup, |ctx: &mut SystemContext| {
        let Some(assets) = ctx.resource_mut::<Assets<&'static str, ImageSource>>() else {
            panic!("Assets resource not found");
        };
        assets.insert(
            "test_image",
            ImageSource::Single(Image::from_raw_text(
                r#"test
image"#,
            )),
        )
    })
    .add_systems(ScheduleStage::Update, |ctx: &mut SystemContext| {
        let image_handle = ctx
            .resource::<Assets<&'static str, ImageSource>>()
            .unwrap()
            .get(&"test_image");
        assert!(image_handle.is_some(), "Image handle not found");
        assert_eq!(image_handle.as_ref().unwrap().asset.size().width, 5);
        let sprite = Sprite::from_image(image_handle.unwrap().clone());
        for (a, b) in sprite
            .image
            .asset
            .cells()
            .unwrap()
            .iter()
            .zip("test\nimage".chars())
        {
            assert_eq!(a.glyph, if b == '\n' { None } else { Some(b) });
        }
    });
    app.update_with_delta(Duration::ZERO);
}

#[test]
fn write_to_output_frame() {
    let mut app = App::new();
    app.add_plugins(CorePlugins)
        .add_plugins(DefaultRenderPlugin {
            output_frame_size: Size {
                width: 10,
                height: 3,
            },
        });
    app.add_systems(ScheduleStage::Startup, |ctx: &mut SystemContext| {
        let Some(assets) = ctx.resource_mut::<Assets<&'static str, ImageSource>>() else {
            panic!("Assets resource not found");
        };
        assets.insert(
            "test_image",
            ImageSource::Single(Image::from_raw_text(
                r#"test
image"#,
            )),
        );
        let image_handle = assets.get(&"test_image").unwrap().clone();
        let sprite = Sprite::from_image(image_handle);
        let sprite_entity = ctx.spawn();
        ctx.commands().insert(sprite_entity, sprite);
        ctx.commands().insert(
            sprite_entity,
            Transform::from_translation(Vec2::new(0.0, 0.0)),
        );
        let camera_entity = ctx.spawn();
        ctx.commands().insert(
            camera_entity,
            Camera {
                order: 0,
                is_active: true,
                target_rect: Rect {
                    min: Vec2i::new(0, 0),
                    size: Size {
                        width: 10,
                        height: 3,
                    },
                },
                ..Default::default()
            },
        );
        ctx.commands().insert(
            camera_entity,
            Transform::from_translation(Vec2::new(0.0, 0.0)),
        );
    });
    app.update_with_delta(Duration::ZERO);
    let output_frame = app.world().resource::<OutputFrame>().unwrap();
    let expected_output = r#"test
image"#;
    let mut actual_output = String::new();
    for y in 0..output_frame.frame.size().height {
        for x in 0..output_frame.frame.size().width {
            let point = Vec2i::new(x as i32, y as i32);
            let cell = output_frame.frame.get(point);
            let Some(c) = cell.and_then(|c| c.glyph) else {
                continue;
            };
            actual_output.push(c);
        }
        actual_output.push('\n');
    }
    assert_eq!(actual_output.trim(), expected_output.trim());

    let camera = app
        .world()
        .query::<&Camera>()
        .iter()
        .next()
        .map(|(entity, _)| entity)
        .unwrap();
    app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = false;
    app.update_with_delta(Duration::ZERO);
    assert!(
        app.world()
            .resource::<OutputFrame>()
            .unwrap()
            .frame
            .cells()
            .iter()
            .all(|cell| cell.glyph.is_none())
    );
}

#[test]
fn output_frame_preserves_lower_glyph_for_glyph_transparency() {
    let mut output = OutputFrame::new(Size::new(1, 1));
    output.set(Vec2i::new(0, 0), Cell::new('A'), 0, 0);
    output.set(
        Vec2i::new(0, 0),
        Cell::transparent().foreground(Color::Rgb { r: 1, g: 2, b: 3 }),
        1,
        0,
    );

    let cell = output.frame.get(Vec2i::new(0, 0)).unwrap();
    assert_eq!(cell.glyph, Some('A'));
    assert_eq!(cell.foreground, Color::Rgb { r: 1, g: 2, b: 3 });
}

#[test]
fn raw_text_can_exceed_65535_cells() {
    let text = vec!["a".repeat(300); 300].join("\n");
    let image = Image::from_raw_text(&text);
    assert_eq!(image.size, Size::new(300, 300));
    assert_eq!(image.cells.len(), 90_000);
}

fn app_with_camera(size: Size) -> App {
    let mut app = App::new();
    app.add_plugins(CorePlugins)
        .add_plugins(DefaultRenderPlugin {
            output_frame_size: size,
        })
        .add_plugins(FrameResizePlugin {
            max_size: Size::new(50, 50),
        });
    let camera = app.world_mut().spawn();
    app.world_mut().insert(
        camera,
        Camera {
            target_rect: Rect::new(Vec2i::new(0, 0), size),
            ..Default::default()
        },
    );
    app.world_mut().insert(camera, Transform::default());
    app
}

fn output(app: &App) -> &Frame {
    &app.world().resource::<OutputFrame>().unwrap().frame
}

#[test]
fn wide_text_occupies_two_cells_per_character() {
    let mut app = app_with_camera(Size::new(6, 1));
    let entity = app.world_mut().spawn();
    let mut text = TextSprite::new("水a");
    text.update_cells_cache();
    app.world_mut().insert(entity, text);
    app.world_mut().insert(entity, Transform::default());
    app.update();
    let glyphs: Vec<_> = output(&app).cells().iter().map(|cell| cell.glyph).collect();
    assert_eq!(
        glyphs[..4],
        [Some('水'), Some(Cell::WIDE_TAIL), Some('a'), None]
    );

    let image = Image::from_raw_text("水\nabc");
    assert_eq!(image.size, Size::new(3, 2));
    assert_eq!(image.cells[1].glyph, Some(Cell::WIDE_TAIL));
    assert_eq!(image.cells.len(), 6);
}

#[test]
fn pixel_canvas_is_drawn_through_the_camera() {
    let mut app = app_with_camera(Size::new(4, 4));
    let color = Color::rgb(1, 2, 3);
    let mut canvas = PixelCanvas::new(Size::new(2, 4));
    canvas.set(Vec2i::new(1, 3), color);
    let entity = app.world_mut().spawn();
    app.world_mut().insert(entity, canvas);
    app.world_mut()
        .insert(entity, Transform::from_translation(Vec2::new(1.0, 1.0)));
    app.update();
    let cell = output(&app).get(Vec2i::new(2, 2)).unwrap();
    assert_eq!((cell.glyph, cell.foreground), (Some('▄'), color));
}

#[test]
fn frame_and_full_size_cameras_follow_the_terminal() {
    let mut app = app_with_camera(Size::new(4, 4));
    let small = app.world_mut().spawn();
    let small_rect = Rect::new(Vec2i::new(0, 0), Size::new(2, 2));
    app.world_mut().insert(
        small,
        Camera {
            target_rect: small_rect,
            ..Default::default()
        },
    );
    app.world_mut()
        .send_message(InputEvent::Resize(Size::new(20, 90)));
    app.update();

    assert_eq!(output(&app).size(), Size::new(20, 50));
    assert_eq!(output(&app).cells().len(), 1000);
    let mut sizes: Vec<_> = app
        .world()
        .query::<&Camera>()
        .iter()
        .map(|(_, camera)| camera.target_rect.size.width)
        .collect();
    sizes.sort();
    assert_eq!(sizes, [2, 20]);
}
