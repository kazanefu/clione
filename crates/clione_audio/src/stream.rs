use std::{
    num::NonZero,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use rodio::Source;

use crate::AudioSource;

/// Frames reported per span. The mixer re-reads the playback rate at span
/// boundaries, so this bounds the latency of speed changes.
const SPAN_FRAMES: usize = 2048;

/// Plays an [`AudioSource`], restarting at the end while looping is enabled.
pub(crate) struct AudioStream {
    source: AudioSource,
    reader: Option<Box<dyn Iterator<Item = f32> + Send>>,
    looped: Arc<AtomicBool>,
}

impl AudioStream {
    pub(crate) fn new(source: AudioSource, looped: Arc<AtomicBool>) -> Self {
        Self {
            reader: source.reader(),
            source,
            looped,
        }
    }
}

impl Iterator for AudioStream {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(sample) = self.reader.as_mut()?.next() {
            return Some(sample);
        }
        self.reader = if self.looped.load(Ordering::Relaxed) {
            self.source.reader()
        } else {
            None
        };
        // An empty source ends here instead of restarting forever.
        let sample = self.reader.as_mut()?.next();
        if sample.is_none() {
            self.reader = None;
        }
        sample
    }
}

impl Source for AudioStream {
    fn current_span_len(&self) -> Option<usize> {
        Some(if self.reader.is_some() {
            SPAN_FRAMES * usize::from(self.source.channels())
        } else {
            0
        })
    }

    fn channels(&self) -> NonZero<u16> {
        self.source.channel_count()
    }

    fn sample_rate(&self) -> NonZero<u32> {
        self.source.frame_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
