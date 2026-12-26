use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Debug, PartialEq)]
struct Position(i32);

#[derive(Debug, PartialEq)]
struct Name(&'static str);

struct Marker;

struct InputSet;
struct GameplaySet;
struct RenderSet;

impl SystemSet for InputSet {}
impl SystemSet for GameplaySet {}
impl SystemSet for RenderSet {}

#[derive(Clone, PartialEq)]
enum Screen {
    Menu,
    Game,
}

#[derive(Clone, PartialEq)]
enum Overlay {
    Hidden,
}

#[test]
fn stores_and_queries_components() {
    let mut world = World::new();
    let entity = world.spawn();

    assert!(world.insert(entity, Position(3)));
    assert_eq!(world.get::<Position>(entity), Some(&Position(3)));
    assert_eq!(world.entities_with::<Position>(), vec![entity]);
    assert_eq!(world.remove::<Position>(entity), Some(Position(3)));
    assert!(world.get::<Position>(entity).is_none());
}

#[test]
fn added_and_changed_filters_track_entities() {
    let mut world = World::new();
    let first = world.spawn();
    let second = world.spawn();
    world.insert(first, Position(1));
    world.insert(second, Position(2));

    let added: Vec<_> = world
        .query::<(&Position, Added<Position>)>()
        .iter()
        .map(|(entity, (position, _))| (entity, position.0))
        .collect();
    assert_eq!(added, vec![(first, 1), (second, 2)]);

    world.clear_component_changes();
    assert!(world.query::<(&Position, Added<Position>)>().is_empty());
    assert!(world.query::<(&Position, Changed<Position>)>().is_empty());

    *world.get_mut::<Position>(first).unwrap() = Position(3);
    let changed: Vec<_> = world
        .query::<(&Position, Changed<Position>)>()
        .iter()
        .map(|(entity, (position, _))| (entity, position.0))
        .collect();
    assert_eq!(changed, vec![(first, 3)]);
}

#[test]
fn despawn_invalidates_old_entity_handles() {
    let mut world = World::new();
    let old_entity = world.spawn();
    world.insert(old_entity, Name("old"));

    assert!(world.despawn(old_entity));
    assert!(!world.is_alive(old_entity));
    assert!(!world.insert(old_entity, Name("invalid")));

    let new_entity = world.spawn();
    assert_ne!(old_entity, new_entity);
    assert!(world.is_alive(new_entity));
}

#[test]
fn commands_apply_structural_changes_after_systems() {
    let mut world = World::new();
    let entity = world.spawn();
    let mut commands = Commands::new();
    commands.insert(entity, Position(8));

    assert!(world.get::<Position>(entity).is_none());
    commands.apply(&mut world);
    assert_eq!(world.get::<Position>(entity), Some(&Position(8)));
}

#[test]
fn schedule_runs_systems_in_registration_order_per_stage() {
    let mut world = World::new();
    world.insert_resource(Vec::<u8>::new());
    let mut schedule = Schedule::new();
    schedule
        .add_system(ScheduleStage::Update, |world: &mut World| {
            world.resource_mut::<Vec<u8>>().unwrap().push(1);
        })
        .unwrap();
    schedule
        .add_system(ScheduleStage::Update, |world: &mut World| {
            world.resource_mut::<Vec<u8>>().unwrap().push(2);
        })
        .unwrap();

    schedule.run(&mut world);

    assert_eq!(world.resource::<Vec<u8>>().unwrap(), &vec![1, 2]);
}

#[test]
fn events_are_consumable() {
    let mut world = World::new();
    world.add_events::<u8>();
    world.add_event(1u8);
    world.add_event(2u8);

    assert_eq!(
        world
            .events_mut::<u8>()
            .unwrap()
            .drain()
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert!(world.events::<u8>().unwrap().iter().next().is_none());
}

#[test]
fn query2_matches_the_archetype_intersection() {
    let mut world = World::new();
    let matching = world.spawn();
    let only_position = world.spawn();
    world.insert(matching, Position(1));
    world.insert(matching, Name("matching"));
    world.insert(only_position, Position(2));

    let query = world.query2::<Position, Name>();
    let result: Vec<_> = query
        .iter()
        .map(|(entity, (position, name))| (entity, position.0, name.0))
        .collect();

    assert_eq!(result, vec![(matching, 1, "matching")]);
}

#[test]
fn queries_support_three_components_and_mutable_access() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert(entity, Position(1));
    world.insert(entity, Name("player"));
    world.insert(entity, Marker);

    let query = world.query::<(&Position, &Name, &Marker)>();
    assert_eq!(
        query
            .iter()
            .map(|(_, (position, name, _))| (position.0, name.0))
            .collect::<Vec<_>>(),
        vec![(1, "player")]
    );
    drop(query);

    let mut query = world.query_mut::<(&mut Position, &Name)>();
    for (_, (position, name)) in query.iter_mut() {
        position.0 += 2;
        assert_eq!(name.0, "player");
    }
    assert_eq!(world.get::<Position>(entity), Some(&Position(3)));
}

#[test]
fn dependencies_override_registration_order() {
    let mut world = World::new();
    world.insert_resource(Vec::<u8>::new());
    let mut schedule = Schedule::new();
    let second = schedule.add_system(ScheduleStage::Update, |world: &mut World| {
        world.resource_mut::<Vec<u8>>().unwrap().push(2);
    });
    let first = schedule.add_system(ScheduleStage::Update, |world: &mut World| {
        world.resource_mut::<Vec<u8>>().unwrap().push(1);
    });
    schedule
        .add_dependency(first.unwrap(), second.unwrap())
        .unwrap();

    schedule.run(&mut world);

    assert_eq!(world.resource::<Vec<u8>>().unwrap(), &vec![1, 2]);
}

#[test]
fn system_set_dependencies_order_members_without_becoming_execution_containers() {
    let mut world = World::new();
    world.insert_resource(Vec::<u8>::new());
    let mut schedule = Schedule::new();

    schedule.add_set_dependency(InputSet, GameplaySet).unwrap();
    schedule
        .add_systems_in_set(ScheduleStage::Update, GameplaySet, |world: &mut World| {
            world.resource_mut::<Vec<u8>>().unwrap().push(3);
        })
        .unwrap();
    schedule
        .add_systems_in_set(ScheduleStage::Update, InputSet, |world: &mut World| {
            world.resource_mut::<Vec<u8>>().unwrap().push(1);
        })
        .unwrap();
    schedule
        .add_systems_in_set(ScheduleStage::Update, InputSet, |world: &mut World| {
            world.resource_mut::<Vec<u8>>().unwrap().push(2);
        })
        .unwrap();

    schedule.run_stage(ScheduleStage::Update, &mut world);

    assert_eq!(world.resource::<Vec<u8>>().unwrap(), &vec![1, 2, 3]);
}

#[test]
fn system_set_dependencies_validate_cycles_and_stage_order() {
    let mut schedule = Schedule::new();
    schedule.add_set_dependency(InputSet, GameplaySet).unwrap();
    assert_eq!(
        schedule.add_set_dependency(GameplaySet, InputSet),
        Err(ScheduleError::Cycle)
    );

    schedule
        .add_systems_in_set(ScheduleStage::Update, InputSet, |_world: &mut World| {})
        .unwrap();
    assert_eq!(
        schedule.add_systems_in_set(
            ScheduleStage::PreUpdate,
            GameplaySet,
            |_world: &mut World| {},
        ),
        Err(ScheduleError::InvalidStageOrder)
    );

    schedule
        .add_systems_in_set(ScheduleStage::PreUpdate, RenderSet, |_world: &mut World| {})
        .unwrap();
}

#[test]
fn system_set_and_individual_dependencies_share_cycle_validation() {
    let mut schedule = Schedule::new();
    schedule.add_set_dependency(InputSet, GameplaySet).unwrap();
    let gameplay = schedule
        .add_systems_in_set(ScheduleStage::Update, GameplaySet, |_world: &mut World| {})
        .unwrap();
    let input = schedule
        .add_systems_in_set(ScheduleStage::Update, InputSet, |_world: &mut World| {})
        .unwrap();

    assert_eq!(
        schedule.add_dependency(gameplay, input),
        Err(ScheduleError::Cycle)
    );
}

#[test]
fn read_only_systems_can_run_in_parallel() {
    let mut world = World::new();
    let count = Arc::new(AtomicUsize::new(0));
    let mut schedule = Schedule::new();
    for _ in 0..2 {
        let count = Arc::clone(&count);
        schedule.add_read_only_system(ScheduleStage::Update, move |_world: &World| {
            count.fetch_add(1, Ordering::SeqCst);
        });
    }

    schedule.run_parallel(&mut world);

    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[test]
fn startup_runs_once_and_on_enter_runs_on_state_changes() {
    let mut world = World::new();
    world.insert_resource(Vec::<&'static str>::new());
    world.insert_resource(State::new(Screen::Menu));
    world.insert_resource(State::new(Overlay::Hidden));
    world.insert_resource(State::new(Overlay::Hidden));
    let mut schedule = Schedule::new();
    schedule
        .add_system(ScheduleStage::Startup, |world: &mut World| {
            world
                .resource_mut::<Vec<&'static str>>()
                .unwrap()
                .push("startup");
        })
        .unwrap();
    schedule.add_on_enter(Screen::Menu, |world: &mut World| {
        world
            .resource_mut::<Vec<&'static str>>()
            .unwrap()
            .push("menu");
    });
    schedule.add_on_enter(Screen::Game, |world: &mut World| {
        world
            .resource_mut::<Vec<&'static str>>()
            .unwrap()
            .push("game");
    });
    schedule.add_on_enter(Overlay::Hidden, |world: &mut World| {
        world
            .resource_mut::<Vec<&'static str>>()
            .unwrap()
            .push("overlay");
    });
    schedule.add_on_exit(Screen::Menu, |world: &mut World| {
        world
            .resource_mut::<Vec<&'static str>>()
            .unwrap()
            .push("menu-exit");
    });

    schedule.run_startup(&mut world);
    schedule.run_startup(&mut world);
    schedule.run_on_enter(&mut world);
    schedule.run_on_enter(&mut world);
    world
        .resource_mut::<State<Screen>>()
        .unwrap()
        .set(Screen::Game);
    schedule.run_on_enter(&mut world);

    assert_eq!(
        world.resource::<Vec<&'static str>>().unwrap(),
        &vec!["startup", "menu", "overlay", "menu-exit", "game"]
    );
}

#[test]
fn app_exposes_system_ids_for_dependencies() {
    let mut app = App::new();
    app.insert_resource(Vec::<&'static str>::new());
    let first = app.add_system(ScheduleStage::Update, |world: &mut World| {
        world
            .resource_mut::<Vec<&'static str>>()
            .unwrap()
            .push("first");
    });
    let second = app.add_system(ScheduleStage::Update, |world: &mut World| {
        world
            .resource_mut::<Vec<&'static str>>()
            .unwrap()
            .push("second");
    });
    app.add_dependency(first.unwrap(), second.unwrap())
        .unwrap()
        .update();

    assert_eq!(
        app.world().resource::<Vec<&'static str>>().unwrap(),
        &vec!["first", "second"]
    );
}

struct CounterPlugin;

impl Plugin for CounterPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(0_u32)
            .add_systems(ScheduleStage::Update, |world: &mut World| {
                *world.resource_mut::<u32>().unwrap() += 1;
            });
    }
}

#[test]
fn app_builds_plugins() {
    let mut app = App::new();
    app.add_plugins(CounterPlugin).update();

    assert_eq!(app.world().resource::<u32>(), Some(&1));
}

#[test]
fn param_system_can_access_multiple_mutable_parameters() {
    let mut app = App::new();
    app.insert_resource(0_u32);
    app.add_param_system(ScheduleStage::Update, |params: &mut SystemContext| {
        let value = params.resource_mut::<u32>().unwrap();
        let mut query = params.query_mut::<&mut Position>();
        *value += query.iter_mut().count() as u32;
    });
    let entity = app.world_mut().spawn();
    app.world_mut().insert(entity, Position(1));
    app.update_with_delta(std::time::Duration::from_millis(1));

    assert_eq!(app.world().resource::<u32>(), Some(&1));
}

#[test]
fn fixed_update_runs_at_configured_frequency() {
    let mut app = App::new();
    app.world_mut()
        .resource_mut::<FixedTime>()
        .unwrap()
        .set_step(std::time::Duration::from_millis(10));
    app.insert_resource(0_u32);
    app.add_systems(ScheduleStage::FixedUpdate, |world: &mut World| {
        *world.resource_mut::<u32>().unwrap() += 1;
    });
    app.update_with_delta(std::time::Duration::from_millis(35));

    assert_eq!(app.world().resource::<u32>(), Some(&3));
}

#[test]
fn commands_are_flushed_between_systems() {
    let mut app = App::new();
    let entity = app.world_mut().spawn();
    let first = app.add_system(ScheduleStage::Update, move |world: &mut World| {
        world.commands().insert(entity, Name("queued"));
    });
    let second = app.add_system(ScheduleStage::Update, move |world: &mut World| {
        assert_eq!(world.get::<Name>(entity), Some(&Name("queued")));
    });
    app.add_dependency(first.unwrap(), second.unwrap())
        .unwrap()
        .update();
}

#[test]
fn resource_mut_marks_resource_changed() {
    let mut world = World::new();
    assert!(world.resource_mut::<u64>().is_none());
    assert!(!world.is_resource_changed::<u64>());

    world.insert_resource(1_u32);
    world.clear_resource_changed::<u32>();
    assert!(!world.is_resource_changed::<u32>());
    *world.resource_mut::<u32>().unwrap() = 2;
    assert!(world.is_resource_changed::<u32>());
}

#[test]
fn app_clears_previous_messages_after_each_update_using_double_buffer() {
    let mut app = App::new();
    app.world_mut().add_events::<u32>();
    app.world_mut().send_event(7_u32);
    assert_eq!(app.world().events::<u32>().unwrap().iter().count(), 1);
    app.update_with_delta(std::time::Duration::ZERO);
    assert_eq!(app.world().events::<u32>().unwrap().iter().count(), 1);
    app.update_with_delta(std::time::Duration::ZERO);
    assert_eq!(app.world().events::<u32>().unwrap().iter().count(), 0);
}

#[test]
fn deferred_spawn_reserves_and_activates_entity() {
    let mut world = World::new();
    let entity = world.spawn_deferred();
    assert!(!world.is_alive(entity));
    world.flush_commands();
    assert!(world.is_alive(entity));
    assert!(world.insert(entity, Marker));
}

#[test]
fn message_readers_keep_independent_cursors_per_system() {
    let mut app = App::new();
    app.world_mut().send_message(7_u32);
    app.insert_resource(0_u32);
    app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
        let mut reader = context.message_reader::<u32>().unwrap();
        let count = reader.read().count();
        *context.resource_mut::<u32>().unwrap() += count as u32;
    });
    app.add_param_system(ScheduleStage::Update, |context: &mut SystemContext| {
        let mut reader = context.message_reader::<u32>().unwrap();
        let count = reader.read().count();
        *context.resource_mut::<u32>().unwrap() += count as u32;
    });

    app.update_with_delta(std::time::Duration::ZERO);

    assert_eq!(app.world().resource::<u32>(), Some(&2));
}

