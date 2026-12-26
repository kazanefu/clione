# clione_collision

2D collision detection for the Clione game engine.

Part of the [Clione](https://github.com/kazanefu/clione) game engine. `clione::DefaultPlugin`
includes this plugin.

Add a `Collider` to every entity that can collide, and read `CollisionEvent` messages:

```rust
use clione_collision::{
    Aabb, Circle, Collider, ColliderShape, CollisionEvent, CollisionPlugin, CollisionSet,
};
use clione_core::{
    App, CorePlugins, ScheduleStage, SystemContext, SystemSet, Transform, Vec2,
};

struct HitSet;
impl SystemSet for HitSet {}

let mut app = App::new();
app.add_plugins(CorePlugins).add_plugins(CollisionPlugin);

// Read the events in the same tick, after they were detected.
app.add_set_dependency(CollisionSet, HitSet).unwrap();
app.add_systems_in_set(
    ScheduleStage::PostUpdate,
    HitSet,
    |context: &mut SystemContext| {
        let mut events = context.message_reader::<CollisionEvent>().unwrap();
        for event in events.read() {
            if let CollisionEvent::Started(pair, _) = event {
                println!("{:?} hit {:?}", pair.a, pair.b);
            }
        }
    },
)
.unwrap();

let world = app.world_mut();
let ball = world.spawn();
world.insert(ball, Collider::new(ColliderShape::Circle(Circle::new(0.5))));
world.insert(ball, Transform::from_translation(Vec2::new(3.0, 0.0)));

let wall = world.spawn();
world.insert(
    wall,
    Collider::new(ColliderShape::Aabb(Aabb::new(
        Vec2::ZERO,
        Vec2::new(10.0, 1.0),
    ))),
);
world.insert(wall, Transform::default());

app.update();
```

The order of the two entities in a pair is arbitrary, so check both. Besides `Started`,
there are `Persisted` and `Ended` events. The `CollisionState` resource lists the current
collisions.

This crate only detects overlaps at the end of a tick. It does not move entities, and fast
objects can pass through others between two ticks.

## Shapes

| Shape | Position | Rotates with the entity |
|---|---|---|
| `Circle` | Centered at the collider origin | Not applicable |
| `Aabb` | Local `min` and `max` corners | No |
| `Rectangle` | Centered at the collider origin | Yes |
| `Cells` | Local coordinates of unit cells | No |

`Aabb` is the cheapest box, so prefer it for boxes that never rotate. A `Rectangle` takes
its full size and an optional rotation that is added to the rotation of the entity:

```rust
use clione_collision::{Collider, ColliderShape, Rectangle};
use clione_core::Vec2;

let sword = Collider::new(ColliderShape::Rectangle(
    Rectangle::new(Vec2::new(6.0, 1.0)).with_rotation(0.5),
))
.with_offset(Vec2::new(3.0, 0.0));
```

The offset of a `Rectangle` also rotates with the entity, so the sword above swings around
the entity position. Offsets of other shapes are not rotated.

`Collider::from_image` creates a `Cells` shape from the non-transparent cells of an image:

```rust
use clione_collision::Collider;
use clione_render::Image;

let collider = Collider::from_image(&Image::from_raw_text(" ^ \n/|\\"));
```

## Rules

- Shapes must share an area to collide. Touching edges do not count, and shapes without an
  area never collide.
- The scale of an entity is ignored.
- `CollisionFilter` restricts collisions with layers. Both colliders must accept a layer of
  the other.
- Invalid shapes, such as a negative radius or non-finite coordinates, are skipped and
  reported as `CollisionError` messages.

`colliders_intersect` tests two shapes directly, without a plugin or entities.

## Performance

A spatial hash finds nearby colliders before the exact shapes are compared. Set its cell
size close to the size of a typical collider; the default is `1.0`:

```rust
use clione_collision::{CollisionPlugin, SpatialHashConfig};
use clione_core::App;

let mut app = App::new();
app.insert_resource(SpatialHashConfig::new(2.0).unwrap());
app.add_plugins(CollisionPlugin);
```

Enable the `parallel` feature to compare the exact shapes on several threads. It only does
so when there are enough candidates, which `ParallelCollisionConfig` controls.

## License

Licensed under either of the [Apache License, Version 2.0] or the [MIT license], at
your option.

[Apache License, Version 2.0]: https://github.com/kazanefu/clione/blob/main/LICENSE-APACHE
[MIT license]: https://github.com/kazanefu/clione/blob/main/LICENSE-MIT
