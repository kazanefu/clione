//! Interactive demo of `clione_audio`.
//!
//! Run with `cargo run -p sandbox_audio`, or pass a WAV, Ogg Vorbis, FLAC, or
//! MP3 file to use it as the music: `cargo run -p sandbox_audio -- music.ogg`.

mod sounds;

use std::process::ExitCode;

use clione::{clione_render::Camera, prelude::*};
use clione_audio::{
    AudioFinished, AudioOutput, AudioPlayer, AudioPlugin, AudioSettings, AudioSource, FinishAction,
    PlaySound,
};

const VIEW_SIZE: Size = Size::new(80, 24);
const VOLUME_STEP: f32 = 0.1;
const SPEED_STEP: f32 = 0.1;
const STATUS_LINES: usize = 5;
const HELP: [&str; 9] = [
    "SPACE       laser (PlaySound message, can overlap)",
    "J           jingle (entity, despawned when finished)",
    "P           pause / resume music",
    "R           restart music",
    "L           toggle music loop",
    "UP / DOWN   master volume",
    "LEFT/RIGHT  music speed",
    "M           mute",
    "Q           quit",
];

struct Music;

/// A line of the status display, identified by its index.
struct StatusLine(usize);

#[derive(Default)]
struct FinishedCount(u32);

struct AudioDemoPlugin {
    music: AudioSource,
}

fn main() -> ExitCode {
    let music = match std::env::args_os().nth(1) {
        Some(path) => match AudioSource::load(&path) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("{}: {error}", path.to_string_lossy());
                return ExitCode::FAILURE;
            }
        },
        None => sounds::music(),
    };

    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: VIEW_SIZE,
    })
    .add_plugins(AudioPlugin)
    .add_plugins(AudioDemoPlugin { music });
    app.run();
    ExitCode::SUCCESS
}

