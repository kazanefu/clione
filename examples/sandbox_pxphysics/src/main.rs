//! Interactive demo of `clione_pxphysics`, the mouse, and pixel graphics.
//!
//! Run with `cargo run --release -p sandbox_pxphysics`.

use std::{process::ExitCode, time::Duration};

use clione::{RenderSpritesSet, clione_render::Camera, prelude::*, terminal_size};
use clione_pxphysics::{
    Explosion, MaterialId, Materials, PixelDrawSet, PixelPhysicsPlugin, PixelView, PixelWorld,
    standard::*,
};

const WORLD_WIDTH: u32 = 480;
const WORLD_HEIGHT: u32 = 200;
const PLAYER_SIZE: Vec2 = Vec2::new(3.0, 5.0);
const PLAYER_COLOR: Color = Color::rgb(255, 230, 120);
const SKY: Color = Color::rgb(14, 16, 26);
const MAX_BRUSH: i32 = 12;
/// The materials selected with the number keys and the wheel.
const PALETTE: [MaterialId; 10] = [
    SAND,
    WATER,
    OIL,
    LAVA,
    ACID,
    FIRE,
    GUNPOWDER,
    WOOD,
    STONE,
    FLAMMABLE_GAS,
];
const HELP: &str = "A/D 移動  W/Space ジャンプ  左 描く  右 消す  E 爆発  1-0/ホイール 物質  \
                    [ ] 太さ  P 停止  R やり直し  Q 終了";

struct Player {
    position: Vec2,
    velocity: Vec2,
    on_ground: bool,
}

struct Brush {
    selected: usize,
    radius: i32,
}

/// A line of text at the top of the screen, identified by its index.
struct StatusLine(usize);

struct DemoPlugin {
    view: Size,
}

