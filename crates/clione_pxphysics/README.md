# clione_pxphysics

Falling-sand pixel physics for the Clione game engine: every pixel of the world is a
material that falls, flows, rises, burns, or reacts with its neighbors.

Part of the [Clione](https://github.com/kazanefu/clione) game engine.
`PixelPhysicsPlugin` is not part of `clione::DefaultPlugin`; add it next to it.

```rust
use clione_core::{App, CorePlugins, Rect, Size, Transform, Vec2i};
use clione_pxphysics::{Materials, PixelPhysicsPlugin, PixelView, PixelWorld, standard::*};
use clione_render::{Camera, DefaultRenderPlugin, PixelCanvas};

let view = Size::new(80, 24);
let mut app = App::new();
app.add_plugins(CorePlugins)
    .add_plugins(DefaultRenderPlugin { output_frame_size: view })
    .add_plugins(PixelPhysicsPlugin);

let mut pixels = PixelWorld::new(200, 100, Materials::standard(), 42);
pixels.fill_rect(Vec2i::new(0, 40), Vec2i::new(199, 99), STONE);
pixels.fill_circle(Vec2i::new(30, 10), 6, SAND);
pixels.fill_circle(Vec2i::new(50, 10), 6, WATER);

let world = app.world_mut();
let entity = world.spawn();
world.insert(entity, pixels);
world.insert(entity, PixelView(Vec2i::new(0, 0))); // Change it to scroll.
world.insert(entity, PixelCanvas::new(Size::new(80, 48))); // Two pixels per cell.
world.insert(entity, Transform::default());

let camera = world.spawn();
world.insert(camera, Camera { target_rect: Rect::new(Vec2i::new(0, 0), view), ..Default::default() });
world.insert(camera, Transform::default());

app.update();
```

`cargo run --release -p sandbox_pxphysics` in the repository starts an interactive demo.

## Materials

`Materials::standard()` contains the materials in the `standard` module: bedrock, stone,
metal, wood, coal, ice, sand, gravel, gunpowder, water, oil, acid, lava, steam, smoke,
flammable gas, and fire. Add your own, or start with `Materials::new()`:

```rust
use clione_core::Color;
use clione_pxphysics::{Material, MaterialId, Materials, Reaction, standard::WATER};

let mut materials = Materials::standard();
let salt = materials.add(Material::powder("salt", 170, Color::rgb(235, 235, 240)));
// Water dissolves salt.
materials.add_reaction(
    WATER,
    salt,
    Reaction::new(0.05).neighbor_becomes(MaterialId::EMPTY),
);
```

Materials can burn (`Flammability`), change with time (`Decay`), and react with others
(`Reaction`). The materials of a world cannot be changed after its creation.

## Interaction

| Method of `PixelWorld` | Purpose |
|---|---|
| `get`, `set`, `fill_rect`, `fill_circle` | Read and change pixels |
| `ignite` | Set a pixel on fire |
| `explode` | Destroy terrain and throw matter away |
| `collapse_fragments` | Let terrain fall that lost its support |
| `spawn_particle` | Throw a pixel, which becomes matter where it lands |
| `move_box` | Move a character that collides with terrain and climbs steps |
| `raycast` | Find what a projectile or a line of sight hits |

## Drawing

Draw characters and effects into the same `PixelCanvas`, because a terminal cell can only
show two colors. Add the system to a set that runs after `PixelDrawSet` and before
`RenderSpritesSet`. Empty pixels are transparent.

## Performance

Only pixels that recently changed, and their neighbors, are simulated. Matter at rest
costs nothing, but fire and gases that decay stay active.

A world advances by one step per `FixedUpdate`. Call `FixedTime::set_max_steps` so that a
slow computer slows down the simulation instead of blocking the game, and build with
optimizations. In your game's `Cargo.toml`:

```toml
[profile.dev.package.clione_pxphysics]
opt-level = 3
```

A world does not use the plugin's clock when you call `PixelWorld::step` yourself.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
