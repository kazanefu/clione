use std::{
    collections::HashMap,
    num::NonZero,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use clione_core::Entity;
use rodio::{
    DeviceSinkBuilder, MixerDeviceSink, Player,
    mixer::{Mixer, MixerSource, mixer},
};

use crate::{AudioPlayer, AudioSource, PlaySound, stream::AudioStream};

const SILENT_SAMPLE_RATE: NonZero<u32> = NonZero::new(8_000).unwrap();
/// Bounds the catch-up work of a silent output after a long stall.
const MAX_SILENT_ADVANCE: Duration = Duration::from_secs(10);

/// Settings applied to every sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioSettings {
    /// Linear volume multiplied with the volume of each sound.
    pub master_volume: f32,
    /// Whether all sounds are inaudible. Muted sounds keep advancing.
    pub muted: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            muted: false,
        }
    }
}

impl AudioSettings {
    fn effective_volume(&self, volume: f32) -> f32 {
        let volume = volume * self.master_volume;
        if self.muted || !volume.is_finite() {
            0.0
        } else {
            volume.max(0.0)
        }
    }
}

enum Backend {
    /// Keeps the device stream open. Dropping it stops all audio.
    Device(MixerDeviceSink),
    /// Consumes and discards audio in step with the application clock.
    Silent {
        mixer: Mixer,
        // `MixerSource` is `Send` but not `Sync`; it is only used through `&mut`.
        source: Mutex<MixerSource>,
        pending_samples: f64,
    },
}

/// One sound connected to the mixer. Dropping it stops the sound.
struct Voice {
    player: Player,
    looped: Arc<AtomicBool>,
}

impl Voice {
    fn new(mixer: &Mixer, source: &AudioSource, looped: bool) -> Self {
        let player = Player::connect_new(mixer);
        let looped = Arc::new(AtomicBool::new(looped));
        // Pause until the initial volume and speed have been applied.
        player.pause();
        player.append(AudioStream::new(source.clone(), Arc::clone(&looped)));
        Self { player, looped }
    }

    fn apply(&self, volume: f32, speed: f32, paused: bool) {
        self.player.set_volume(volume);
        self.player.set_speed(if speed.is_finite() {
            speed.clamp(0.05, 16.0)
        } else {
            1.0
        });
        if paused {
            self.player.pause();
        } else {
            self.player.play();
        }
    }
}

struct Playback {
    /// `None` once the sound has finished.
    voice: Option<Voice>,
    source: Arc<AudioSource>,
    restarts: u32,
}

struct OneShot {
    voice: Voice,
    volume: f32,
    speed: f32,
}

/// The resource that owns the audio output and all playing sounds.
///
/// [`AudioPlugin`](crate::AudioPlugin) opens the default device unless this
/// resource already exists. Insert [`AudioOutput::silent`] before adding the
/// plugin to run without a device, for example in tests.
pub struct AudioOutput {
    // Voices are declared first so that they stop before the device closes.
    playbacks: HashMap<Entity, Playback>,
    one_shots: Vec<OneShot>,
    backend: Backend,
    last_error: Arc<Mutex<Option<String>>>,
}

impl AudioOutput {
    /// Opens the default output device.
    ///
    /// Falls back to a silent output when no device can be opened; the reason
    /// is available from [`AudioOutput::last_error`].
    pub fn open_default() -> Self {
        let last_error = Arc::new(Mutex::new(None));
        let stream_error = Arc::clone(&last_error);
        // rodio reports stream errors and shutdown on stderr by default, which
        // would corrupt the terminal screen.
        let device = DeviceSinkBuilder::from_default_device().and_then(|builder| {
            builder
                .with_error_callback(move |error: rodio::cpal::StreamError| {
                    *stream_error.lock().unwrap_or_else(PoisonError::into_inner) =
                        Some(error.to_string());
                })
                .open_sink_or_fallback()
        });
        let mut output = match device {
            Ok(mut device) => {
                device.log_on_drop(false);
                Self::with_backend(Backend::Device(device))
            }
            Err(error) => {
                *last_error.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some(error.to_string());
                Self::silent()
            }
        };
        output.last_error = last_error;
        output
    }

