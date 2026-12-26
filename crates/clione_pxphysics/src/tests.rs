use std::time::Duration;

use clione_core::{App, Color, FixedTime, Size, Vec2, Vec2i};
use clione_render::PixelCanvas;

use crate::{standard::*, *};

fn world(width: u32, height: u32) -> PixelWorld {
    PixelWorld::new(width, height, Materials::standard(), 7)
}

fn at(x: i32, y: i32) -> Vec2i {
    Vec2i::new(x, y)
}

fn run(world: &mut PixelWorld, steps: usize) {
    for _ in 0..steps {
        world.step();
    }
}

fn run_until_rest(world: &mut PixelWorld, limit: usize) {
    for _ in 0..limit {
        if world.is_at_rest() {
            return;
        }
        world.step();
    }
    panic!("the world did not come to rest");
}

#[test]
fn standard_constants_match_the_collection() {
    let materials = Materials::standard();
    let names = [
        (EMPTY, "empty"),
        (BEDROCK, "bedrock"),
        (STONE, "stone"),
        (METAL, "metal"),
        (WOOD, "wood"),
        (COAL, "coal"),
        (ICE, "ice"),
        (SAND, "sand"),
        (GRAVEL, "gravel"),
        (GUNPOWDER, "gunpowder"),
        (WATER, "water"),
        (OIL, "oil"),
        (ACID, "acid"),
        (LAVA, "lava"),
        (STEAM, "steam"),
        (SMOKE, "smoke"),
        (FLAMMABLE_GAS, "flammable gas"),
        (FIRE, "fire"),
    ];
    assert_eq!(materials.iter().count(), names.len());
    for (id, name) in names {
        assert_eq!(materials.find(name), Some(id));
    }
}

#[test]
fn settled_matter_is_conserved_and_sleeps() {
    let mut world = world(70, 64);
    world.fill_rect(at(10, 2), at(20, 9), SAND);
    world.fill_rect(at(30, 10), at(49, 17), WATER);
    run_until_rest(&mut world, 3000);
    assert_eq!(world.count(SAND), 88);
    assert_eq!(world.count(WATER), 160);
    // Nothing hangs in the air.
    for x in 0..70 {
        for y in 0..63 {
            if world.get(at(x, y)) != Some(EMPTY) {
                assert_ne!(world.get(at(x, y + 1)), Some(EMPTY), "({x}, {y})");
            }
        }
    }
    // The water surface beside the sand is almost level.
    let surface = (40..70).map(|x| (0..64).find(|&y| world.get(at(x, y)) == Some(WATER)));
    let depths: Vec<i32> = surface.map(|y| y.unwrap_or(64)).collect();
    // It flows to every lower place within its flow distance.
    for part in depths.windows(14) {
        let difference = part.iter().max().unwrap() - part.iter().min().unwrap();
        assert!(difference <= 1, "{depths:?}");
    }
}

#[test]
fn removing_support_wakes_resting_matter() {
    let mut world = world(40, 40);
    world.fill_rect(at(0, 20), at(39, 20), STONE);
    world.fill_rect(at(10, 15), at(14, 19), SAND);
    run_until_rest(&mut world, 500);
    // Hits the moment when the stored step number of the sand repeats.
    for _ in 0..3 {
        run(&mut world, 85);
    }
    world.fill_rect(at(0, 20), at(39, 20), EMPTY);
    run_until_rest(&mut world, 500);
    assert_eq!(world.count(SAND), 25);
    assert!((0..40).all(|x| (0..30).all(|y| world.get(at(x, y)) == Some(EMPTY))));
}

#[test]
fn pixels_changed_exactly_256_steps_ago_still_fall() {
    for age in 250..260 {
        let mut world = world(1, 40);
        world.set(at(0, 10), STONE);
        world.set(at(0, 9), SAND);
        run(&mut world, age);
        world.set(at(0, 10), EMPTY);
        run_until_rest(&mut world, 200);
        assert_eq!(world.get(at(0, 39)), Some(SAND), "age {age}");
    }
}

#[test]
fn light_liquids_float_and_powder_sinks() {
    let mut world = world(12, 40);
    world.fill_rect(at(0, 20), at(11, 24), WATER);
    world.fill_rect(at(0, 25), at(11, 29), OIL);
    world.fill_rect(at(0, 10), at(11, 10), SAND);
    run(&mut world, 3000);
    assert!((0..12).all(|x| world.get(at(x, 39)) == Some(SAND)));
    assert!((0..12).all(|x| world.get(at(x, 36)) == Some(WATER)));
    assert!((0..12).all(|x| world.get(at(x, 30)) == Some(OIL)));
}

#[test]
fn viscous_liquid_comes_to_rest() {
    let mut world = world(60, 40);
    world.fill_rect(at(5, 5), at(20, 20), LAVA);
    run_until_rest(&mut world, 5000);
    assert_eq!(world.count(LAVA), 256);
}