#[test]
fn fallible_world_operations_report_entity_errors() {
    let mut world = World::new();
    let entity = world.spawn();
    world.try_insert(entity, Name("ok")).unwrap();
    assert_eq!(world.try_remove::<Name>(entity), Ok(Name("ok")));
    assert_eq!(
        world.try_remove::<Name>(entity),
        Err(WorldError::MissingComponent {
            entity,
            component: std::any::TypeId::of::<Name>(),
        })
    );
    world.try_despawn(entity).unwrap();
    assert_eq!(
        world.try_despawn(entity),
        Err(WorldError::InvalidEntity(entity))
    );
}

#[test]
fn query_with_and_without_filters_select_entities() {
    let mut world = World::new();
    let with_marker = world.spawn();
    let without_marker = world.spawn();
    world.insert(with_marker, Marker);
    world.insert(with_marker, Position(1));
    world.insert(without_marker, Position(2));

    let query = world.query::<(&Position, With<Marker>)>();
    let matched: Vec<_> = query
        .iter()
        .map(|(entity, (position, _))| (entity, position.0))
        .collect();
    assert_eq!(matched, vec![(with_marker, 1)]);

    let query = world.query::<(&Position, Without<Marker>)>();
    let matched: Vec<_> = query
        .iter()
        .map(|(entity, (position, _))| (entity, position.0))
        .collect();
    assert_eq!(matched, vec![(without_marker, 2)]);
}

