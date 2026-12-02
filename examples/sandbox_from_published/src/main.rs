use std::io::Write;

use clione::{clione_render::Camera, prelude::*};

// components
struct Hp(u32);
struct Player;
struct PlayerParent;
struct Enemy;

// messages
struct PlayerDead;
struct EnemyKilled(Entity);

// resources
struct KillCount(u32);

fn main() {
    println!("Hello, clione!");
    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: Size::new(100, 40),
    })
    .add_plugins(GamePlugin)
    .run();
}

// A plugin that sets up the game world and systems.
struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let player_image = Image::from_raw_text(
            r#"@@
@@"#,
        );
        let player2_image = Image::from_raw_text(
            r#"KA
ZA
NE"#,
        );
        let mut image_source_assets = Assets::<&'static str, ImageSource>::new();
        image_source_assets.insert("player", ImageSource::Single(player_image));
        image_source_assets.insert("player2", ImageSource::Single(player2_image));
        app.add_systems(ScheduleStage::Startup, setup_game)
            .add_message::<PlayerDead>()
            .add_message::<EnemyKilled>()
            .insert_resource(KillCount(0))
            .insert_resource(image_source_assets)
            .add_systems(ScheduleStage::Update, update)
            .add_systems(ScheduleStage::Update, rotate_player)
            .add_systems(ScheduleStage::Update, check_player_death)
            .add_systems(ScheduleStage::Update, check_enemy_death)
            .add_systems(ScheduleStage::Update, handle_player_death)
            .add_systems(ScheduleStage::Update, handle_enemy_death)
            .add_systems(ScheduleStage::Render, render);
        let check_player_death_system_id = app.system_id(check_player_death).expect("not found");
        let handle_player_death_system_id = app.system_id(handle_player_death).expect("not found");
        app.add_dependency(check_player_death_system_id, handle_player_death_system_id)
            .expect("failed to add dependency");
        let check_enemy_death_system_id = app.system_id(check_enemy_death).expect("not found");
        let handle_enemy_death_system_id = app.system_id(handle_enemy_death).expect("not found");
        app.add_dependency(check_enemy_death_system_id, handle_enemy_death_system_id)
            .expect("failed to add dependency");
    }
}

// systems

// Sets up the game world with a player and an enemy.
fn setup_game(ctx: &mut SystemContext) {
    let commands = ctx.commands();
    let Some(player_image_handle) = ctx
        .resource::<Assets<&'static str, ImageSource>>()
        .and_then(|assets| assets.get(&"player"))
    else {
        panic!("Player image not found in assets");
    };
    let Some(player2_image_handle) = ctx
        .resource::<Assets<&'static str, ImageSource>>()
        .and_then(|assets| assets.get(&"player2"))
    else {
        panic!("Player2 image not found in assets");
    };

    let player_parent = ctx.spawn();
    commands.insert(
        player_parent,
        Transform::from_translation(Vec2::new(50.0, 20.0)),
    );
    commands.insert(player_parent, PlayerParent);
    let player = ctx.spawn();
    let player_sprite = Sprite::from_image(player_image_handle.clone());
    let player2_sprite = Sprite::from_image(player2_image_handle.clone());

    commands.insert(player, Player);
    commands.insert(player, Hp(10000));
    commands.insert(player, player_sprite);
    commands.insert(player, Transform::from_translation(Vec2::X * 10.0));

    commands.add_child(player_parent, player);

    let player2 = ctx.spawn();

    commands.insert(player2, player2_sprite);
    commands.insert(player2, Transform::from_translation(-Vec2::X * 10.0));

    commands.add_child(player_parent, player2);

    let enemy = ctx.spawn();
    commands.insert(enemy, Enemy);
    commands.insert(enemy, Hp(500));

    let camera = ctx.spawn();
    ctx.commands().insert(
        camera,
        Camera {
            order: 0,
            is_active: true,
            target_rect: Rect {
                min: Vec2i::new(0, 0),
                size: Size {
                    width: 100,
                    height: 40,
                },
            },
            ..Default::default()
        },
    );
    commands.insert(camera, Transform::from_translation(Vec2::ZERO));
}
// Updates the HP of the player and enemy each tick.
fn update(ctx: &mut SystemContext) {
    let mut hp_query = ctx.query_mut::<&mut Hp>();
    let mut player_query = ctx.query_mut::<(&mut Transform, With<Player>)>();
    let time = ctx.resource::<Time>().unwrap();
    let delta_time = time.delta().as_secs_f32();
    let enemy_query = ctx.query::<With<Enemy>>();
    for (e, (transform, _)) in player_query.iter_mut() {
        let Some(hp) = hp_query.get_mut(e) else {
            continue;
        };
        hp.0 -= 1;
        // println!("Player HP: {}", hp.0);
        transform.translate(Vec2::X * delta_time * 2.0);
    }
    for (e, _) in enemy_query.iter() {
        let Some(hp) = hp_query.get_mut(e) else {
            continue;
        };
        hp.0 -= 2;
        // println!("Enemy HP: {}", hp.0);
    }
}

