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
    for (a, b) in sprite.image.asset.cells().iter().zip("test\nimage".chars()) {
        assert_eq!(a.glyph, if b == '\n' { None } else { Some(b) });
    }
}

#[test]
fn default_render_plugin_has_assets_for_images() {
    let mut app = App::new();
    app.add_plugins(DefaultRenderPlugin);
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
        for (a, b) in sprite.image.asset.cells().iter().zip("test\nimage".chars()) {
            assert_eq!(a.glyph, if b == '\n' { None } else { Some(b) });
        }
    });
    app.update_with_delta(Duration::ZERO);
}
