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
}
