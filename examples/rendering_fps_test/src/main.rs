//! Measures the speed of rendering when every cell of a large frame changes.
//!
//! Run with `cargo run --release -p rendering_fps_test` in a terminal that can show many
//! cells. Press Ctrl-C to quit; the average number of frames per second is then printed.

use std::collections::HashSet;

use clione::{clione_render::Camera, prelude::*};

const OUTPUT_FRAME_SIZE: Size = Size::new(2560, 1440);
const UI_LAYER: Layer = Layer(1);

/// A copy of `clione::DefaultPlugin`, so that single plugins can be left out when
/// measuring.
pub struct DefaultPlugin {
    /// The size of the output frame in cells.
    pub output_frame_size: Size,
}

impl Plugin for DefaultPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(clione::clione_core::CorePlugins)
            .add_plugins(clione::clione_render::DefaultRenderPlugin {
                output_frame_size: self.output_frame_size,
            })
            .add_plugins(clione::clione_collision::CollisionPlugin)
            .add_plugins(clione::clione_input::InputPlugin)
            .add_plugins(clione::clione_terminal::TerminalInputPlugin);
        app.add_plugins(clione::clione_terminal::TerminalRenderPlugin);
        // The terminal is written on another thread. Wait for it, so that the frame
        // rate includes the writing.
        app.add_systems(ScheduleStage::Render, |ctx: &mut SystemContext| {
            ctx.resource::<TerminalOutput>().unwrap().flush();
        });
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: OUTPUT_FRAME_SIZE,
    })
    .add_systems(ScheduleStage::Startup, setup)
    .add_systems(ScheduleStage::Update, handle_exit)
    .add_systems(ScheduleStage::Update, switch_background_active_state)
    .insert_resource(AverageFps {
        total_frames: 0,
        total_time: Duration::ZERO,
    })
    .add_systems(ScheduleStage::Update, update_fps_view)
    .add_exit_hook(|world| {
        println!("{}", world.resource::<AverageFps>().unwrap().average());
    })
    .run();
}

struct Background;
use std::time::Duration;
struct FpsView {
    update_duration: Duration,
    elapsed_time: Duration,
}
struct AverageFps {
    total_frames: u32,
    total_time: Duration,
}
impl AverageFps {
    fn update(&mut self, delta_time: Duration) {
        self.total_frames += 1;
        self.total_time += delta_time;
    }
    fn average(&self) -> f32 {
        if self.total_time.as_secs_f32() > 0.0 {
            self.total_frames as f32 / self.total_time.as_secs_f32()
        } else {
            0.0
        }
    }
}

fn setup(ctx: &mut SystemContext) {
    let commands = ctx.commands();

    let main_camera_entity = ctx.spawn();
    let main_camera = Camera {
        target_rect: Rect {
            min: Vec2i { x: 0, y: 0 },
            size: OUTPUT_FRAME_SIZE,
        },
        layer: HashSet::from([Layer::default()]),
        order: 0,
        ..Default::default()
    };
    commands.insert(main_camera_entity, main_camera);
    commands.insert(main_camera_entity, Transform::from_translation(Vec2::ZERO));

    let ui_camera_entity = ctx.spawn();
    let ui_camera = Camera {
        target_rect: Rect {
            min: Vec2i { x: 0, y: 0 },
            size: OUTPUT_FRAME_SIZE,
        },
        layer: HashSet::from([UI_LAYER]),
        order: 1,
        ..Default::default()
    };
    commands.insert(ui_camera_entity, ui_camera);
    commands.insert(ui_camera_entity, Transform::from_translation(Vec2::ZERO));

    let fps_view_entity = ctx.spawn();
    let mut fps_view_sprite = TextSprite::new("FPS: ");
    fps_view_sprite.layer = UI_LAYER;
    fps_view_sprite.background_color = Color::Transparent;
    fps_view_sprite.foreground_color = Color::Indexed(2);
    fps_view_sprite.update_cells_cache();
    commands.insert(fps_view_entity, fps_view_sprite);
    commands.insert(
        fps_view_entity,
        Transform::from_translation(Vec2::new(10.0, 10.0)),
    );
    commands.insert(
        fps_view_entity,
        FpsView {
            update_duration: Duration::from_secs_f32(0.1),
            elapsed_time: Duration::ZERO,
        },
    );

    let background_entity = ctx.spawn();
    let background_sprite = CellsSprite {
        size: OUTPUT_FRAME_SIZE,
        center: Vec2::ZERO,
        cells: vec![
            Cell::new('#').background(Color::Indexed(1));
            OUTPUT_FRAME_SIZE.width as usize * OUTPUT_FRAME_SIZE.height as usize
        ],
        priority: 0,
        layer: Layer::default(),
        active: true,
    };
    commands.insert(background_entity, background_sprite);
    commands.insert(background_entity, Transform::from_translation(Vec2::ZERO));
    commands.insert(background_entity, Background);
}

/// Toggles the background in every tick, forcing all cells to be redrawn.
fn switch_background_active_state(ctx: &mut SystemContext) {
    let mut query = ctx.query_mut::<(&mut CellsSprite, With<Background>)>();
    for (_, (s, _)) in query.iter_mut() {
        s.active = !s.active;
    }
}

use std::fmt::Write;
fn update_fps_view(ctx: &mut SystemContext) {
    let delta_time = ctx.resource::<Time>().unwrap().delta();
    let average_fps = ctx.resource_mut::<AverageFps>().unwrap();
    average_fps.update(delta_time);
    let mut query = ctx.query_mut::<(&mut FpsView, &mut TextSprite)>();
    for (_, (fps_view, text_sprite)) in query.iter_mut() {
        fps_view.elapsed_time += delta_time;
        if fps_view.elapsed_time >= fps_view.update_duration {
            let fps = 1.0 / delta_time.as_secs_f32();
            text_sprite.text.clear();
            write!(text_sprite.text, "FPS: {:.2}", fps).unwrap();
            text_sprite.update_cells_cache();
            fps_view.elapsed_time = Duration::ZERO;
        }
    }
}

fn handle_exit(ctx: &mut SystemContext) {
    let ctrl_c_pressed = ctx.resource::<KeyboardInput>().unwrap().quit_requested();
    if ctrl_c_pressed {
        let request_exit = ctx.resource_mut::<AppExit>().unwrap();
        request_exit.request();
    }
}