#[test]
fn frame_bounds_and_rect_contains_are_deterministic() {
    let size = Size::new(3, 2);
    let mut frame = Frame::new(size);
    assert!(frame.set(Vec2i::new(2, 1), Cell::new('@')));
    assert_eq!(frame.get(Vec2i::new(2, 1)), Some(Cell::new('@')));
    assert!(!frame.set(Vec2i::new(3, 0), Cell::new('x')));
    assert!(Rect::new(Vec2i::new(1, 1), Size::new(2, 1)).contains(Vec2i::new(2, 1)));
    assert!(!Rect::new(Vec2i::new(1, 1), Size::new(2, 1)).contains(Vec2i::new(0, 1)));
}

#[test]
fn vector_operations() {
    let a = Vec2::new(3.0, 4.0);
    let b = Vec2::new(1.0, 2.0);

    assert_eq!(a + b, Vec2::new(4.0, 6.0));
    assert_eq!(a - b, Vec2::new(2.0, 2.0));
    assert_eq!(a.dot(b), 11.0);
    assert_eq!(a.cross(b), 2.0);
    assert_eq!(a.length(), 5.0);
}

#[test]
fn rotation() {
    let matrix = Mat2::from_angle(core::f32::consts::FRAC_PI_2);

    let result = matrix * Vec2::X;

    assert!(result.x.abs() < 0.0001);
    assert!((result.y - 1.0).abs() < 0.0001);
}

