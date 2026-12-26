use std::sync::Arc;

use clione_core::{Entity, Handle};

use crate::AudioSource;

/// What happens to an entity when its [`AudioPlayer`] reaches the end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FinishAction {
    /// Keep the component. Use [`AudioPlayer::restart`] to play it again.
    #[default]
    Keep,
    /// Remove the [`AudioPlayer`] component.
    Remove,
    /// Despawn the entity.
    Despawn,
}

/// A component that plays an [`AudioSource`].
///
/// Playback starts when the component is inserted and stops when it is removed
/// or its entity is despawned. Changes to the fields apply to the sound that is
/// currently playing; replacing `source` starts the new source from the beginning.
#[derive(Debug, Clone)]
pub struct AudioPlayer {
    /// The audio to play.
    pub source: Handle<AudioSource>,
    /// Linear volume, where `1.0` is the original level.
    pub volume: f32,
    /// Playback speed, where `1.0` is the original speed. This also changes the
    /// pitch. Values are clamped to `0.05..=16.0`.
    pub speed: f32,
    /// Whether playback restarts at the end.
    pub looped: bool,
    /// Whether playback is paused.
    pub paused: bool,
    /// What to do when playback reaches the end.
    pub on_finish: FinishAction,
    pub(crate) restarts: u32,
}

impl AudioPlayer {
    /// Creates a player that plays `source` once.
    pub fn new(source: Handle<AudioSource>) -> Self {
        Self {
            source,
            volume: 1.0,
            speed: 1.0,
            looped: false,
            paused: false,
            on_finish: FinishAction::Keep,
            restarts: 0,
        }
    }

    /// Sets the volume.
    pub fn with_volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }

    /// Sets the playback speed.
    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Sets whether playback loops.
    pub fn with_looped(mut self, looped: bool) -> Self {
        self.looped = looped;
        self
    }

    /// Sets whether playback starts paused.
    pub fn with_paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Sets what happens when playback reaches the end.
    pub fn with_on_finish(mut self, on_finish: FinishAction) -> Self {
        self.on_finish = on_finish;
        self
    }

    /// Plays the source from the beginning on the next audio update.
    pub fn restart(&mut self) {
        self.restarts = self.restarts.wrapping_add(1);
    }

    pub(crate) fn is_same_playback(&self, source: &Arc<AudioSource>, restarts: u32) -> bool {
        Arc::ptr_eq(&self.source.asset, source) && self.restarts == restarts
    }
}

/// A message that plays a sound once without creating an entity.
#[derive(Debug, Clone)]
pub struct PlaySound {
    /// The audio to play.
    pub source: Handle<AudioSource>,
    /// Linear volume, where `1.0` is the original level.
    pub volume: f32,
    /// Playback speed, where `1.0` is the original speed.
    pub speed: f32,
}

impl PlaySound {
    /// Creates a request that plays `source` at its original volume and speed.
    pub fn new(source: Handle<AudioSource>) -> Self {
        Self {
            source,
            volume: 1.0,
            speed: 1.0,
        }
    }

    /// Sets the volume.
    pub fn with_volume(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }

    /// Sets the playback speed.
    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }
}

/// A message sent when an [`AudioPlayer`] reaches the end of its source.
///
/// It is not sent for looping players or when playback is stopped early.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFinished {
    /// The entity that was playing. It may already have been despawned,
    /// depending on [`AudioPlayer::on_finish`].
    pub entity: Entity,
}
