# Clione Engine

Clione is a game engine for games that run in the terminal. It is written in Rust and
based on an ECS (Entity Component System).

![A game rendered in the terminal](https://raw.githubusercontent.com/kazanefu/clione/main/docs/images/rendering_image.png)

## Features

- **Data-driven**: game state lives in entities, components, and resources, and
  systems process it.
- **Modular**: every feature is a plugin that can be added, replaced, or left out.
- **Character-based rendering**: image, text, and cell sprites with layers and
  priorities, and multiple cameras. Japanese and other wide characters are supported.
- **Pixel graphics**: canvases with two pixels in each cell.
- **Fast terminal output**: only cells that changed are written, on a separate thread, so
  a slow terminal does not slow down the game.
- **Input**: keyboard and mouse state, text input, and pasted text.
- **Collision detection**: circles, boxes, rotating rectangles, and image-shaped
  colliders.
- **Pixel physics**: falling sand, liquids, fire, and explosions through the separate
  `clione_pxphysics` crate.
- **Audio**: music and sound effects through the separate `clione_audio` crate.
- **Image files**: a text format, a compact binary format, and a terminal editor.
- **Cross-platform**: Windows, Linux, macOS, and Android (Linux environment).

## Getting started

Clione requires Rust 1.88 or later.

```sh
cargo add clione
```

This program shows an `@` that moves with the arrow keys and quits with Q or Ctrl-C:

```rust,no_run
use clione::{clione_render::Camera, prelude::*};

const VIEW_SIZE: Size = Size::new(80, 24);

struct Player;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: VIEW_SIZE,
    })
    .add_systems(ScheduleStage::Startup, setup)
    .add_systems(ScheduleStage::Update, move_player)
    .add_systems(ScheduleStage::Update, quit);
    app.run();
}

fn setup(context: &mut SystemContext) {
    let camera = context.spawn();
    let player = context.spawn();
    let mut sprite = TextSprite::new("@");
    sprite.update_cells_cache();

    let commands = context.commands();
    commands.insert(
        camera,
        Camera {
            target_rect: Rect::new(Vec2i::new(0, 0), VIEW_SIZE),
            ..Default::default()
        },
    );
    commands.insert(camera, Transform::default());

    commands.insert(player, Player);
    commands.insert(player, sprite);
    commands.insert(player, Transform::from_translation(Vec2::new(40.0, 12.0)));
}

fn move_player(context: &mut SystemContext) {
    let input = context.resource::<KeyboardInput>().unwrap();
    let mut direction = Vec2::ZERO;
    for (key, step) in [
        (Key::Left, -Vec2::X),
        (Key::Right, Vec2::X),
        (Key::Up, -Vec2::Y),
        (Key::Down, Vec2::Y),
    ] {
        if input.just_pressed(key) {
            direction += step;
        }
    }

    let mut players = context.query_mut::<(&mut Transform, With<Player>)>();
    for (_entity, (transform, _)) in players.iter_mut() {
        transform.translate(direction);
    }
}

fn quit(context: &mut SystemContext) {
    let input = context.resource::<KeyboardInput>().unwrap();
    if input.quit_requested() || input.just_pressed(Key::Char('q')) {
        context.resource_mut::<AppExit>().unwrap().request();
    }
}
```

An application must handle Ctrl-C itself, as in `quit` above, because the terminal
delivers it as a key while the game is running.

## Input and screen settings for games

`DefaultPlugin` runs at up to 60 ticks per second and uses a frame of fixed size. These
settings enable the mouse, ignore letter case and key repeat, and fill the terminal:

```rust,no_run
use clione::{prelude::*, terminal_size};

let mut app = App::new();
app.add_plugins(DefaultPlugin {
    output_frame_size: terminal_size().unwrap_or(Size::new(80, 24)),
})
.add_plugins(FrameResizePlugin::default()) // Follows later size changes.
.insert_resource(InputSettings::game())
.insert_resource(FrameRateLimit::fps(120.0));
```

Read the mouse with the `MouseInput` resource.

## Adding features with plugins

A plugin groups the systems and resources of one feature:

```rust
use clione::prelude::*;

struct Score(u32);

struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Score(0));
        app.add_systems(ScheduleStage::Update, |context: &mut SystemContext| {
            context.resource_mut::<Score>().unwrap().0 += 1;
        });
    }
}

let mut app = App::new();
app.add_plugins(ScorePlugin);
app.update();
assert_eq!(app.world().resource::<Score>().unwrap().0, 1);
```

`DefaultPlugin` itself only adds the plugins of the engine crates. Add them
individually to replace a part, for example to render with your own output.

## Collision detection

`DefaultPlugin` includes collision detection. Its types are available through
`clione::clione_collision`; see the
[`clione_collision` documentation](https://docs.rs/clione_collision).

The checks run on a single thread by default. Enable the `parallel` feature to
distribute them:

```toml
[dependencies]
clione = { version = "0.2", features = ["parallel"] }
```

## Related crates

- [`clione_audio`](https://crates.io/crates/clione_audio) plays music and sound
  effects. Add its `AudioPlugin` next to `DefaultPlugin`.
- [`clione_pxphysics`](https://crates.io/crates/clione_pxphysics) simulates worlds made of
  sand, liquids, gases, and fire. Add its `PixelPhysicsPlugin` next to `DefaultPlugin`.
- [`clione_aa_editor`](https://crates.io/crates/clione_aa_editor) is a terminal editor
  for the images loaded with `load_ron` and `clione::clione_image::load_binary`.

More examples are in the [repository](https://github.com/kazanefu/clione/tree/main/examples).

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
