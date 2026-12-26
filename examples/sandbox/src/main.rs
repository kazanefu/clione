//! A small invaders game that shows sprites, input, collision detection, and system
//! ordering.
//!
//! Run with `cargo run -p sandbox`, and add `--features parallel` for parallel
//! collision checks. Move with A/D or the arrow keys, fire with Space, quit with Q.

use clione::{clione_render::Camera, from_ron, prelude::*};
#[cfg(feature = "parallel")]
use clione_collision::ParallelCollisionConfig;
use clione_collision::{Aabb, Collider, ColliderShape, CollisionEvent, CollisionSet};

const VIEW_SIZE: Size = Size::new(80, 24);
const PLAYER_Y: f32 = 21.0;
const ENEMY_ROWS: usize = 3;
const ENEMY_COLUMNS: usize = 6;
const ENEMY_COUNT: usize = ENEMY_ROWS * ENEMY_COLUMNS;
const ENEMY_SPEED: f32 = 3.125;
const BULLET_SPEED: f32 = 14.285_714;
const FIRE_COOLDOWN_SECONDS: f32 = 0.22;
const ENEMY_FIRE_SECONDS: f32 = 1.15;
const MAX_ACTIVE_BULLETS: usize = 128;

/// Moves entities and updates the game state.
struct SimulationSet;
/// Updates the text row, after the simulation.
struct HudSet;
/// Reacts to collisions, after they were detected.
struct HitResolutionSet;
impl SystemSet for SimulationSet {}
impl SystemSet for HudSet {}
impl SystemSet for HitResolutionSet {}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: VIEW_SIZE,
    })
    .add_plugins(InvadersPlugin);
    app.run();
}

struct Player;
struct HudText;
struct Enemy;
struct Bullet {
    player_owned: bool,
}
struct BulletImages {
    player: Handle<ImageSource>,
    enemy: Handle<ImageSource>,
    player_collider: Collider,
    enemy_collider: Collider,
}

#[derive(Clone, Copy)]
enum Outcome {
    Won,
    Lost,
}

struct GameState {
    score: u32,
    enemy_direction: f32,
    /// Horizontal distance of the formation from its start position.
    enemy_offset: f32,
    enemy_fire_accumulator: f32,
    /// Selects the invader that fires next.
    enemy_shot_cursor: usize,
    fps_elapsed: f32,
    fps_frames: u32,
    fps: u32,
    fire_cooldown: f32,
    enemies_remaining: usize,
    hud_dirty: bool,
    hit_enemies: Vec<Entity>,
    despawn_bullets: Vec<Entity>,
    outcome: Option<Outcome>,
    outcome_elapsed: f32,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            score: 0,
            enemy_direction: 1.0,
            enemy_offset: 0.0,
            enemy_fire_accumulator: 0.0,
            enemy_shot_cursor: 0,
            fps_elapsed: 0.0,
            fps_frames: 0,
            fps: 0,
            fire_cooldown: 0.0,
            enemies_remaining: ENEMY_COUNT,
            hud_dirty: true,
            hit_enemies: Vec::with_capacity(ENEMY_COUNT),
            despawn_bullets: Vec::with_capacity(MAX_ACTIVE_BULLETS),
            outcome: None,
            outcome_elapsed: 0.0,
        }
    }
}

struct InvadersPlugin;

const PLAYER_IMAGESOURCE: &str = include_str!("../../../samples/aa_images/player.climage");

