use std::{sync::Arc, time::Duration};

use clione_core::{App, Entity, Handle, Messages};

use crate::*;

const STEP: Duration = Duration::from_millis(100);

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(AudioOutput::silent())
        .add_plugins(AudioPlugin);
    app
}

/// Half a second of constant signal.
fn sound() -> Handle<AudioSource> {
    Handle {
        asset: Arc::new(AudioSource::from_samples(1, 8_000, vec![0.5; 4_000]).unwrap()),
    }
}

fn spawn(app: &mut App, player: AudioPlayer) -> Entity {
    let entity = app.world_mut().spawn();
    app.world_mut().insert(entity, player);
    entity
}

fn tick(app: &mut App, count: usize) {
    for _ in 0..count {
        app.update_with_delta(STEP);
    }
}

fn output(app: &App) -> &AudioOutput {
    app.world().resource::<AudioOutput>().unwrap()
}

/// Consumes 50 ms of output and returns its last sample.
fn level(app: &mut App) -> f32 {
    let mut last = 0.0;
    app.world_mut()
        .resource_mut::<AudioOutput>()
        .unwrap()
        .advance(STEP / 2, |sample| last = sample);
    last
}

fn finished_count(app: &App) -> usize {
    app.world()
        .messages::<AudioFinished>()
        .unwrap()
        .iter()
        .count()
}

