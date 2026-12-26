# clione_render

Character-based rendering for the Clione game engine: cameras, sprites, and images.

Part of the [Clione](https://github.com/kazanefu/clione) game engine. `clione::DefaultPlugin`
includes this plugin.

`DefaultRenderPlugin` draws all sprites that an active camera can see into the
`OutputFrame` resource:

```rust
use clione_core::{
    App, Assets, CorePlugins, OutputFrame, Rect, Size, Transform, Vec2, Vec2i,
};
use clione_render::{Camera, DefaultRenderPlugin, Image, ImageSource, Sprite};

let view = Size::new(80, 24);
let mut app = App::new();
app.add_plugins(CorePlugins) // Provides the global transforms.
    .add_plugins(DefaultRenderPlugin {
        output_frame_size: view,
    });

let world = app.world_mut();
let images = world
    .resource_mut::<Assets<&'static str, ImageSource>>()
    .unwrap();
images.insert("ship", ImageSource::Single(Image::from_raw_text("/^\\")));
let ship_image = images.get(&"ship").unwrap();

let camera = world.spawn();
world.insert(
    camera,
    Camera {
        target_rect: Rect::new(Vec2i::new(0, 0), view),
        ..Default::default()
    },
);
world.insert(camera, Transform::default());

let ship = world.spawn();
world.insert(ship, Sprite::from_image(ship_image));
world.insert(ship, Transform::from_translation(Vec2::new(10.0, 5.0)));

app.update();
let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
assert_eq!(frame.get(Vec2i::new(11, 5)).unwrap().glyph, Some('^'));
```

This crate does not write to the terminal. Add `TerminalRenderPlugin` from
`clione_terminal` to display the frame.

## Sprites

| Component | Shows |
|---|---|
| `Sprite` | A shared `Image`, or one image of an `ImageAtlas` |
| `TextSprite` | A single line of text |
| `CellsSprite` | Its own cells |
| `PixelCanvas` | Pixels, two in each cell |

- Call `TextSprite::update_cells_cache` after creating the sprite and after every change
  to its text or colors. Otherwise the change is not visible.
- `center` is the offset from the top-left corner of the sprite to the position of its
  entity.
- The rotation and scale of an entity do not change its sprite.
- Characters that are two columns wide, such as Japanese and most emoji, take two cells.
  In your own cells, put `Cell::WIDE_TAIL` into the second one.

Implement `RenderableSprite` and register `render_sprite::<T>` in `RenderSpritesSet` to
draw your own component types.

## Pixels

`PixelCanvas` draws pictures with twice the vertical resolution by using half block
characters. Its size is given in pixels:

```rust
use clione_core::{Color, Size, Vec2i};
use clione_render::PixelCanvas;

let mut canvas = PixelCanvas::new(Size::new(80, 48)); // Covers 80x24 cells.
canvas.fill(Color::rgb(10, 12, 20));
canvas.fill_rect(Vec2i::new(4, 4), Size::new(6, 6), Color::rgb(240, 180, 60));
```

Draw overlapping pictures into the same canvas, because a cell can only show two colors.

## Frame size

`DefaultRenderPlugin` sets a fixed size. Add `FrameResizePlugin` to make the frame, and
the cameras that fill it, follow the size of the terminal.

## Drawing order

A camera shows the sprites whose `layer` it includes. Cameras with a higher `order` draw
over others, and within a camera sprites with a higher `priority` do. Glyph, foreground,
and background are composited separately, so transparent parts show what lies below.

Transforms are propagated before `Update`, so a movement during `Update` becomes visible
in the next tick.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
