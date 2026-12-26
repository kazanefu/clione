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

## Crates

| Crate | Purpose |
|---|---|
| [`clione`](crates/clione) | The engine in one crate; start here |
| [`clione_core`](crates/clione_core) | App, ECS, schedule, time, math, and transforms |
| [`clione_input`](crates/clione_input) | Keyboard, mouse, and text input state |
| [`clione_render`](crates/clione_render) | Cameras, sprites, and images |
| [`clione_terminal`](crates/clione_terminal) | Terminal input and output |
| [`clione_collision`](crates/clione_collision) | Collision detection |
| [`clione_image`](crates/clione_image) | Loading and saving images |
| [`clione_audio`](crates/clione_audio) | Audio playback; not included in `clione` |
| [`clione_pxphysics`](crates/clione_pxphysics) | Falling-sand pixel physics; not included in `clione` |
| [`clione_aa_editor`](tools/clione_aa_editor) | Terminal editor for image files |

The [usage guide](docs/usage-guide.md) (in Japanese) explains the ECS in more detail.

## Examples

| Command | Shows |
|---|---|
| `cargo run -p sandbox` | An invaders game with collision detection |
| `cargo run -p sandbox --features parallel` | The same game with parallel collision checks |
| `cargo run -p sandbox_audio` | Music and sound effects |
| `cargo run --release -p sandbox_pxphysics` | Pixel physics, mouse input, and pixel graphics |
| `cargo run --release -p rendering_fps_test` | Rendering speed of a 2560x1440 frame |
| `cargo run -p sandbox_from_published` | The invaders game built with the published crate |

## Development

```sh
cargo test --workspace
```

Building the audio crate on Linux requires the ALSA development files, such as
`libasound2-dev` on Debian and Ubuntu.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: LICENSE-APACHE
[MIT license]: LICENSE-MIT
