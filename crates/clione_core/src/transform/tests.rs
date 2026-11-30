use super::plugin::TransformPlugin;
use crate::{App, Children, Entity, GlobalTransform, Parent, Transform, Vec2};

fn create_app() -> App {
    let mut app = App::new();
    app.add_plugins(TransformPlugin);
    app
}

fn assert_vec2(actual: Vec2, expected: Vec2) {
    const EPSILON: f32 = 0.001;

    assert!(
        (actual.x - expected.x).abs() < EPSILON,
        "x: expected {}, got {}",
        expected.x,
        actual.x,
    );

    assert!(
        (actual.y - expected.y).abs() < EPSILON,
        "y: expected {}, got {}",
        expected.y,
        actual.y,
    );
}

fn add_child(world: &mut crate::World, parent: Entity, child: Entity) {
    let Some(children) = world.get_mut::<Children>(parent) else {
        world.insert(parent, Children(vec![child]));
        return;
    };
    children.0.push(child);
}

#[test]
fn root_transform_is_propagated() {
    let mut app = create_app();

    let entity = app.world_mut().spawn();
    app.world_mut().insert(
        entity,
        Transform::new(Vec2::new(10.0, 20.0), 0.0, Vec2::ONE),
    );

    app.update();

    let global = app.world().get::<GlobalTransform>(entity).unwrap();

    assert_vec2(global.translation(), Vec2::new(10.0, 20.0));
}

#[test]
fn child_transform_is_propagated() {
    let mut app = create_app();

    let parent = app.world_mut().spawn();
    app.world_mut()
        .insert(parent, Transform::from_translation(Vec2::new(10.0, 20.0)));

    let child = app.world_mut().spawn();
    app.world_mut()
        .insert(child, Transform::from_translation(Vec2::new(5.0, 3.0)));
    app.world_mut().insert(child, Parent(parent));

    add_child(app.world_mut(), parent, child);

    app.update();

    let global = app.world().get::<GlobalTransform>(child).unwrap();

    assert_vec2(global.translation(), Vec2::new(15.0, 23.0));
}

#[test]
fn grandchild_transform_is_propagated() {
    let mut app = create_app();

    let root = app.world_mut().spawn();
    app.world_mut()
        .insert(root, Transform::from_translation(Vec2::new(10.0, 10.0)));

    let child = app.world_mut().spawn();
    app.world_mut()
        .insert(child, Transform::from_translation(Vec2::new(5.0, 0.0)));
    app.world_mut().insert(child, Parent(root));

    let grandchild = app.world_mut().spawn();
    app.world_mut()
        .insert(grandchild, Transform::from_translation(Vec2::new(0.0, 3.0)));
    app.world_mut().insert(grandchild, Parent(child));

    add_child(app.world_mut(), root, child);
    add_child(app.world_mut(), child, grandchild);

    app.update();

    let global = app.world().get::<GlobalTransform>(grandchild).unwrap();

    assert_vec2(global.translation(), Vec2::new(15.0, 13.0));
}

#[test]
fn parent_rotation_affects_child_translation() {
    let mut app = create_app();

    let parent = app.world_mut().spawn();
    app.world_mut().insert(
        parent,
        Transform::from_rotation(core::f32::consts::FRAC_PI_2),
    );

    let child = app.world_mut().spawn();
    app.world_mut()
        .insert(child, Transform::from_translation(Vec2::new(5.0, 0.0)));

    app.world_mut().commands().add_child(parent, child);

    app.update();

    let global = app.world().get::<GlobalTransform>(child).unwrap();

    assert_vec2(global.translation(), Vec2::new(0.0, 5.0));
}

#[test]
fn global_transform_is_updated_after_local_transform_changes() {
    let mut app = create_app();

    let entity = app.world_mut().spawn();
    app.world_mut()
        .insert(entity, Transform::from_translation(Vec2::new(1.0, 2.0)));

    app.update();

    app.world_mut()
        .get_mut::<Transform>(entity)
        .unwrap()
        .translation = Vec2::new(30.0, 40.0);

    app.update();

    let global = app.world().get::<GlobalTransform>(entity).unwrap();

    assert_vec2(global.translation(), Vec2::new(30.0, 40.0));
}

#[test]
fn parent_transform_change_updates_child_global_transform() {
    let mut app = create_app();

    let parent = app.world_mut().spawn();
    app.world_mut()
        .insert(parent, Transform::from_translation(Vec2::new(10.0, 0.0)));

    let child = app.world_mut().spawn();
    app.world_mut()
        .insert(child, Transform::from_translation(Vec2::new(5.0, 0.0)));
    app.world_mut().insert(child, Parent(parent));

    add_child(app.world_mut(), parent, child);

    app.update();

    app.world_mut()
        .get_mut::<Transform>(parent)
        .unwrap()
        .translation = Vec2::new(20.0, 0.0);

    app.update();

    let global = app.world().get::<GlobalTransform>(child).unwrap();

    assert_vec2(global.translation(), Vec2::new(25.0, 0.0));
}