/// A mono 16-bit PCM WAV file.
fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = samples.len() as u32 * 2;
    let mut bytes = Vec::new();
    bytes.extend(b"RIFF");
    bytes.extend((36 + data_len).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(8_000_u32.to_le_bytes());
    bytes.extend(16_000_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(16_u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data_len.to_le_bytes());
    for sample in samples {
        bytes.extend(sample.to_le_bytes());
    }
    bytes
}

#[test]
fn player_finishes_once_and_can_restart() {
    let mut app = app();
    let entity = spawn(&mut app, AudioPlayer::new(sound()));
    tick(&mut app, 3);
    assert!(output(&app).is_playing(entity));
    assert_eq!(finished_count(&app), 0);

    tick(&mut app, 4);
    assert!(!output(&app).is_playing(entity));
    tick(&mut app, 5);
    assert_eq!(finished_count(&app), 0, "finish must only be reported once");

    app.world_mut()
        .get_mut::<AudioPlayer>(entity)
        .unwrap()
        .restart();
    tick(&mut app, 1);
    assert!(output(&app).is_playing(entity));
}

#[test]
fn finish_sends_a_message_and_applies_the_action() {
    let mut app = app();
    let despawned = spawn(
        &mut app,
        AudioPlayer::new(sound()).with_on_finish(FinishAction::Despawn),
    );
    let removed = spawn(
        &mut app,
        AudioPlayer::new(sound()).with_on_finish(FinishAction::Remove),
    );
    let mut messages = Vec::new();
    for _ in 0..10 {
        tick(&mut app, 1);
        let queue = app
            .world_mut()
            .resource_mut::<Messages<AudioFinished>>()
            .unwrap();
        messages.extend(queue.drain().map(|message| message.entity));
    }

    assert_eq!(messages.len(), 2);
    assert!(messages.contains(&despawned) && messages.contains(&removed));
    assert!(!app.world().is_alive(despawned));
    assert!(app.world().is_alive(removed));
    assert!(app.world().get::<AudioPlayer>(removed).is_none());
    assert_eq!(output(&app).active_sounds(), 0);
}

#[test]
fn looping_continues_until_disabled() {
    let mut app = app();
    let entity = spawn(&mut app, AudioPlayer::new(sound()).with_looped(true));
    tick(&mut app, 20);
    assert!(output(&app).is_playing(entity));
    assert!((level(&mut app) - 0.5).abs() < 0.01);

    app.world_mut()
        .get_mut::<AudioPlayer>(entity)
        .unwrap()
        .looped = false;
    tick(&mut app, 8);
    assert!(!output(&app).is_playing(entity));
}

#[test]
fn paused_player_does_not_advance() {
    let mut app = app();
    let entity = spawn(&mut app, AudioPlayer::new(sound()).with_paused(true));
    tick(&mut app, 20);
    assert_eq!(output(&app).active_sounds(), 1);
    assert!(!output(&app).is_playing(entity));

    app.world_mut()
        .get_mut::<AudioPlayer>(entity)
        .unwrap()
        .paused = false;
    tick(&mut app, 3);
    assert!(output(&app).is_playing(entity));
    tick(&mut app, 5);
    assert_eq!(output(&app).active_sounds(), 0);
}

#[test]
fn volume_master_volume_and_mute_are_combined() {
    let mut app = app();
    spawn(
        &mut app,
        AudioPlayer::new(sound()).with_looped(true).with_volume(0.5),
    );
    tick(&mut app, 1);
    assert!((level(&mut app) - 0.25).abs() < 0.01);

    app.world_mut()
        .resource_mut::<AudioSettings>()
        .unwrap()
        .master_volume = 0.5;
    tick(&mut app, 1);
    assert!((level(&mut app) - 0.125).abs() < 0.01);

    app.world_mut()
        .resource_mut::<AudioSettings>()
        .unwrap()
        .muted = true;
    tick(&mut app, 1);
    assert_eq!(level(&mut app), 0.0);
}

#[test]
fn speed_changes_playback_length() {
    let mut app = app();
    let slow = spawn(&mut app, AudioPlayer::new(sound()).with_speed(0.5));
    let fast = spawn(&mut app, AudioPlayer::new(sound()).with_speed(4.0));
    tick(&mut app, 4);
    assert!(!output(&app).is_playing(fast));
    tick(&mut app, 4);
    assert!(output(&app).is_playing(slow));
    tick(&mut app, 6);
    assert!(!output(&app).is_playing(slow));
}

#[test]
fn speed_changes_apply_while_playing() {
    let mut app = app();
    let entity = spawn(&mut app, AudioPlayer::new(sound()).with_speed(0.1));
    tick(&mut app, 1);
    app.world_mut()
        .get_mut::<AudioPlayer>(entity)
        .unwrap()
        .speed = 16.0;
    tick(&mut app, 35);
    assert!(!output(&app).is_playing(entity));
}

#[test]
fn removing_the_player_stops_the_sound() {
    let mut app = app();
    let removed = spawn(&mut app, AudioPlayer::new(sound()).with_looped(true));
    let despawned = spawn(&mut app, AudioPlayer::new(sound()).with_looped(true));
    tick(&mut app, 1);
    assert_eq!(output(&app).active_sounds(), 2);

    app.world_mut().remove::<AudioPlayer>(removed);
    app.world_mut().despawn(despawned);
    tick(&mut app, 1);
    assert_eq!(output(&app).active_sounds(), 0);
    assert_eq!(level(&mut app), 0.0);
    assert_eq!(finished_count(&app), 0);
}

#[test]
fn replacing_the_source_restarts_playback() {
    let mut app = app();
    let entity = spawn(&mut app, AudioPlayer::new(sound()));
    tick(&mut app, 10);
    assert!(!output(&app).is_playing(entity));
    app.world_mut()
        .get_mut::<AudioPlayer>(entity)
        .unwrap()
        .source = sound();
    tick(&mut app, 1);
    assert!(output(&app).is_playing(entity));
}

#[test]
fn play_sound_messages_overlap_and_finish() {
    let mut app = app();
    app.world_mut().send_message(PlaySound::new(sound()));
    app.world_mut().send_message(PlaySound::new(sound()));
    tick(&mut app, 1);
    assert_eq!(output(&app).active_sounds(), 2);
    assert!((level(&mut app) - 1.0).abs() < 0.01);
    tick(&mut app, 7);
    assert_eq!(output(&app).active_sounds(), 0);
}

#[test]
fn empty_looping_source_finishes() {
    let mut app = app();
    let source = Handle {
        asset: Arc::new(AudioSource::from_samples(2, 44_100, Vec::new()).unwrap()),
    };
    spawn(&mut app, AudioPlayer::new(source).with_looped(true));
    tick(&mut app, 3);
    assert_eq!(output(&app).active_sounds(), 0);
}

#[test]
fn encoded_audio_is_decoded_and_loops() {
    let source = AudioSource::from_bytes(wav(&[16_384; 800])).unwrap();
    assert_eq!((source.channels(), source.sample_rate()), (1, 8_000));

    let mut app = app();
    let source = Handle {
        asset: Arc::new(source),
    };
    let entity = spawn(&mut app, AudioPlayer::new(source).with_looped(true));
    tick(&mut app, 10);
    assert!(output(&app).is_playing(entity));
    assert!((level(&mut app) - 0.5).abs() < 0.01);
}

#[test]
fn invalid_sources_are_rejected() {
    assert!(matches!(
        AudioSource::from_bytes(b"not audio".to_vec()),
        Err(AudioError::Decode(_))
    ));
    assert!(matches!(
        AudioSource::load("does-not-exist.wav"),
        Err(AudioError::Io(_))
    ));
    for (channels, rate, len) in [(0, 8_000, 0), (1, 0, 0), (2, 8_000, 3)] {
        assert!(matches!(
            AudioSource::from_samples(channels, rate, vec![0.0; len]),
            Err(AudioError::InvalidSamples)
        ));
    }
}