#[test]
fn inverse() {
    let matrix = Mat2::from_scale(Vec2::new(2.0, 4.0));

    let inverse = matrix.inverse().unwrap();

    let result = inverse * (matrix * Vec2::new(3.0, 5.0));

    assert!((result.x - 3.0).abs() < 0.0001);
    assert!((result.y - 5.0).abs() < 0.0001);
}

#[test]
fn root_transform() {
    let transform = Transform::new(Vec2::new(10.0, 20.0), 0.0, Vec2::ONE);

    let global = GlobalTransform::from_transform(&transform);

    assert_eq!(global.translation(), Vec2::new(10.0, 20.0),);
}

#[test]
fn parent_translation() {
    let parent =
        GlobalTransform::from_transform(&Transform::from_translation(Vec2::new(10.0, 20.0)));

    let child = Transform::from_translation(Vec2::new(5.0, 3.0));

    let global = GlobalTransform::from_parent(&parent, &child);

    assert_eq!(global.translation(), Vec2::new(15.0, 23.0),);
}

#[test]
fn parent_rotation() {
    let parent = GlobalTransform::from_transform(&Transform::from_rotation(PI / 2.0));

    let child = Transform::from_translation(Vec2::X);

    let global = GlobalTransform::from_parent(&parent, &child);

    let position = global.translation();

    assert!(position.x.abs() < 0.0001);
    assert!((position.y - 1.0).abs() < 0.0001);
}