    /// Creates an output that discards audio without using a device.
    ///
    /// Sounds still advance with [`Time`](clione_core::Time) and finish normally.
    pub fn silent() -> Self {
        let (mixer, source) = mixer(NonZero::<u16>::MIN, SILENT_SAMPLE_RATE);
        Self::with_backend(Backend::Silent {
            mixer,
            source: Mutex::new(source),
            pending_samples: 0.0,
        })
    }

    fn with_backend(backend: Backend) -> Self {
        Self {
            playbacks: HashMap::new(),
            one_shots: Vec::new(),
            backend,
            last_error: Arc::default(),
        }
    }

    /// Returns whether audio is discarded instead of sent to a device.
    pub fn is_silent(&self) -> bool {
        matches!(self.backend, Backend::Silent { .. })
    }

    /// Returns the most recent error reported while opening or running the device.
    pub fn last_error(&self) -> Option<String> {
        self.last_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Returns whether the [`AudioPlayer`] on `entity` has started and has
    /// neither finished nor been paused.
    pub fn is_playing(&self, entity: Entity) -> bool {
        self.playbacks
            .get(&entity)
            .and_then(|playback| playback.voice.as_ref())
            .is_some_and(|voice| !voice.player.is_paused() && !voice.player.empty())
    }

    /// Returns the number of unfinished sounds, including paused ones.
    pub fn active_sounds(&self) -> usize {
        let playing = self
            .playbacks
            .values()
            .filter_map(|playback| playback.voice.as_ref());
        playing
            .chain(self.one_shots.iter().map(|sound| &sound.voice))
            .filter(|voice| !voice.player.empty())
            .count()
    }

    /// Advances a silent output and returns the samples it consumed.
    pub(crate) fn advance(&mut self, delta: Duration, mut consume: impl FnMut(f32)) {
        let Backend::Silent {
            source,
            pending_samples,
            ..
        } = &mut self.backend
        else {
            return;
        };
        let source = source.get_mut().unwrap_or_else(PoisonError::into_inner);
        *pending_samples +=
            delta.min(MAX_SILENT_ADVANCE).as_secs_f64() * f64::from(SILENT_SAMPLE_RATE.get());
        while *pending_samples >= 1.0 {
            *pending_samples -= 1.0;
            consume(source.next().unwrap_or(0.0));
        }
    }

    /// Stops sounds whose entity no longer satisfies `is_alive`.
    pub(crate) fn retain_entities(&mut self, is_alive: impl Fn(Entity) -> bool) {
        self.playbacks.retain(|entity, _| is_alive(*entity));
    }

    /// Applies component settings, starting playback when necessary.
    ///
    /// Returns `true` once when the sound reaches its end.
    pub(crate) fn sync_player(
        &mut self,
        entity: Entity,
        component: &AudioPlayer,
        settings: &AudioSettings,
    ) -> bool {
        let is_current = self.playbacks.get(&entity).is_some_and(|playback| {
            component.is_same_playback(&playback.source, playback.restarts)
        });
        if !is_current {
            let voice = Voice::new(self.mixer(), &component.source.asset, component.looped);
            self.playbacks.insert(
                entity,
                Playback {
                    voice: Some(voice),
                    source: Arc::clone(&component.source.asset),
                    restarts: component.restarts,
                },
            );
        }

        let playback = self
            .playbacks
            .get_mut(&entity)
            .expect("playback was inserted above");
        let Some(voice) = &playback.voice else {
            return false;
        };
        if voice.player.empty() {
            playback.voice = None;
            return true;
        }
        voice.looped.store(component.looped, Ordering::Relaxed);
        voice.apply(
            settings.effective_volume(component.volume),
            component.speed,
            component.paused,
        );
        false
    }

    pub(crate) fn play_one_shot(&mut self, sound: &PlaySound) {
        let voice = Voice::new(self.mixer(), &sound.source.asset, false);
        self.one_shots.push(OneShot {
            voice,
            volume: sound.volume,
            speed: sound.speed,
        });
    }

    /// Applies global settings to one-shot sounds and drops finished ones.
    pub(crate) fn sync_one_shots(&mut self, settings: &AudioSettings) {
        self.one_shots.retain(|sound| !sound.voice.player.empty());
        for sound in &self.one_shots {
            sound
                .voice
                .apply(settings.effective_volume(sound.volume), sound.speed, false);
        }
    }

    fn mixer(&self) -> &Mixer {
        match &self.backend {
            Backend::Device(device) => device.mixer(),
            Backend::Silent { mixer, .. } => mixer,
        }
    }
}