#[test]
fn reactions_change_both_materials() {
    let mut world = world(20, 20);
    world.fill_rect(at(0, 19), at(19, 19), LAVA);
    world.fill_rect(at(0, 10), at(19, 10), WATER);
    run(&mut world, 200);
    assert!(world.count(STONE) > 5);
}

#[test]
fn fire_consumes_fuel_and_ends() {
    let mut world = world(20, 20);
    world.fill_rect(at(0, 18), at(19, 19), OIL);
    assert!(world.ignite(at(5, 18)));
    assert!(!world.ignite(at(5, 0)));
    run_until_rest(&mut world, 5000);
    assert_eq!(world.count(OIL) + world.count(FIRE) + world.count(SMOKE), 0);
}

#[test]
fn gas_rises_and_steam_condenses() {
    let mut world = world(20, 30);
    world.set(at(10, 29), FLAMMABLE_GAS);
    run_until_rest(&mut world, 500);
    assert!((0..20).any(|x| world.get(at(x, 0)) == Some(FLAMMABLE_GAS)));

    world.fill_rect(at(0, 20), at(19, 24), STEAM);
    run_until_rest(&mut world, 3000);
    assert_eq!(world.count(STEAM), 0);
    assert!(world.count(WATER) > 20);
}

#[test]
fn same_seed_gives_the_same_result() {
    let simulate = || {
        let mut world = world(60, 60);
        world.fill_rect(at(0, 40), at(59, 59), WOOD);
        world.fill_rect(at(5, 5), at(25, 15), OIL);
        world.fill_rect(at(30, 5), at(50, 15), LAVA);
        run(&mut world, 60);
        world.explode(Explosion::new(at(30, 45), 9, 90.0).with_fire(FIRE));
        run(&mut world, 100);
        (0..3600)
            .map(|i| world.color(at(i % 60, i / 60)))
            .collect::<Vec<_>>()
    };
    assert_eq!(simulate(), simulate());
}

#[test]
fn unsupported_fragments_collapse() {
    let mut world = world(60, 60);
    world.fill_rect(at(0, 30), at(59, 30), STONE);
    world.explode(Explosion::new(at(20, 30), 4, 100.0));
    assert_eq!(
        world.get(at(30, 30)),
        Some(STONE),
        "held by the right border"
    );
    world.explode(Explosion::new(at(40, 30), 4, 100.0));
    assert_eq!(world.get(at(30, 30)), Some(GRAVEL));
    assert_eq!(world.get(at(3, 30)), Some(STONE));
    run_until_rest(&mut world, 1000);
    assert_eq!(world.get(at(30, 59)), Some(GRAVEL));
}

#[test]
fn explosions_respect_hardness_and_conserve_liquids() {
    let mut world = world(60, 60);
    world.fill_rect(at(0, 50), at(59, 59), BEDROCK);
    world.fill_rect(at(0, 40), at(59, 49), WATER);
    world.fill_rect(at(0, 38), at(5, 39), METAL);
    world.explode(Explosion::new(at(30, 48), 8, 1000.0));
    assert!(!world.particles().is_empty());
    assert_eq!(world.count(BEDROCK), 600);
    run_until_rest(&mut world, 3000);
    assert_eq!(world.count(WATER), 600);

    let metal = world.count(METAL);
    world.explode(Explosion::new(at(2, 38), 4, 50.0));
    assert_eq!(world.count(METAL), metal);
    // Far outside the world.
    world.explode(Explosion::new(at(i32::MAX, i32::MIN), u32::MAX / 4, 50.0));
}

#[test]
fn particles_land_and_become_matter() {
    let mut world = world(40, 40);
    for x in 0..5 {
        world.spawn_particle(Particle {
            position: Vec2::new(5.0 + x as f32, 5.0),
            velocity: Vec2::new(3.0, -1.0),
            material: SAND,
        });
    }
    world.spawn_particle(Particle {
        position: Vec2::new(5.0, 5.0),
        velocity: Vec2::new(f32::NAN, 0.0),
        material: SAND,
    });
    run_until_rest(&mut world, 500);
    assert!(world.particles().is_empty());
    assert_eq!(world.count(SAND), 6);
}

#[test]
fn raycast_finds_the_first_solid_pixel() {
    let mut world = world(40, 40);
    world.set(at(20, 10), STONE);
    world.set(at(15, 10), WATER);
    let hit = world
        .raycast(Vec2::new(5.5, 10.5), Vec2::new(30.5, 10.5))
        .unwrap();
    assert_eq!((hit.pixel, hit.before), (at(20, 10), at(19, 10)));
    assert!((hit.distance - 14.5).abs() < 0.01);

    let back = world
        .raycast(Vec2::new(30.5, 10.5), Vec2::new(5.5, 10.5))
        .unwrap();
    assert_eq!((back.pixel, back.before), (at(20, 10), at(21, 10)));
    assert_eq!(
        world.raycast(Vec2::new(5.5, 9.5), Vec2::new(30.5, 9.5)),
        None
    );
    assert_eq!(
        world.raycast(Vec2::new(5.5, 9.5), Vec2::new(5.5, 9.5)),
        None
    );
    // The border of the world is solid.
    let border = world.raycast(Vec2::new(5.5, 5.5), Vec2::new(-9.0, 5.5));
    assert_eq!(border.unwrap().pixel, at(-1, 5));
}