fn main() -> ExitCode {
    let view = match terminal_size() {
        Ok(size) => size,
        Err(error) => {
            eprintln!("Cannot determine the size of the terminal: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: view,
    })
    .add_plugins(DemoPlugin { view });
    app.run();
    ExitCode::SUCCESS
}

impl Plugin for DemoPlugin {
    fn build(&self, app: &mut App) {
        let mut fixed_time = FixedTime::new(Duration::from_micros(16_667));
        fixed_time.set_max_steps(Some(4));
        app.insert_resource(fixed_time)
            .insert_resource(InputSettings::game())
            .insert_resource(Brush {
                selected: 0,
                radius: 3,
            })
            .add_plugins(FrameResizePlugin::default())
            .add_plugins(PixelPhysicsPlugin);

        let world = app.world_mut();
        let camera = world.spawn();
        world.insert(
            camera,
            Camera {
                target_rect: Rect::new(Vec2i::new(0, 0), self.view),
                ..Default::default()
            },
        );
        world.insert(camera, Transform::default());

        let terrain = world.spawn();
        world.insert(terrain, create_terrain());
        world.insert(terrain, PixelView::default());
        world.insert(terrain, PixelCanvas::new(canvas_size(self.view)));
        world.insert(terrain, Transform::default());
        world.insert(terrain, new_player());

        for index in 0..2 {
            let line = world.spawn();
            let mut text = TextSprite::new(if index == 0 { HELP } else { "" });
            text.priority = 1;
            text.foreground_color = Color::rgb(230, 230, 235);
            text.background_color = Color::rgb(30, 32, 44);
            text.update_cells_cache();
            world.insert(line, text);
            world.insert(line, StatusLine(index));
            world.insert(
                line,
                Transform::from_translation(Vec2::new(0.0, index as f32)),
            );
        }

        app.add_systems(ScheduleStage::Update, quit)
            .add_systems(ScheduleStage::Update, resize_canvas)
            .add_systems(ScheduleStage::Update, select_brush)
            .add_systems(ScheduleStage::Update, use_brush)
            .add_systems(ScheduleStage::Update, update_status)
            .add_systems(ScheduleStage::FixedUpdate, move_player);
        app.add_set_dependency(PixelDrawSet, DrawActorsSet)
            .and_then(|app| app.add_set_dependency(DrawActorsSet, RenderSpritesSet))
            .expect("the drawing order has no cycle");
        app.add_systems_in_set(ScheduleStage::RenderPrepare, DrawActorsSet, draw_actors)
            .expect("the system is added once");
    }
}

/// Draws into the canvas after the terrain.
struct DrawActorsSet;

impl SystemSet for DrawActorsSet {}

fn canvas_size(view: Size) -> Size {
    Size::new(view.width, view.height.saturating_mul(2))
}

fn new_player() -> Player {
    Player {
        position: Vec2::new(40.0, 40.0),
        velocity: Vec2::ZERO,
        on_ground: false,
    }
}

fn create_terrain() -> PixelWorld {
    let mut materials = Materials::standard();
    materials
        .get_mut(EMPTY)
        .expect("the empty material always exists")
        .color = SKY;
    let mut world = PixelWorld::new(WORLD_WIDTH, WORLD_HEIGHT, materials, 1);
    let bottom = WORLD_HEIGHT as i32 - 1;
    for x in 0..WORLD_WIDTH as i32 {
        let wave = (x as f32 * 0.03).sin() * 9.0 + (x as f32 * 0.11).sin() * 3.0;
        let surface = 80 + wave as i32;
        world.fill_rect(Vec2i::new(x, surface), Vec2i::new(x, bottom), STONE);
        world.fill_rect(Vec2i::new(x, surface), Vec2i::new(x, surface + 4), SAND);
    }
    // Caves with different contents.
    for (index, content) in [WATER, OIL, LAVA, ACID, GUNPOWDER, WATER]
        .into_iter()
        .enumerate()
    {
        let center = Vec2i::new(70 + 75 * index as i32, 130);
        world.fill_circle(center, 20, EMPTY);
        world.fill_rect(
            center + Vec2i::new(-14, 4),
            center + Vec2i::new(14, 12),
            content,
        );
    }
    for x in (100..460).step_by(90) {
        world.fill_rect(Vec2i::new(x, 45), Vec2i::new(x + 30, 47), WOOD);
        world.fill_rect(Vec2i::new(x, 47), Vec2i::new(x + 1, 90), WOOD);
        world.fill_rect(Vec2i::new(x + 29, 47), Vec2i::new(x + 30, 90), WOOD);
    }
    world
}

fn quit(context: &mut SystemContext) {
    let input = context.resource::<KeyboardInput>().unwrap();
    if input.quit_requested() || input.just_pressed(Key::Char('q')) {
        context.resource_mut::<AppExit>().unwrap().request();
    }
}

fn resize_canvas(context: &mut SystemContext) {
    let frame_size = context.resource::<OutputFrame>().unwrap().frame.size();
    let mut canvases = context.query_mut::<&mut PixelCanvas>();
    for (_, canvas) in canvases.iter_mut() {
        if canvas.pixel_size() != canvas_size(frame_size) {
            canvas.resize(canvas_size(frame_size));
        }
    }
}

fn select_brush(context: &mut SystemContext) {
    let input = context.resource::<KeyboardInput>().unwrap();
    let scroll = context.resource::<MouseInput>().unwrap().scroll().y;
    let brush = context.resource_mut::<Brush>().unwrap();
    for (index, digit) in ('1'..='9').chain(['0']).enumerate() {
        if input.just_pressed(Key::Char(digit)) {
            brush.selected = index;
        }
    }
    let count = PALETTE.len() as i32;
    brush.selected = (brush.selected as i32 + scroll).rem_euclid(count) as usize;
    if input.just_pressed(Key::Char('[')) {
        brush.radius = (brush.radius - 1).max(0);
    }
    if input.just_pressed(Key::Char(']')) {
        brush.radius = (brush.radius + 1).min(MAX_BRUSH);
    }
}

/// Returns the world pixel under the mouse.
fn mouse_target(mouse: &MouseInput, view: PixelView) -> Option<Vec2i> {
    // A cell shows two pixels, one above the other.
    mouse
        .position()
        .map(|cell| view.0 + Vec2i::new(cell.x, cell.y * 2))
}

fn use_brush(context: &mut SystemContext) {
    let input = context.resource::<KeyboardInput>().unwrap();
    let mouse = context.resource::<MouseInput>().unwrap();
    let brush = context.resource::<Brush>().unwrap();
    let mut terrains = context.query_mut::<(&mut PixelWorld, &PixelView, &mut Player)>();
    for (_, (world, view, player)) in terrains.iter_mut() {
        if input.just_pressed(Key::Char('r')) {
            *world = create_terrain();
            *player = new_player();
        }
        if input.just_pressed(Key::Char('p')) {
            world.paused = !world.paused;
        }
        let Some(target) = mouse_target(mouse, *view) else {
            continue;
        };
        if mouse.pressed(MouseButton::Left) {
            world.fill_circle(target, brush.radius as u32, PALETTE[brush.selected]);
        }
        if mouse.pressed(MouseButton::Right) {
            world.fill_circle(target, brush.radius as u32, EMPTY);
        }
        if mouse.just_released(MouseButton::Right) {
            world.collapse_fragments(target, MAX_BRUSH as u32 * 2);
        }
        if input.just_pressed(Key::Char('e')) {
            world.explode(Explosion::new(target, 12, 70.0).with_fire(FIRE));
        }
    }
}

fn move_player(context: &mut SystemContext) {
    let input = context.resource::<KeyboardInput>().unwrap();
    let pressed = |character| input.pressed(Key::Char(character));
    let mut players = context.query_mut::<(&PixelWorld, &mut Player)>();
    for (_, (world, player)) in players.iter_mut() {
        let direction = f32::from(i8::from(pressed('d')) - i8::from(pressed('a')));
        player.velocity.x = direction * 0.9;
        player.velocity.y = (player.velocity.y + 0.09).min(3.0);
        if player.on_ground && (pressed('w') || pressed(' ')) {
            player.velocity.y = -1.9;
        }
        let result = world.move_box(player.position, PLAYER_SIZE, player.velocity, 2);
        player.position = result.position;
        player.on_ground = result.hit_y && player.velocity.y > 0.0;
        if result.hit_y {
            player.velocity.y = 0.0;
        }
    }
}

fn draw_actors(context: &mut SystemContext) {
    let mouse = context.resource::<MouseInput>().unwrap();
    let brush = context.resource::<Brush>().unwrap();
    let mut terrains =
        context.query_mut::<(&PixelWorld, &mut PixelView, &Player, &mut PixelCanvas)>();
    for (_, (world, view, player, canvas)) in terrains.iter_mut() {
        let size = canvas.pixel_size();
        let position = Vec2i::new(
            player.position.x.round() as i32,
            player.position.y.round() as i32,
        );
        canvas.fill_rect(
            position - view.0,
            Size::new(PLAYER_SIZE.x as u16, PLAYER_SIZE.y as u16),
            PLAYER_COLOR,
        );
        if let Some(target) = mouse_target(mouse, *view) {
            let center = target - view.0;
            let distance = brush.radius + 1;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let offset = Vec2i::new(dx * distance, dy * distance);
                canvas.set(center + offset, Color::rgb(255, 255, 255));
            }
        }
        // The terrain is drawn with the new view in the next frame.
        let follow = |position: i32, visible: u16, total: u32| {
            let max = (total as i32 - i32::from(visible)).max(0);
            (position - i32::from(visible) / 2).clamp(0, max)
        };
        view.0 = Vec2i::new(
            follow(position.x, size.width, world.width()),
            follow(position.y, size.height, world.height()),
        );
    }
}

