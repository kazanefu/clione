//! Procedurally generated sounds, so that the demo needs no audio files.

use std::f32::consts::TAU;

use clione_audio::AudioSource;

const SAMPLE_RATE: u32 = 44_100;

/// A four-bar loop with a melody and a bass line.
pub fn music() -> AudioSource {
    const NOTE_SECONDS: f32 = 0.2;
    // MIDI notes: Am, F, C, G arpeggios.
    const MELODY: [u8; 32] = [
        69, 72, 76, 72, 81, 76, 72, 76, 65, 69, 72, 69, 77, 72, 69, 72, 67, 72, 76, 72, 79, 76, 72,
        76, 67, 71, 74, 71, 79, 74, 71, 74,
    ];
    const BASS: [u8; 4] = [45, 41, 48, 43];

    let mut samples = Vec::new();
    for (index, &note) in MELODY.iter().enumerate() {
        let bass = frequency(BASS[index / 8]);
        let melody = frequency(note);
        samples.extend(tone(NOTE_SECONDS, |time| {
            0.25 * triangle(melody * time) + 0.3 * triangle(bass * time)
        }));
    }
    mono(samples)
}

/// A short falling sweep.
pub fn laser() -> AudioSource {
    const SECONDS: f32 = 0.25;
    const START: f32 = 1_600.0;
    const END: f32 = 200.0;
    mono(tone(SECONDS, |time| {
        // Integrate the frequency to get the phase of a linear sweep.
        let phase = START * time + (END - START) * time * time / (2.0 * SECONDS);
        0.4 * (TAU * phase).sin()
    }))
}

/// A rising arpeggio.
pub fn jingle() -> AudioSource {
    let samples = [72, 76, 79, 84].into_iter().flat_map(|note| {
        let frequency = frequency(note);
        tone(0.15, move |time| 0.4 * (TAU * frequency * time).sin())
    });
    mono(samples.collect())
}

/// Renders `wave` with a decaying envelope that starts and ends at zero, which
/// avoids clicks between notes.
fn tone(seconds: f32, wave: impl Fn(f32) -> f32) -> Vec<f32> {
    const ATTACK_SECONDS: f32 = 0.005;
    let count = (seconds * SAMPLE_RATE as f32) as u32;
    (0..count)
        .map(|index| {
            let time = index as f32 / SAMPLE_RATE as f32;
            let envelope = (time / ATTACK_SECONDS).min(1.0) * (1.0 - time / seconds);
            wave(time) * envelope
        })
        .collect()
}

fn triangle(phase: f32) -> f32 {
    4.0 * (phase - (phase + 0.5).floor()).abs() - 1.0
}

fn frequency(midi_note: u8) -> f32 {
    440.0 * 2.0_f32.powf((f32::from(midi_note) - 69.0) / 12.0)
}

fn mono(samples: Vec<f32>) -> AudioSource {
    AudioSource::from_samples(1, SAMPLE_RATE, samples).expect("mono samples are always aligned")
}