#[test]
fn boxes_stop_at_walls_and_climb_steps() {
    let mut world = world(40, 40);
    world.fill_rect(at(0, 30), at(39, 39), STONE);
    world.fill_rect(at(20, 28), at(39, 29), STONE);
    let size = Vec2::new(2.7, 4.3);
    let start = Vec2::new(10.0, 30.0 - size.y);

    let blocked = world.move_box(start, size, Vec2::new(30.0, 0.5), 1);
    assert!(blocked.hit_x && blocked.hit_y);
    assert!((blocked.position.x - (20.0 - size.x)).abs() < 0.01);
    assert!(!world.is_box_blocked(blocked.position, size));

    let climbed = world.move_box(start, size, Vec2::new(12.0, 0.5), 2);
    assert!(!climbed.hit_x && climbed.hit_y);
    assert!((climbed.position.y - (28.0 - size.y)).abs() < 0.01);

    let left = world.move_box(start, size, Vec2::new(-50.0, -100.0), 1);
    assert_eq!(left.position, Vec2::ZERO);
}

#[test]
fn repeated_falling_never_passes_the_floor() {
    let mut world = world(20, 40);
    world.fill_rect(at(0, 33), at(19, 33), STONE);
    let size = Vec2::new(1.9, 3.1);
    let mut position = Vec2::new(3.3, 2.0);
    for step in 0..500 {
        let result = world.move_box(position, size, Vec2::new(0.013, 0.37), 1);
        position = result.position;
        if step == 200 {
            // Sand inside the box must not make it fall through the floor.
            world.set(at(position.x as i32 + 1, position.y as i32 + 1), SAND);
        }
        assert!(position.y + size.y < 33.01, "{position:?}");
    }
    assert!(position.x > 9.0);
}

#[test]
fn canvas_shows_the_world_and_particles() {
    let mut world = world(20, 20);
    world.set(at(5, 6), BEDROCK);
    world.spawn_particle(Particle {
        position: Vec2::new(8.5, 6.5),
        velocity: Vec2::ZERO,
        material: WATER,
    });
    let mut canvas = PixelCanvas::new(Size::new(6, 6));
    world.draw(&mut canvas, at(4, 4));
    assert_eq!(canvas.get(at(1, 2)), Some(world.color(at(5, 6))));
    assert_eq!(canvas.get(at(0, 0)), Some(Color::Transparent));
    assert_eq!(canvas.get(at(4, 2)), Some(Color::rgb(44, 104, 204)));
    world.draw(&mut canvas, at(-100, i32::MAX));
}

#[test]
fn custom_materials_decay() {
    let mut materials = Materials::new();
    let solid = materials.add(Material {
        decay: Some(Decay {
            min_steps: 3,
            max_steps: 3,
            into: MaterialId::EMPTY,
            chance: 1.0,
        }),
        ..Material::solid("foam", 1, Color::rgb(255, 255, 255))
    });
    let mut world = PixelWorld::new(1, 1, materials, 0);
    world.set(at(0, 0), solid);
    run(&mut world, 2);
    assert_eq!(world.count(solid), 1);
    run_until_rest(&mut world, 5);
    assert_eq!(world.count(solid), 0);
}

#[test]
fn plugin_steps_and_draws_worlds() {
    let mut app = App::new();
    app.add_plugins(clione_core::CorePlugins)
        .add_plugins(clione_render::DefaultRenderPlugin {
            output_frame_size: Size::new(10, 5),
        })
        .add_plugins(PixelPhysicsPlugin)
        .insert_resource(FixedTime::new(Duration::from_millis(10)));
    let mut pixels = world(10, 10);
    pixels.set(at(3, 0), SAND);
    let entity = app.world_mut().spawn();
    app.world_mut().insert(entity, pixels);
    app.world_mut().insert(entity, PixelView::default());
    app.world_mut()
        .insert(entity, PixelCanvas::new(Size::new(10, 10)));

    app.update_with_delta(Duration::from_millis(200));
    let canvas = app.world().get::<PixelCanvas>(entity).unwrap();
    assert_ne!(canvas.get(at(3, 9)), Some(Color::Transparent));
    assert_eq!(canvas.get(at(3, 0)), Some(Color::Transparent));

    app.world_mut()
        .get_mut::<PixelWorld>(entity)
        .unwrap()
        .paused = true;
    app.world_mut()
        .get_mut::<PixelWorld>(entity)
        .unwrap()
        .set(at(5, 0), SAND);
    app.update_with_delta(Duration::from_millis(200));
    let pixels = app.world().get::<PixelWorld>(entity).unwrap();
    assert_eq!(pixels.get(at(5, 0)), Some(SAND));
}
