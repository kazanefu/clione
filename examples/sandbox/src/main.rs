use clione::{clione_render::Camera, from_ron, prelude::*};

const VIEW_SIZE: Size = Size::new(80, 24);
const PLAYER_Y: f32 = 21.0;
const ENEMY_ROWS: usize = 3;
const ENEMY_COLUMNS: usize = 6;
const ENEMY_COUNT: usize = ENEMY_ROWS * ENEMY_COLUMNS;
const ENEMY_STEP_SECONDS: f32 = 0.32;
const BULLET_STEP_SECONDS: f32 = 0.07;
const FIRE_COOLDOWN_SECONDS: f32 = 0.22;
const ENEMY_FIRE_SECONDS: f32 = 1.15;
const MAX_ACTIVE_BULLETS: usize = 128;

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
struct Enemy {
    row: usize,
}
struct Bullet {
    direction: f32,
    player_owned: bool,
    previous_y: f32,
}
struct BulletImages {
    player: Handle<ImageSource>,
    enemy: Handle<ImageSource>,
}

#[derive(Clone, Copy)]
enum Outcome {
    Won,
    Lost,
}

struct GameState {
    score: u32,
    enemy_direction: f32,
    enemy_left: f32,
    enemy_right: f32,
    // Keep fractional time between ticks so discrete movement isn't tied to update frequency.
    enemy_step_accumulator: f32,
    enemy_fire_accumulator: f32,
    enemy_shot_cursor: usize,
    bullet_step_accumulator: f32,
    fire_cooldown: f32,
    enemies_remaining: usize,
    enemies_per_row: [usize; ENEMY_ROWS],
    collision_pending: bool,
    hud_dirty: bool,
    hit_enemies: Vec<(Entity, usize)>,
    despawn_bullets: Vec<Entity>,
    outcome: Option<Outcome>,
    outcome_elapsed: f32,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            score: 0,
            enemy_direction: 1.0,
            enemy_left: 16.0,
            enemy_right: 56.0,
            enemy_step_accumulator: 0.0,
            enemy_fire_accumulator: 0.0,
            enemy_shot_cursor: 0,
            bullet_step_accumulator: 0.0,
            fire_cooldown: 0.0,
            enemies_remaining: ENEMY_COUNT,
            enemies_per_row: [ENEMY_COLUMNS; ENEMY_ROWS],
            collision_pending: false,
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
        let player_image = from_ron(PLAYER_IMAGESOURCE);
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
        let (player_image, enemy_image, bullet_images) = {
            let assets = app
                .world_mut()
                .resource_mut::<Assets<&'static str, ImageSource>>()
                .expect("DefaultPlugin installs image assets");
            assets.insert("invaders-player", player_image.unwrap());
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
        update_hud_text(&mut hud_text, 0, None);
        world.insert(hud, HudText);
        world.insert(hud, hud_text);
        world.insert(hud, Transform::default());

        let player = world.spawn();
        world.insert(player, Player);
        world.insert(
            player,
            Sprite::from_image(player_image).with_center(Vec2::new(1.0, 0.0)),
        );
        world.insert(
            player,
            Transform::from_translation(Vec2::new(40.0, PLAYER_Y)),
        );

        for row in 0..ENEMY_ROWS {
            for column in 0..ENEMY_COLUMNS {
                let enemy = world.spawn();
                world.insert(enemy, Enemy { row });
                world.insert(enemy, Sprite::from_image(enemy_image.clone()));
                world.insert(
                    enemy,
                    Transform::from_translation(Vec2::new(
                        16.0 + column as f32 * 8.0,
                        3.0 + row as f32 * 2.0,
                    )),
                );
            }
        }

        struct SimulationSet;
        struct HudSet;
        impl SystemSet for SimulationSet {}
        impl SystemSet for HudSet {}

        app.insert_resource(GameState::default())
            .insert_resource(bullet_images);
        app.add_set_dependency(SimulationSet, HudSet)
            .expect("simulation and HUD sets must have an acyclic order");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, player_input)
            .expect("player input system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, move_invaders)
            .expect("invader movement system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, fire_invaders)
            .expect("invader firing system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, move_bullets)
            .expect("bullet movement system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, resolve_hits)
            .expect("hit resolution system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, SimulationSet, update_outcome)
            .expect("outcome system must be registered once");
        app.add_systems_in_set(ScheduleStage::Update, HudSet, update_hud)
            .expect("HUD system must be registered once");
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
        if active && (dx != 0 || can_fire) {
            state.collision_pending = true;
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
        let bullet_image = context
            .resource::<BulletImages>()
            .expect("InvadersPlugin installs the bullet image")
            .player
            .clone();
        let bullet = context.spawn();
        let commands = context.commands();
        commands.insert(
            bullet,
            Bullet {
                direction: -1.0,
                player_owned: true,
                previous_y: PLAYER_Y - 1.0,
            },
        );
        commands.insert(bullet, Sprite::from_image(bullet_image));
        commands.insert(
            bullet,
            Transform::from_translation(Vec2::new(x, PLAYER_Y - 1.0)),
        );
    }
}

fn move_invaders(context: &mut SystemContext) {
    let delta = context
        .resource::<Time>()
        .expect("App installs Time")
        .delta()
        .as_secs_f32();
    let (horizontal_delta, drop_count) = {
        let state = context
            .resource_mut::<GameState>()
            .expect("InvadersPlugin installs GameState");
        if state.outcome.is_some() {
            return;
        }
        state.enemy_step_accumulator += delta;
        if state.enemy_step_accumulator < ENEMY_STEP_SECONDS {
            return;
        }
        let mut horizontal_delta = 0.0;
        let mut drop_count = 0;
        while state.enemy_step_accumulator >= ENEMY_STEP_SECONDS {
            state.enemy_step_accumulator -= ENEMY_STEP_SECONDS;
            state.collision_pending = true;

            let at_edge = (state.enemy_direction > 0.0
                && state.enemy_right + 1.0 >= VIEW_SIZE.width as f32 - 2.0)
                || (state.enemy_direction < 0.0 && state.enemy_left - 1.0 <= 1.0);
            if at_edge {
                state.enemy_direction = -state.enemy_direction;
                drop_count += 1;
            } else {
                state.enemy_left += state.enemy_direction;
                state.enemy_right += state.enemy_direction;
                horizontal_delta += state.enemy_direction;
            }
        }
        (horizontal_delta, drop_count)
    };

    {
        let mut enemies = context.query_mut::<(&Enemy, &mut Transform)>();
        for (_, (_, transform)) in enemies.iter_mut() {
            transform.translation.x += horizontal_delta;
            transform.translation.y += drop_count as f32;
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
    state.collision_pending = true;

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
    let image = context
        .resource::<BulletImages>()
        .expect("InvadersPlugin installs bullet images")
        .enemy
        .clone();
    let bullet = context.spawn();
    let commands = context.commands();
    commands.insert(
        bullet,
        Bullet {
            direction: 1.0,
            player_owned: false,
            previous_y: position.y + 1.0,
        },
    );
    commands.insert(bullet, Sprite::from_image(image));
    commands.insert(
        bullet,
        Transform::from_translation(Vec2::new(position.x, position.y + 1.0)),
    );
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
    state.bullet_step_accumulator += delta;
    let steps = (state.bullet_step_accumulator / BULLET_STEP_SECONDS) as u32;
    state.bullet_step_accumulator -= steps as f32 * BULLET_STEP_SECONDS;
    if steps == 0 {
        return;
    }

    state.collision_pending = true;
    state.despawn_bullets.clear();
    {
        let mut bullets = context.query_mut::<(&mut Bullet, &mut Transform)>();
        for (entity, (bullet, transform)) in bullets.iter_mut() {
            bullet.previous_y = transform.translation.y;
            transform.translation.y += bullet.direction * steps as f32;
            let offscreen = if bullet.player_owned {
                transform.translation.y < 1.0
            } else {
                transform.translation.y >= VIEW_SIZE.height as f32 - 1.0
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
    let should_check = state.collision_pending && state.outcome.is_none();
    state.collision_pending = false;
    state.hit_enemies.clear();
    state.despawn_bullets.clear();
    if !should_check {
        return;
    }

    let bullets = context.query::<(&Bullet, &Transform)>();
    let enemies = context.query::<(&Enemy, &Transform)>();
    let players = context.query::<(&Player, &Transform)>();
    let mut player_hit = false;
    for (bullet_entity, (bullet, transform)) in bullets.iter() {
        let x = transform.translation.x.round() as i32;
        let current_y = transform.translation.y.round() as i32;
        let previous_y = bullet.previous_y.round() as i32;
        let min_y = previous_y.min(current_y);
        let max_y = previous_y.max(current_y);

        if bullet.player_owned {
            for (enemy_entity, (enemy, enemy_transform)) in enemies.iter() {
                let enemy_x = enemy_transform.translation.x.round() as i32;
                let enemy_y = enemy_transform.translation.y.round() as i32;
                if enemy_x != x || enemy_y < min_y || enemy_y > max_y {
                    continue;
                }
                let already_hit = state
                    .hit_enemies
                    .iter()
                    .any(|(hit_entity, _)| *hit_entity == enemy_entity);
                if !already_hit {
                    state.hit_enemies.push((enemy_entity, enemy.row));
                    state.despawn_bullets.push(bullet_entity);
                    break;
                }
            }
        } else {
            for (_, (_, player_transform)) in players.iter() {
                let player_x = player_transform.translation.x.round() as i32;
                let player_y = player_transform.translation.y.round() as i32;
                if player_x == x && player_y >= min_y && player_y <= max_y {
                    player_hit = true;
                    state.despawn_bullets.push(bullet_entity);
                    break;
                }
            }
        }
    }

    for &(_, row) in &state.hit_enemies {
        state.enemies_per_row[row] -= 1;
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
    for &(entity, _) in &state.hit_enemies {
        commands.despawn(entity);
    }
}

fn update_outcome(context: &mut SystemContext) {
    let (enemies_remaining, lost) = {
        let enemies = context.query::<(&Enemy, &Transform)>();
        let mut enemies_remaining = false;
        let mut lost = false;
        for (_, (_, transform)) in enemies.iter() {
            enemies_remaining = true;
            lost |= transform.translation.y >= PLAYER_Y - 1.0;
        }
        (enemies_remaining, lost)
    };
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
            } else if !enemies_remaining {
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
    let state = context
        .resource_mut::<GameState>()
        .expect("InvadersPlugin installs GameState");
    if !state.hud_dirty {
        return;
    }
    state.hud_dirty = false;
    let (score, outcome) = (state.score, state.outcome);
    let mut sprites = context.query_mut::<(&HudText, &mut TextSprite)>();
    for (_, (_, sprite)) in sprites.iter_mut() {
        update_hud_text(sprite, score, outcome);
    }
}

fn update_hud_text(sprite: &mut TextSprite, score: u32, outcome: Option<Outcome>) {
    let (prefix, suffix) = match outcome {
        Some(Outcome::Won) => ("YOU WIN! SCORE ", "  |  Q: QUIT"),
        Some(Outcome::Lost) => ("GAME OVER  SCORE ", "  |  Q: QUIT"),
        None => ("SCORE ", "  |  A/D OR ARROWS: MOVE  SPACE: FIRE  Q: QUIT"),
    };
    sprite.text.clear();
    sprite.text.push_str(prefix);
    let mut digits = [0u8; 10];
    let mut first_digit = digits.len();
    let mut remaining = score;
    loop {
        first_digit -= 1;
        digits[first_digit] = b'0' + (remaining % 10) as u8;
        remaining /= 10;
        if remaining == 0 {
            break;
        }
    }
    for &digit in &digits[first_digit..] {
        sprite.text.push(char::from(digit));
    }
    sprite.text.push_str(suffix);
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
    fn invaders_consume_all_elapsed_movement_steps() {
        let mut app = game_app();
        app.update_with_delta(std::time::Duration::from_secs_f32(ENEMY_STEP_SECONDS * 2.0));

        let enemies = app.world().query::<(&Enemy, &Transform)>();
        let (_, (_, enemy)) = enemies.iter().next().unwrap();
        assert_eq!(enemy.translation.x, 18.0);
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
        assert_eq!(
            sprite.text,
            "SCORE 0  |  A/D OR ARROWS: MOVE  SPACE: FIRE  Q: QUIT"
        );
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
    fn invaders_fire_downward_bullets() {
        let mut app = game_app();
        app.update_with_delta(std::time::Duration::from_secs_f32(ENEMY_FIRE_SECONDS));

        let bullets = app.world().query::<&Bullet>();
        let (_, bullet) = bullets.iter().next().unwrap();
        assert!(!bullet.player_owned);
        assert_eq!(bullet.direction, 1.0);
    }

    #[test]
    fn player_bullet_destroys_an_invader() {
        let mut app = game_app();
        let bullet = app.world_mut().spawn();
        app.world_mut().insert(
            bullet,
            Bullet {
                direction: -1.0,
                player_owned: true,
                previous_y: 5.0,
            },
        );
        app.world_mut()
            .insert(bullet, Transform::from_translation(Vec2::new(16.0, 5.0)));
        app.world_mut()
            .resource_mut::<GameState>()
            .unwrap()
            .collision_pending = true;

        app.update_with_delta(std::time::Duration::ZERO);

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
                direction: 1.0,
                player_owned: false,
                previous_y: PLAYER_Y,
            },
        );
        app.world_mut().insert(
            bullet,
            Transform::from_translation(Vec2::new(40.0, PLAYER_Y)),
        );
        app.world_mut()
            .resource_mut::<GameState>()
            .unwrap()
            .collision_pending = true;

        app.update_with_delta(std::time::Duration::ZERO);

        let state = app.world().resource::<GameState>().unwrap();
        assert!(matches!(state.outcome, Some(Outcome::Lost)));
    }
}