impl Plugin for AudioDemoPlugin {
    fn build(&self, app: &mut App) {
        let music = {
            let assets = app
                .world_mut()
                .resource_mut::<Assets<&'static str, AudioSource>>()
                .expect("AudioPlugin installs audio assets");
            assets.insert("music", self.music.clone());
            assets.insert("laser", sounds::laser());
            assets.insert("jingle", sounds::jingle());
            assets.get(&"music").expect("music was inserted above")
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

        let player = world.spawn();
        world.insert(player, Music);
        world.insert(
            player,
            AudioPlayer::new(music).with_looped(true).with_volume(0.5),
        );

        spawn_text(world, "CLIONE AUDIO SANDBOX", 1.0);
        for (index, line) in HELP.iter().enumerate() {
            spawn_text(world, line, 3.0 + index as f32);
        }
        for index in 0..STATUS_LINES {
            let line = spawn_text(world, "", 14.0 + index as f32);
            world.insert(line, StatusLine(index));
        }

        app.insert_resource(FinishedCount::default());
        app.add_systems(ScheduleStage::Update, handle_input)
            .add_systems(ScheduleStage::Update, count_finished)
            .add_systems(ScheduleStage::Update, update_status);
    }
}

fn spawn_text(world: &mut World, text: &str, y: f32) -> Entity {
    let entity = world.spawn();
    let mut sprite = TextSprite::new(text);
    sprite.update_cells_cache();
    world.insert(entity, sprite);
    world.insert(entity, Transform::from_translation(Vec2::new(2.0, y)));
    entity
}

fn handle_input(context: &mut SystemContext) {
    let input = context
        .resource::<KeyboardInput>()
        .expect("DefaultPlugin installs keyboard input");
    let letter = |lower: char| {
        input.just_pressed(Key::Char(lower))
            || input.just_pressed(Key::Char(lower.to_ascii_uppercase()))
    };
    let direction = |positive, negative| {
        f32::from(i8::from(input.just_pressed(positive)))
            - f32::from(i8::from(input.just_pressed(negative)))
    };

    if input.quit_requested() || letter('q') {
        context
            .resource_mut::<AppExit>()
            .expect("App installs AppExit")
            .request();
        return;
    }

    let settings = context
        .resource_mut::<AudioSettings>()
        .expect("AudioPlugin installs audio settings");
    settings.master_volume =
        (settings.master_volume + direction(Key::Up, Key::Down) * VOLUME_STEP).clamp(0.0, 2.0);
    if letter('m') {
        settings.muted = !settings.muted;
    }

    let mut music = context.query_mut::<(&Music, &mut AudioPlayer)>();
    for (_, (_, player)) in music.iter_mut() {
        player.speed =
            (player.speed + direction(Key::Right, Key::Left) * SPEED_STEP).clamp(0.1, 4.0);
        if letter('p') {
            player.paused = !player.paused;
        }
        if letter('l') {
            player.looped = !player.looped;
        }
        if letter('r') {
            player.restart();
        }
    }

    let assets = context
        .resource::<Assets<&'static str, AudioSource>>()
        .expect("AudioPlugin installs audio assets");
    if input.just_pressed(Key::Char(' ')) {
        let laser = assets.get(&"laser").expect("laser is loaded at startup");
        context
            .message_writer::<PlaySound>()
            .write(PlaySound::new(laser).with_volume(0.6));
    }
    if letter('j') {
        let jingle = assets.get(&"jingle").expect("jingle is loaded at startup");
        let entity = context.spawn();
        context.commands().insert(
            entity,
            AudioPlayer::new(jingle).with_on_finish(FinishAction::Despawn),
        );
    }
}

fn count_finished(context: &mut SystemContext) {
    let finished = context
        .message_reader::<AudioFinished>()
        .expect("AudioPlugin registers AudioFinished messages")
        .read()
        .count();
    context
        .resource_mut::<FinishedCount>()
        .expect("AudioDemoPlugin installs FinishedCount")
        .0 += finished as u32;
}

fn update_status(context: &mut SystemContext) {
    let output = context
        .resource::<AudioOutput>()
        .expect("AudioPlugin installs an audio output");
    let settings = context
        .resource::<AudioSettings>()
        .expect("AudioPlugin installs audio settings");
    let finished = context
        .resource::<FinishedCount>()
        .expect("AudioDemoPlugin installs FinishedCount")
        .0;

    let mut music_status = String::new();
    for (entity, (_, player)) in context.query::<(&Music, &AudioPlayer)>().iter() {
        let state = if output.is_playing(entity) {
            "playing"
        } else if player.paused {
            "paused"
        } else {
            "finished"
        };
        music_status = format!(
            "Music   {state}  speed {:.1}  loop {}",
            player.speed,
            on_off(player.looped)
        );
    }
    let lines: [String; STATUS_LINES] = [
        format!(
            "Output  {}",
            if output.is_silent() {
                "silent (no device)"
            } else {
                "default device"
            }
        ),
        format!(
            "Master  {:>3.0}%  mute {}",
            settings.master_volume * 100.0,
            on_off(settings.muted)
        ),
        music_status,
        format!("Active  {}  finished {finished}", output.active_sounds()),
        output
            .last_error()
            .map(|error| format!("Error   {error}"))
            .unwrap_or_default(),
    ];

    let mut sprites = context.query_mut::<(&StatusLine, &mut TextSprite)>();
    for (_, (line, sprite)) in sprites.iter_mut() {
        if sprite.text != lines[line.0] {
            sprite.text.clone_from(&lines[line.0]);
            sprite.update_cells_cache();
        }
    }
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn demo_app() -> App {
        let mut app = App::new();
        app.add_plugins(clione::clione_core::CorePlugins)
            .add_plugins(clione::DefaultRenderPlugin {
                output_frame_size: VIEW_SIZE,
            })
            .add_plugins(InputPlugin)
            .insert_resource(AudioOutput::silent())
            .add_plugins(AudioPlugin)
            .add_plugins(AudioDemoPlugin {
                music: sounds::music(),
            });
        app
    }

    fn press(app: &mut App, key: Key) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut()
                .send_message(InputEvent::Keyboard(KeyboardEvent {
                    key,
                    key_code: None,
                    modifiers: KeyboardModifiers::default(),
                    state,
                }));
            app.update_with_delta(Duration::from_millis(10));
        }
    }

    fn active_sounds(app: &App) -> usize {
        app.world()
            .resource::<AudioOutput>()
            .unwrap()
            .active_sounds()
    }

    #[test]
    fn effects_play_over_the_music_and_finish() {
        let mut app = demo_app();
        press(&mut app, Key::Char(' '));
        press(&mut app, Key::Char('j'));
        assert_eq!(active_sounds(&app), 3);

        for _ in 0..30 {
            app.update_with_delta(Duration::from_millis(100));
        }
        assert_eq!(active_sounds(&app), 1);
        assert_eq!(app.world().resource::<FinishedCount>().unwrap().0, 1);
    }

    #[test]
    fn keys_control_music_and_settings() {
        let mut app = demo_app();
        for key in [
            Key::Char('p'),
            Key::Char('l'),
            Key::Char('m'),
            Key::Down,
            Key::Right,
        ] {
            press(&mut app, key);
        }

        let settings = app.world().resource::<AudioSettings>().unwrap();
        assert!(settings.muted);
        assert!((settings.master_volume - 0.9).abs() < 0.001);
        let query = app.world().query::<(&Music, &AudioPlayer)>();
        let (_, (_, player)) = query.iter().next().unwrap();
        assert!(player.paused && !player.looped);
        assert!((player.speed - 1.1).abs() < 0.001);
    }
}