fn update_status(context: &mut SystemContext) {
    let brush = context.resource::<Brush>().unwrap();
    let mut status = String::new();
    for (_, world) in context.query::<&PixelWorld>().iter() {
        let material = world.materials().get(PALETTE[brush.selected]);
        status = format!(
            "{}  太さ {}{}",
            material.map_or("", |material| &material.name),
            brush.radius,
            if world.paused { "  [停止中]" } else { "" }
        );
    }
    let mut lines = context.query_mut::<(&StatusLine, &mut TextSprite)>();
    for (_, (line, text)) in lines.iter_mut() {
        if line.0 == 1 && text.text != status {
            text.text.clone_from(&status);
            text.update_cells_cache();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: Size = Size::new(100, 30);
    const STEP: Duration = Duration::from_micros(16_667);

    fn demo_app() -> App {
        let mut app = App::new();
        app.add_plugins(clione::clione_core::CorePlugins)
            .add_plugins(clione::DefaultRenderPlugin {
                output_frame_size: VIEW,
            })
            .add_plugins(InputPlugin)
            .add_plugins(DemoPlugin { view: VIEW });
        app.update_with_delta(STEP);
        app
    }

    fn terrain(app: &App) -> &PixelWorld {
        app.world().query::<&PixelWorld>().iter().next().unwrap().1
    }

    fn mouse(app: &mut App, x: i32, y: i32, kind: MouseEventKind) {
        app.world_mut().send_message(InputEvent::Mouse(MouseEvent {
            position: Vec2i::new(x, y),
            kind,
            modifiers: KeyboardModifiers::default(),
        }));
    }

    #[test]
    fn mouse_draws_the_selected_material() {
        let mut app = demo_app();
        let before = terrain(&app).count(WATER);
        mouse(&mut app, 10, 5, MouseEventKind::Scrolled(Vec2i::new(0, 1)));
        mouse(&mut app, 10, 5, MouseEventKind::Pressed(MouseButton::Left));
        app.update_with_delta(STEP);
        assert!(terrain(&app).count(WATER) > before);
    }

    #[test]
    fn player_lands_on_the_ground_and_is_visible() {
        let mut app = demo_app();
        for _ in 0..300 {
            app.update_with_delta(STEP);
        }
        let query = app.world().query::<(&PixelWorld, &Player)>();
        let (_, (_, player)) = query.iter().next().unwrap();
        assert!(player.on_ground);
        let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
        assert!(
            frame
                .cells()
                .iter()
                .any(|cell| cell.foreground == PLAYER_COLOR)
        );
    }

    #[test]
    fn everything_follows_the_terminal_size() {
        let mut app = demo_app();
        let size = Size::new(60, 20);
        app.world_mut().send_message(InputEvent::Resize(size));
        app.update_with_delta(STEP);
        let frame = &app.world().resource::<OutputFrame>().unwrap().frame;
        assert_eq!(frame.size(), size);
        assert!(frame.cells().iter().all(|cell| cell.glyph.is_some()));
    }
}