#[test]
fn inverse_transform_point() {
    let transform = Transform::new(Vec2::new(10.0, 20.0), 0.5, Vec2::new(2.0, 3.0));

    let global = GlobalTransform::from_transform(&transform);

    let point = Vec2::new(5.0, 8.0);
    let world = global.transform_point(point);

    let restored = global.inverse_transform_point(world).unwrap();

    assert!((restored.x - point.x).abs() < 0.0001);
    assert!((restored.y - point.y).abs() < 0.0001);
}

#[test]
fn entity_generation_and_component_change_boundaries_are_safe() {
    let mut world = World::new();
    let old = world.spawn();
    world.insert(old, Position(1));
    let first_generation = world.component_change_generation::<Position>(old);
    world.clear_component_changes();
    assert!(!world.is_entity_component_changed::<Position>(old));
    world.insert(old, Position(2));
    assert!(
        world
            .component_change_generation::<Position>(old)
            .zip(first_generation)
            .is_some_and(|(current, previous)| current > previous)
    );

    world.despawn(old);
    let replacement = world.spawn();
    assert_eq!(old.index(), replacement.index());
    assert_ne!(old, replacement);
    assert!(!world.is_alive(old));
}

#[test]
fn app_runs_exit_hooks_when_run_starts_with_an_exit_request() {
    let mut app = App::new();
    app.insert_resource(false);
    app.add_exit_hook(|world| {
        *world.resource_mut::<bool>().unwrap() = true;
    });
    app.world_mut().resource_mut::<AppExit>().unwrap().request();

    app.run();

    assert_eq!(app.world().resource::<bool>(), Some(&true));
}

