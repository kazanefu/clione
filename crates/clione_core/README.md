# clione_core

The dependency-free core of the Clione game engine: application loop, ECS, schedule,
messages, time, math, and transforms.

Part of the [Clione](https://github.com/kazanefu/clione) game engine. Games usually
depend on the `clione` crate, which re-exports this one.

```rust
use clione_core::{App, ScheduleStage, SystemContext};

struct Position(i32);
struct Velocity(i32);

let mut app = App::new();
let entity = app.world_mut().spawn();
app.world_mut().insert(entity, Position(0));
app.world_mut().insert(entity, Velocity(2));

app.add_systems(ScheduleStage::Update, |context: &mut SystemContext| {
    let mut query = context.query_mut::<(&mut Position, &Velocity)>();
    for (_entity, (position, velocity)) in query.iter_mut() {
        position.0 += velocity.0;
    }
});

app.update(); // Runs a single tick. `app.run()` loops until an exit is requested.
assert_eq!(app.world().get::<Position>(entity).unwrap().0, 2);
```

## Concepts

- **Entity**: a handle to an object in the `World`.
- **Component**: any `Send + Sync + 'static` value attached to an entity.
- **Resource**: a value that exists once per type, such as `Time`.
- **System**: a function that takes `&mut SystemContext` or `&mut World`.
- **Commands**: changes such as spawning and despawning that are applied after the
  current system.
- **Messages**: queues for communication between systems. A message can be read until
  the end of the tick after the one in which it was written.
- **State**: a value whose changes run `OnExit` and `OnEnter` systems.
- **Plugin**: a reusable unit of application setup.

## Stages

| Stage | Purpose |
|---|---|
| `Startup` | Runs once, before the first tick |
| `FixedUpdate` | Runs with a constant timestep, zero or more times per tick |
| `PreInput`, `Input` | Collect and process input |
| `PreUpdate` | Propagates transforms |
| `Update` | Game logic |
| `PostUpdate` | Collision detection and audio |
| `RenderPrepare`, `Render` | Draw and display the frame |

Systems in a stage run in registration order. Use `add_dependency` or system sets to
define the order explicitly:

```rust
use clione_core::{App, ScheduleStage, SystemSet, World};

struct MovementSet;
struct ScoreSet;
impl SystemSet for MovementSet {}
impl SystemSet for ScoreSet {}

let mut app = App::new();
app.add_set_dependency(MovementSet, ScoreSet).unwrap();
app.add_systems_in_set(ScheduleStage::Update, ScoreSet, |_: &mut World| {})
    .unwrap();
app.add_systems_in_set(ScheduleStage::Update, MovementSet, |_: &mut World| {})
    .unwrap();
```

## Conventions

One world unit is one terminal cell. X points right and Y points down, so positive
rotations are clockwise on the screen.

The crate never accesses the terminal. It only defines types such as `Frame`, `Cell`,
and `InputEvent` that the other engine crates share.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