impl Plugin for InvadersPlugin {
    fn build(&self, app: &mut App) {
        let player_image = from_ron(PLAYER_IMAGESOURCE).expect("embedded player image is valid");
        let player_collider = collider_from_image_source(&player_image);
        let enemy_image = colored_image(
            "W",
            Color::Rgb {
                r: 255,
                g: 100,
                b: 120,
            },
        );
        let bullet_image = colored_image(
            "|",
            Color::Rgb {
                r: 255,
                g: 240,
                b: 100,
            },
        );
        let enemy_bullet_image = colored_image(
            "!",
            Color::Rgb {
                r: 255,
                g: 150,
                b: 80,
            },
        );
        let enemy_collider = Collider::from_image(&enemy_image);
        let player_bullet_collider = bullet_collider();
        let enemy_bullet_collider = bullet_collider();
        let (player_image, enemy_image, bullet_images) = {
            let assets = app
                .world_mut()
                .resource_mut::<Assets<&'static str, ImageSource>>()
                .expect("DefaultPlugin installs image assets");
            assets.insert("invaders-player", player_image);
            assets.insert("invaders-enemy", ImageSource::Single(enemy_image));
            assets.insert("invaders-bullet", ImageSource::Single(bullet_image));
            assets.insert(
                "invaders-enemy-bullet",
                ImageSource::Single(enemy_bullet_image),
            );
            (
                assets.get(&"invaders-player").unwrap(),
                assets.get(&"invaders-enemy").unwrap(),
                BulletImages {
                    player: assets.get(&"invaders-bullet").unwrap(),
                    enemy: assets.get(&"invaders-enemy-bullet").unwrap(),
                    player_collider: player_bullet_collider,
                    enemy_collider: enemy_bullet_collider,
                },
            )
        };

        let world = app.world_mut();
        let camera = world.spawn();
        world.insert(
            camera,
            Camera {
                target_rect: Rect::new(Vec2i::new(0, 0), VIEW_SIZE),
                ..Default::default()
            },
        );
        world.insert(camera, Transform::default());

        let hud = world.spawn();
        let mut hud_text = TextSprite::new(&String::with_capacity(VIEW_SIZE.width as usize));
        hud_text.priority = i32::MAX;
        hud_text.foreground_color = Color::Rgb {
            r: 100,
            g: 220,
            b: 255,
        };
        update_hud_text(&mut hud_text, 0, None, 0);
        world.insert(hud, HudText);
        world.insert(hud, hud_text);
        world.insert(hud, Transform::default());

        let player = world.spawn();
        world.insert(player, Player);
        world.insert(
            player,
            Sprite::from_image(player_image).with_center(Vec2::new(1.0, 0.0)),
        );
        world.insert(player, player_collider.with_offset(Vec2::new(-1.0, 0.0)));
        world.insert(
            player,
            Transform::from_translation(Vec2::new(40.0, PLAYER_Y)),
        );

        for row in 0..ENEMY_ROWS {
            for column in 0..ENEMY_COLUMNS {
                let enemy = world.spawn();
                world.insert(enemy, Enemy);
                world.insert(enemy, Sprite::from_image(enemy_image.clone()));
                world.insert(enemy, enemy_collider.clone());
                world.insert(
                    enemy,
                    Transform::from_translation(Vec2::new(
                        16.0 + column as f32 * 8.0,
                        3.0 + row as f32 * 2.0,
                    )),
                );
            }
        }

        app.insert_resource(GameState::default())
            .insert_resource(bullet_images);
        // Always check in parallel, even with only a few candidates.
        #[cfg(feature = "parallel")]
        app.world_mut()
            .resource_mut::<ParallelCollisionConfig>()
            .expect("CollisionPlugin installs ParallelCollisionConfig")
            .set_minimum_candidate_count(0);
        app.add_set_dependency(SimulationSet, HudSet)
            .expect("simulation and HUD sets must have an acyclic order");
        app.add_set_dependency(CollisionSet, HitResolutionSet)
            .expect("collision detection must precede hit resolution");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, player_input)
            .expect("player input system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, move_invaders)
            .expect("invader movement system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, fire_invaders)
            .expect("invader firing system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, move_bullets)
            .expect("bullet movement system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, update_outcome)
            .expect("outcome system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, HudSet, update_hud)
            .expect("HUD system must be registered once");
        app.add_systems_in_set(ScheduleStage::PostUpdate, HitResolutionSet, resolve_hits)
            .expect("hit resolution system must be registered once");
    }
}

fn colored_image(glyph: &str, foreground: Color) -> Image {
    let mut image = Image::from_raw_text(glyph);
    for cell in &mut image.cells {
        if let Some(character) = cell.glyph {
            *cell = Cell::new(character).foreground(foreground);
        }
    }
    image
}

fn collider_from_image_source(source: &ImageSource) -> Collider {
    let image = Image {
        size: source.size(),
        cells: source
            .cells()
            .expect("player image source contains a current frame")
            .to_vec(),
    };
    Collider::from_image(&image)
}

fn bullet_collider() -> Collider {
    Collider::new(ColliderShape::Aabb(Aabb::new(Vec2::ZERO, Vec2::ONE)))
}

fn player_input(context: &mut SystemContext) {
    let (quit, dx, fire) = {
        let input = context
            .resource::<KeyboardInput>()
            .expect("DefaultPlugin installs keyboard input");
        (
            input.quit_requested()
                || input.just_pressed(Key::Char('q'))
                || input.just_pressed(Key::Char('Q')),
            i32::from(
                input.just_pressed(Key::Char('d'))
                    || input.just_pressed(Key::Char('D'))
                    || input.just_pressed(Key::Right),
            ) - i32::from(
                input.just_pressed(Key::Char('a'))
                    || input.just_pressed(Key::Char('A'))
                    || input.just_pressed(Key::Left),
            ),
            input.just_pressed(Key::Char(' ')),
        )
    };

    if quit {
        context
            .resource_mut::<AppExit>()
            .expect("App installs AppExit")
            .request();
        return;
    }

    let delta = context
        .resource::<Time>()
        .expect("App installs Time")
        .delta()
        .as_secs_f32();
    let (active, can_fire) = {
        let state = context
            .resource_mut::<GameState>()
            .expect("InvadersPlugin installs GameState");
        state.fire_cooldown = (state.fire_cooldown - delta).max(0.0);
        let active = state.outcome.is_none();
        let can_fire = active && fire && state.fire_cooldown == 0.0;
        if can_fire {
            state.fire_cooldown = FIRE_COOLDOWN_SECONDS;
        }
        (active, can_fire)
    };
    if !active || (dx == 0 && !can_fire) {
        return;
    }

    let mut player_x = None;
    {
        let mut players = context.query_mut::<(&Player, &mut Transform)>();
        for (_, (_, transform)) in players.iter_mut() {
            transform.translation.x =
                (transform.translation.x + dx as f32).clamp(2.0, VIEW_SIZE.width as f32 - 3.0);
            player_x = Some(transform.translation.x);
        }
    }

    if can_fire && let Some(x) = player_x {
        spawn_bullet(context, true, Vec2::new(x, PLAYER_Y - 1.0));
    }
}

fn move_invaders(context: &mut SystemContext) {
    let delta = context
        .resource::<Time>()
        .expect("App installs Time")
        .delta()
        .as_secs_f32();
    if delta <= 0.0 {
        return;
    }

    let (horizontal_delta, drop) = {
        let state = context
            .resource_mut::<GameState>()
            .expect("InvadersPlugin installs GameState");
        if state.outcome.is_some() {
            return;
        }
        let left_edge = 2.0;
        let right_edge = VIEW_SIZE.width as f32 - 3.0;
        let proposed_delta = state.enemy_direction * ENEMY_SPEED * delta;
        let enemy_left = 16.0 + state.enemy_offset;
        let enemy_right = 56.0 + state.enemy_offset;
        let reached_edge = (state.enemy_direction > 0.0
            && enemy_right + proposed_delta >= right_edge)
            || (state.enemy_direction < 0.0 && enemy_left + proposed_delta <= left_edge);
        let horizontal_delta = if reached_edge {
            state.enemy_direction = -state.enemy_direction;
            if proposed_delta > 0.0 {
                right_edge - enemy_right
            } else {
                left_edge - enemy_left
            }
        } else {
            proposed_delta
        };
        state.enemy_offset += horizontal_delta;
        (horizontal_delta, reached_edge)
    };

    let mut enemies = context.query_mut::<(&Enemy, &mut Transform)>();
    for (_, (_, transform)) in enemies.iter_mut() {
        transform.translation.x += horizontal_delta;
        if drop {
            transform.translation.y += 1.0;
        }
    }
}

fn fire_invaders(context: &mut SystemContext) {
    let delta = context
        .resource::<Time>()
        .expect("App installs Time")
        .delta()
        .as_secs_f32();
    let state = context
        .resource_mut::<GameState>()
        .expect("InvadersPlugin installs GameState");
    if state.outcome.is_some() {
        return;
    }
    state.enemy_fire_accumulator += delta;
    if state.enemy_fire_accumulator < ENEMY_FIRE_SECONDS {
        return;
    }
    state.enemy_fire_accumulator -= ENEMY_FIRE_SECONDS;
    if state.enemies_remaining == 0 {
        return;
    }
    let target_index = state.enemy_shot_cursor % state.enemies_remaining;
    state.enemy_shot_cursor = state.enemy_shot_cursor.wrapping_add(1);

    let shooter = {
        let enemies = context.query::<(&Enemy, &Transform)>();
        enemies
            .iter()
            .nth(target_index)
            .map(|(_, (_, transform))| transform.translation)
    };
    let Some(position) = shooter else {
        return;
    };
    spawn_bullet(context, false, Vec2::new(position.x, position.y + 1.0));
}

fn spawn_bullet(context: &mut SystemContext, player_owned: bool, position: Vec2) {
    let (image, collider) = {
        let images = context
            .resource::<BulletImages>()
            .expect("InvadersPlugin installs bullet images");
        if player_owned {
            (images.player.clone(), images.player_collider.clone())
        } else {
            (images.enemy.clone(), images.enemy_collider.clone())
        }
    };
    let bullet = context.spawn();
    let commands = context.commands();
    commands.insert(bullet, Bullet { player_owned });
    commands.insert(bullet, Sprite::from_image(image));
    commands.insert(bullet, collider);
    commands.insert(bullet, Transform::from_translation(position));
}

fn move_bullets(context: &mut SystemContext) {
    let delta = context
        .resource::<Time>()
        .expect("App installs Time")
        .delta()
        .as_secs_f32();
    let state = context
        .resource_mut::<GameState>()
        .expect("InvadersPlugin installs GameState");
    if state.outcome.is_some() {
        return;
    }
    state.despawn_bullets.clear();
    {
        let mut bullets = context.query_mut::<(&mut Bullet, &mut Transform, &mut Collider)>();
        for (entity, (bullet, transform, collider)) in bullets.iter_mut() {
            let previous_y = transform.translation.y;
            let direction = if bullet.player_owned { -1.0 } else { 1.0 };
            transform.translation.y += direction * BULLET_SPEED * delta;
            let current_y = transform.translation.y;
            // Cover the whole path of this tick so that fast bullets cannot skip a target.
            collider.shape = ColliderShape::Aabb(Aabb::new(
                Vec2::new(0.0, previous_y.min(current_y) - current_y),
                Vec2::new(1.0, previous_y.max(current_y) - current_y + 1.0),
            ));
            let offscreen = if bullet.player_owned {
                current_y < 1.0
            } else {
                current_y >= VIEW_SIZE.height as f32 - 1.0
            };
            if offscreen {
                state.despawn_bullets.push(entity);
            }
        }
    }
    if !state.despawn_bullets.is_empty() {
        let commands = context.commands();
        for &entity in &state.despawn_bullets {
            commands.despawn(entity);
        }
    }
}

fn resolve_hits(context: &mut SystemContext) {
    let state = context
        .resource_mut::<GameState>()
        .expect("InvadersPlugin installs GameState");
    let mut reader = context
        .message_reader::<CollisionEvent>()
        .expect("CollisionPlugin registers CollisionEvent messages");
    if state.outcome.is_some() {
        for _ in reader.read() {}
        return;
    }

    let bullets = context.query::<&Bullet>();
    let enemies = context.query::<&Enemy>();
    let players = context.query::<&Player>();
    state.hit_enemies.clear();
    state.despawn_bullets.clear();
    let mut player_hit = false;
    for event in reader.read() {
        let CollisionEvent::Started(pair, _) = event else {
            continue;
        };
        for (bullet_entity, target_entity) in [(pair.a, pair.b), (pair.b, pair.a)] {
            let Some(bullet) = bullets.get(bullet_entity) else {
                continue;
            };
            if state.despawn_bullets.contains(&bullet_entity) {
                break;
            }

            if bullet.player_owned {
                if enemies.get(target_entity).is_none() {
                    continue;
                }
                if !state.hit_enemies.contains(&target_entity) {
                    state.hit_enemies.push(target_entity);
                }
                state.despawn_bullets.push(bullet_entity);
                break;
            }
            if players.get(target_entity).is_some() {
                player_hit = true;
                state.despawn_bullets.push(bullet_entity);
                break;
            }
        }
    }

    state.enemies_remaining -= state.hit_enemies.len();
    state.score += state.hit_enemies.len() as u32;
    if player_hit {
        state.outcome = Some(Outcome::Lost);
    }
    let hit_count = state.hit_enemies.len();
    if hit_count > 0 || player_hit {
        state.hud_dirty = true;
    }
    if hit_count == 0 && !player_hit {
        return;
    }
    let commands = context.commands();
    for &entity in &state.despawn_bullets {
        commands.despawn(entity);
    }
    for &entity in &state.hit_enemies {
        commands.despawn(entity);
    }
}

fn update_outcome(context: &mut SystemContext) {
    let lost = context
        .query::<(&Enemy, &Transform)>()
        .iter()
        .any(|(_, (_, transform))| transform.translation.y >= PLAYER_Y - 1.0);
    let delta = context
        .resource::<Time>()
        .expect("App installs Time")
        .delta()
        .as_secs_f32();
    let should_exit = {
        let state = context
            .resource_mut::<GameState>()
            .expect("InvadersPlugin installs GameState");
        if state.outcome.is_none() {
            if lost {
                state.outcome = Some(Outcome::Lost);
            } else if state.enemies_remaining == 0 {
                state.outcome = Some(Outcome::Won);
            }
            if state.outcome.is_some() {
                state.hud_dirty = true;
            }
        }
        if state.outcome.is_some() {
            state.outcome_elapsed += delta;
        }
        state.outcome_elapsed >= 3.0
    };
    if should_exit {
        context
            .resource_mut::<AppExit>()
            .expect("App installs AppExit")
            .request();
    }
}

fn update_hud(context: &mut SystemContext) {
    let delta = context
        .resource::<Time>()
        .expect("App installs Time")
        .delta()
        .as_secs_f32();
    let state = context
        .resource_mut::<GameState>()
        .expect("InvadersPlugin installs GameState");
    state.fps_elapsed += delta;
    state.fps_frames = state.fps_frames.saturating_add(1);
    if state.fps_elapsed >= 0.5 {
        state.fps = (state.fps_frames as f32 / state.fps_elapsed).round() as u32;
        state.fps_elapsed = 0.0;
        state.fps_frames = 0;
        state.hud_dirty = true;
    }
    if !state.hud_dirty {
        return;
    }
    state.hud_dirty = false;
    let (score, outcome, fps) = (state.score, state.outcome, state.fps);
    let mut sprites = context.query_mut::<(&HudText, &mut TextSprite)>();
    for (_, (_, sprite)) in sprites.iter_mut() {
        update_hud_text(sprite, score, outcome, fps);
    }
}

fn update_hud_text(sprite: &mut TextSprite, score: u32, outcome: Option<Outcome>, fps: u32) {
    let (prefix, suffix) = match outcome {
        Some(Outcome::Won) => ("YOU WIN! SCORE ", "  |  Q QUIT"),
        Some(Outcome::Lost) => ("GAME OVER SCORE ", "  |  Q QUIT"),
        None => ("SCORE ", "  |  A/D MOVE  SPACE FIRE  Q QUIT"),
    };
    let mode = if cfg!(feature = "parallel") {
        "[PAR]"
    } else {
        "[SEQ]"
    };
    sprite.text = format!("{prefix}{score}{suffix}  |  FPS {fps} {mode}");
    sprite.update_cells_cache();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_app() -> App {
        let mut app = App::new();
        app.add_plugins(clione::clione_core::CorePlugins)
            .add_plugins(clione::DefaultRenderPlugin {
                output_frame_size: VIEW_SIZE,
            })
            .add_plugins(InputPlugin)
            .add_plugins(clione_collision::CollisionPlugin)
            .add_plugins(InvadersPlugin);
        app
    }

    fn key_press(key: char) -> InputEvent {
        InputEvent::Keyboard(KeyboardEvent {
            key: Key::Char(key),
            key_code: None,
            modifiers: KeyboardModifiers::default(),
            state: ButtonState::Pressed,
        })
    }

    #[test]
    fn movement_uses_keyboard_input() {
        let mut app = game_app();
        app.world_mut().send_message(key_press('d'));
        app.update();

        let players = app.world().query::<(&Player, &Transform)>();
        let (_, (_, player)) = players.iter().next().unwrap();
        assert_eq!(player.translation.x, 41.0);
    }

    #[test]
    fn invaders_move_proportionally_to_elapsed_time() {
        let mut app = game_app();
        app.update_with_delta(std::time::Duration::from_secs_f32(0.16));
        app.update_with_delta(std::time::Duration::from_secs_f32(0.16));

        let enemies = app.world().query::<(&Enemy, &Transform)>();
        let (_, (_, enemy)) = enemies.iter().next().unwrap();
        assert_eq!(enemy.translation.x, 17.0);
    }

    #[test]
    fn firing_spawns_a_bullet() {
        let mut app = game_app();
        app.world_mut().send_message(key_press(' '));
        app.update();

        let bullets = app.world().query::<&Bullet>();
        assert_eq!(bullets.iter().count(), 1);
    }

    #[test]
    fn q_requests_application_exit() {
        let mut app = game_app();
        app.world_mut().send_message(key_press('q'));
        app.update();

        assert!(app.world().resource::<AppExit>().unwrap().is_requested());
    }

    #[test]
    fn hud_uses_text_sprite_and_refreshes_when_score_changes() {
        let mut app = game_app();
        app.update_with_delta(std::time::Duration::ZERO);

        let hud = app.world().query::<(&HudText, &TextSprite)>();
        let (_, (_, sprite)) = hud.iter().next().unwrap();
        assert!(sprite.text.starts_with("SCORE 0  |  A/D MOVE"));
        assert!(sprite.text.contains("FPS 0"));
        assert!(sprite.text.ends_with(if cfg!(feature = "parallel") {
            "[PAR]"
        } else {
            "[SEQ]"
        }));
        assert!(sprite.cells_cache.is_some());

        let state = app.world_mut().resource_mut::<GameState>().unwrap();
        state.score = 12;
        state.hud_dirty = true;
        app.update_with_delta(std::time::Duration::ZERO);

        let hud = app.world().query::<(&HudText, &TextSprite)>();
        let (_, (_, sprite)) = hud.iter().next().unwrap();
        assert!(sprite.text.starts_with("SCORE 12 "));
    }

    #[test]
    fn fps_is_refreshed_in_the_hud() {
        let mut app = game_app();
        app.update_with_delta(std::time::Duration::from_secs_f32(0.6));

        let state = app.world().resource::<GameState>().unwrap();
        assert!(state.fps > 0);
        let hud = app.world().query::<(&HudText, &TextSprite)>();
        let (_, (_, sprite)) = hud.iter().next().unwrap();
        assert!(sprite.text.contains(&format!("FPS {}", state.fps)));
    }

    #[test]
    fn invaders_fire_enemy_bullets() {
        let mut app = game_app();
        app.update_with_delta(std::time::Duration::from_secs_f32(ENEMY_FIRE_SECONDS));

        let bullets = app.world().query::<&Bullet>();
        let (_, bullet) = bullets.iter().next().unwrap();
        assert!(!bullet.player_owned);
    }

    #[test]
    fn player_bullet_destroys_an_invader() {
        let mut app = game_app();
        let bullet = app.world_mut().spawn();
        app.world_mut()
            .insert(bullet, Bullet { player_owned: true });
        app.world_mut().insert(bullet, bullet_collider());
        app.world_mut()
            .insert(bullet, Transform::from_translation(Vec2::new(16.0, 5.0)));

        app.update_with_delta(std::time::Duration::ZERO);

        let state = app.world().resource::<GameState>().unwrap();
        assert_eq!(state.score, 1);
        assert_eq!(state.enemies_remaining, ENEMY_COUNT - 1);
    }

    #[test]
    fn fast_player_bullet_hits_between_ticks() {
        let mut app = game_app();
        let bullet = app.world_mut().spawn();
        app.world_mut()
            .insert(bullet, Bullet { player_owned: true });
        app.world_mut().insert(bullet, bullet_collider());
        app.world_mut()
            .insert(bullet, Transform::from_translation(Vec2::new(16.0, 6.0)));

        app.update_with_delta(std::time::Duration::from_secs_f32(1.0 / BULLET_SPEED));

        let state = app.world().resource::<GameState>().unwrap();
        assert_eq!(state.score, 1);
        assert_eq!(state.enemies_remaining, ENEMY_COUNT - 1);
    }

    #[test]
    fn enemy_bullet_ends_the_game_on_player_hit() {
        let mut app = game_app();
        let bullet = app.world_mut().spawn();
        app.world_mut().insert(
            bullet,
            Bullet {
                player_owned: false,
            },
        );
        app.world_mut().insert(bullet, bullet_collider());
        app.world_mut().insert(
            bullet,
            Transform::from_translation(Vec2::new(40.0, PLAYER_Y)),
        );

        app.update_with_delta(std::time::Duration::ZERO);

        let state = app.world().resource::<GameState>().unwrap();
        assert!(matches!(state.outcome, Some(Outcome::Lost)));
    }
}
