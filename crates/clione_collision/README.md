# clione_collision

A 2D collision detection crate for Clione. Add `CollisionPlugin` to an
application to detect overlaps after the update stage and publish
`CollisionEvent` messages:

```rust,no_run
use clione_collision::{
    Circle, Collider, ColliderShape, CollisionPlugin, SpatialHashConfig,
};
use clione_core::{App, Vec2};
use clione_render::Image;

let mut app = App::new();
app.add_plugins(CollisionPlugin);

let entity = app.world_mut().spawn();
app.world_mut().insert(
    entity,
    Collider::new(ColliderShape::Circle(Circle::new(0.5)))
        .with_offset(Vec2::new(0.25, 0.0)),
);

app.world_mut()
    .resource_mut::<SpatialHashConfig>()
    .unwrap()
    .set_cell_size(2.0)
    .unwrap();

let image = Image::from_raw_text(" X \nXXX");
let cells = clione_collision::Cells::from_image(&image);
```

`ColliderShape` supports circles, axis-aligned rectangles, and collections of
unit cells. Collider positions use `GlobalTransform` when available, falling
back to `Transform` and then the origin. Rotation and scale are not applied to
collider shapes. Overlap requires positive area, so touching boundaries do not
count. Collision layers use mutual filtering: both colliders must accept the
other's membership layers.

The plugin uses a unit-sized spatial hash for broad-phase candidate generation
by default. Change it through the inserted `SpatialHashConfig` resource; its
cell size must be positive and finite. `Cells::from_image` and `From<Image>`
create unit-cell colliders from non-transparent image cells.

The broad phase reuses its internal buffers between updates. `CollisionSet` is exposed for
ordering game systems relative to collision detection. Events report
`Started`, `Persisted`, and `Ended` transitions, including a representative
world-space point at the midpoint of the collider AABB centers.

Invalid circle radii, inverted rectangle bounds, and non-finite world bounds are
reported as `CollisionError` messages; zero-area and empty shapes are valid but
do not collide.

Enable the `parallel` Cargo feature to run narrow-phase candidate checks with
Rayon; broad-phase construction remains single-threaded. Continuous collision
detection and physics response are not included.