// rotate player around the center of the screen
fn rotate_player(ctx: &mut SystemContext) {
    let mut player_query = ctx.query_mut::<(&mut Transform, With<PlayerParent>)>();
    let time = ctx.resource::<Time>().unwrap();
    for (_, (transform, _)) in player_query.iter_mut() {
        let rotation_speed = 3.0;
        transform.rotate(rotation_speed * time.delta().as_secs_f32());
    }
}

use std::io;

fn render(ctx: &mut SystemContext) {
    let output_frame = ctx.resource::<OutputFrame>().unwrap();
    let stdout = io::stdout();
    let mut stdout = stdout.lock();

    // カーソルを左上に移動
    write!(stdout, "\x1b[H").unwrap();

    for y in 0..output_frame.frame.size().height {
        for x in 0..output_frame.frame.size().width {
            let Some(cell) = output_frame.frame.get(Vec2i::new(x as i32, y as i32)) else {
                continue;
            };

            write!(stdout, "{}", cell.glyph.unwrap_or(' ')).unwrap();
        }

        if y + 1 < output_frame.frame.size().height {
            write!(stdout, "\r\n").unwrap();
        }
    }

    stdout.flush().unwrap();
}

// Checks if the player is dead and sends a message if so.
fn check_player_death(ctx: &mut SystemContext) {
    let mut player_query = ctx.query_mut::<(&Hp, &Player)>();
    let mut message_writer = ctx.message_writer::<PlayerDead>();
    for (_entity, (hp, _)) in player_query.iter_mut() {
        if hp.0 <= 0 {
            // println!("Player {:?} is dead!", entity);
            message_writer.write(PlayerDead);
        }
    }
}

// Checks if any enemies are dead and sends a message for each one.
fn check_enemy_death(ctx: &mut SystemContext) {
    let mut enemy_query = ctx.query_mut::<(&Hp, &Enemy)>();
    let mut message_writer = ctx.message_writer::<EnemyKilled>();
    for (entity, (hp, _)) in enemy_query.iter_mut() {
        if hp.0 <= 0 {
            // println!("Enemy {:?} is dead!", entity);
            message_writer.write(EnemyKilled(entity));
        }
    }
}

// Handles the player death message and requests an application exit.
fn handle_player_death(ctx: &mut SystemContext) {
    let mut message_reader = ctx.message_reader::<PlayerDead>().unwrap();
    let app_exit = ctx.resource_mut::<AppExit>().unwrap();
    for _ in message_reader.read() {
        // println!("Handling player death...");
        app_exit.request();
    }
}

// Handles the enemy death message, despawns the dead enemy, and spawns a new one.
fn handle_enemy_death(ctx: &mut SystemContext) {
    let mut message_reader = ctx.message_reader::<EnemyKilled>().unwrap();
    let kill_count = ctx.resource_mut::<KillCount>().unwrap();
    let commands = ctx.commands();
    for message in message_reader.read() {
        // println!("Handling enemy death...");
        commands.despawn(message.0);
        kill_count.0 += 1;
        // println!("Total enemies killed: {}", kill_count.0);
        let new_enemy = ctx.spawn();
        commands.insert(new_enemy, Enemy);
        commands.insert(new_enemy, Hp(50));
    }
}