#[test]
fn add_systems_can_accept_param_systems() {
    let mut app = App::new();
    app.insert_resource(0_u32);
    app.add_param_system(ScheduleStage::Update, |ctx: &mut SystemContext| {
        *ctx.resource_mut::<u32>().unwrap() += 1;
    });
    app.update_with_delta(std::time::Duration::ZERO);

    assert_eq!(app.world().resource::<u32>(), Some(&1));
}

#[test]
fn try_add_systems_returns_error_if_system_already_registered() {
    let mut app = App::new();
    let system = |_: &mut World| {};
    let first = app.try_add_systems(ScheduleStage::Update, system);
    assert!(first.is_ok());
    let second = app.try_add_systems(ScheduleStage::Update, system);
    assert!(second.is_err());
}

#[test]
fn get_system_id_from_system_and_add_dependency_using_system_id() {
    let mut app = App::new();
    app.insert_resource(Vec::<u32>::new());
    let first = |ctx: &mut SystemContext| {
        let vec = ctx.resource_mut::<Vec<u32>>().unwrap();
        vec.push(1);
    };
    let second = |world: &mut World| {
        let vec = world.resource_mut::<Vec<u32>>().unwrap();
        vec.push(2);
    };
    app.add_systems(ScheduleStage::Update, second);
    app.add_systems(ScheduleStage::Update, first);
    let first_id = app.system_id(first).unwrap();
    let second_id = app.system_id(second).unwrap();
    app.add_dependency(first_id, second_id).unwrap().update();
    assert_eq!(app.world().resource::<Vec<u32>>(), Some(&vec![1, 2]));
}

#[test]
fn add_child_queues_child_addition() {
    let mut world = World::new();
    let parent = world.spawn();
    let child = world.spawn();
    world.commands().add_child(parent, child);
    assert!(world.get::<Children>(parent).is_none());
    assert!(world.get::<Parent>(child).is_none());
    world.flush_commands();
    assert!(world.get::<Children>(parent).is_some());
    assert!(world.get::<Parent>(child).is_some());
    let children = world.get::<Children>(parent).unwrap();
    assert_eq!(children.0.len(), 1);
    assert_eq!(children.0[0], child);
    let parent_component = world.get::<Parent>(child).unwrap();
    assert_eq!(parent_component.0, parent);
}

#[test]
fn removing_rows_keeps_components_with_their_entities() {
    let mut world = World::new();
    let entities: Vec<_> = (0..6_u32)
        .map(|value| {
            let entity = world.spawn();
            world.insert(entity, value);
            world.insert(entity, value.to_string());
            entity
        })
        .collect();

    world.despawn(entities[0]);
    world.remove::<String>(entities[2]);
    world.insert(entities[3], 'x');

    for value in 1..6_u32 {
        let entity = entities[value as usize];
        assert_eq!(world.get::<u32>(entity), Some(&value));
        let text = (value != 2).then(|| value.to_string());
        assert_eq!(world.get::<String>(entity), text.as_ref());
    }
}

#[test]
fn mutable_query_continues_after_filtered_entities() {
    let mut world = World::new();
    for value in 0..4_u32 {
        let entity = world.spawn();
        world.insert(entity, value);
        if value % 2 == 0 {
            world.insert(entity, 'x');
        }
    }

    let mut query = world.query_mut::<(&mut u32, Without<char>)>();
    let values: Vec<_> = query.iter_mut().map(|(_, (value, _))| *value).collect();
    assert_eq!(values, [1, 3]);
}

#[test]
fn on_exit_runs_without_an_on_enter_system() {
    let mut app = App::new();
    app.init_state(1_u8);
    app.insert_resource(0_u32);
    app.add_systems(OnExit(1_u8), |world: &mut World| {
        *world.resource_mut::<u32>().unwrap() += 1;
    });

    app.update();
    assert_eq!(app.world().resource::<u32>(), Some(&0));
    app.world_mut().resource_mut::<State<u8>>().unwrap().set(2);
    app.update();
    app.update();
    assert_eq!(app.world().resource::<u32>(), Some(&1));
}

#[test]
fn message_lifecycle_systems_have_independent_readers() {
    fn read(context: &mut SystemContext, weight: u32) {
        let count = context.message_reader::<char>().unwrap().read().count() as u32;
        *context.resource_mut::<u32>().unwrap() += count * weight;
    }

    let mut app = App::new();
    app.add_message::<char>();
    app.insert_resource(0_u32);
    app.add_systems(OnMessage::<char>::new(), |context: &mut SystemContext| {
        read(context, 1);
    });
    app.add_systems(OnMessage::<char>::new(), |context: &mut SystemContext| {
        read(context, 10);
    });

    app.world_mut().send_message('a');
    app.update();
    app.update();
    assert_eq!(app.world().resource::<u32>(), Some(&11));
}

#[test]
fn every_indexed_color_converts_to_rgb() {
    for index in 0..=u8::MAX {
        assert!(matches!(
            Color::Indexed(index).convert_to_rgb(),
            Color::Rgb { .. }
        ));
    }
    assert_eq!(Color::Indexed(0).convert_to_rgb(), Color::rgb(0, 0, 0));
    assert_eq!(
        Color::Indexed(255).convert_to_rgb(),
        Color::rgb(255, 255, 255)
    );
}

#[test]
fn random_structural_changes_match_a_simple_model() {
    type Model = Vec<(Entity, Option<u32>, Option<String>)>;

    let mut world = World::new();
    let mut model = Model::new();
    let mut seed = 1_u64;
    let mut random = |limit: usize| {
        // A linear congruential generator keeps the test reproducible.
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % limit
    };

    for step in 0..5_000_u32 {
        if model.len() < 5 || (model.len() < 40 && random(4) == 0) {
            model.push((world.spawn(), None, None));
        }
        let index = random(model.len());
        let entity = model[index].0;
        match random(5) {
            0 => {
                world.insert(entity, step);
                model[index].1 = Some(step);
            }
            1 => {
                world.insert(entity, step.to_string());
                model[index].2 = Some(step.to_string());
            }
            2 => assert_eq!(world.remove::<u32>(entity), model[index].1.take()),
            3 => assert_eq!(world.remove::<String>(entity), model[index].2.take()),
            _ => {
                assert!(world.despawn(entity));
                model.swap_remove(index);
            }
        }
        for (entity, number, text) in &model {
            assert_eq!(world.get::<u32>(*entity), number.as_ref());
            assert_eq!(world.get::<String>(*entity), text.as_ref());
        }
    }
}

#[test]
fn mutable_queries_mark_only_mutably_accessed_components() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert(entity, 1_u32);
    world.insert(entity, 'a');
    let filtered = world.spawn();
    world.insert(filtered, 2_u32);

    world.clear_component_changes();
    assert_eq!(world.query_mut::<(&mut u32, &char)>().iter_mut().count(), 1);
    assert!(world.is_entity_component_changed::<u32>(entity));
    assert!(!world.is_entity_component_changed::<char>(entity));
    assert!(!world.is_entity_component_changed::<u32>(filtered));

    world.clear_component_changes();
    assert!(world.query_mut::<&mut u32>().get_mut(filtered).is_some());
    assert!(world.is_entity_component_changed::<u32>(filtered));
    assert!(!world.is_entity_component_changed::<u32>(entity));
}
