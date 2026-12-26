use std::{
    fmt,
    io::{self, Cursor},
    num::NonZero,
    path::Path,
    sync::Arc,
};

use rodio::{Decoder, Source, buffer::SamplesBuffer};

/// Why an [`AudioSource`] could not be created.
#[derive(Debug)]
pub enum AudioError {
    /// The audio file could not be read.
    Io(io::Error),
    /// The data is not in a supported audio format.
    Decode(String),
    /// Raw samples have a zero channel count, a zero sample rate, or a length
    /// that is not a multiple of the channel count.
    InvalidSamples,
}

impl fmt::Display for AudioError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "failed to read audio: {error}"),
            Self::Decode(error) => write!(formatter, "failed to decode audio: {error}"),
            Self::InvalidSamples => formatter.write_str("invalid raw audio sample layout"),
        }
    }
}

impl std::error::Error for AudioError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Decode(_) | Self::InvalidSamples => None,
        }
    }
}

impl From<io::Error> for AudioError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Clone)]
enum AudioData {
    /// An encoded file, decoded incrementally while playing.
    Encoded(Arc<[u8]>),
    /// Interleaved raw samples. Clones share the sample storage.
    Samples(SamplesBuffer),
}

/// Audio that can be played any number of times, also concurrently.
///
/// Cloning is cheap because the underlying data is shared.
///
/// ```
/// use clione_audio::AudioSource;
///
/// // One second of a 440 Hz sine wave.
/// let samples: Vec<f32> = (0..44_100)
///     .map(|i| (i as f32 / 44_100.0 * 440.0 * std::f32::consts::TAU).sin() * 0.2)
///     .collect();
/// let beep = AudioSource::from_samples(1, 44_100, samples).unwrap();
/// assert_eq!(beep.channels(), 1);
/// ```
#[derive(Clone)]
pub struct AudioSource {
    data: AudioData,
    channels: NonZero<u16>,
    sample_rate: NonZero<u32>,
}

impl fmt::Debug for AudioSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AudioSource")
            .field("channels", &self.channels)
            .field("sample_rate", &self.sample_rate)
            .finish_non_exhaustive()
    }
}

impl AudioSource {
    /// Reads a WAV, Ogg Vorbis, FLAC, or MP3 file.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, AudioError> {
        Self::from_bytes(std::fs::read(path)?)
    }

    /// Creates a source from the contents of a WAV, Ogg Vorbis, FLAC, or MP3 file.
    ///
    /// This also accepts data embedded with `include_bytes!`. The data is kept
    /// encoded and is decoded while it plays.
    pub fn from_bytes(bytes: impl Into<Arc<[u8]>>) -> Result<Self, AudioError> {
        let bytes = bytes.into();
        let decoder =
            decode(Arc::clone(&bytes)).map_err(|error| AudioError::Decode(error.to_string()))?;
        Ok(Self {
            channels: decoder.channels(),
            sample_rate: decoder.sample_rate(),
            data: AudioData::Encoded(bytes),
        })
    }

    /// Creates a source from interleaved samples in the range `-1.0..=1.0`.
    pub fn from_samples(
        channels: u16,
        sample_rate: u32,
        samples: impl Into<Vec<f32>>,
    ) -> Result<Self, AudioError> {
        let samples = samples.into();
        let (Some(channels), Some(sample_rate)) =
            (NonZero::new(channels), NonZero::new(sample_rate))
        else {
            return Err(AudioError::InvalidSamples);
        };
        if !samples.len().is_multiple_of(usize::from(channels.get())) {
            return Err(AudioError::InvalidSamples);
        }
        Ok(Self {
            data: AudioData::Samples(SamplesBuffer::new(channels, sample_rate, samples)),
            channels,
            sample_rate,
        })
    }

    /// Returns the number of interleaved channels.
    pub fn channels(&self) -> u16 {
        self.channels.get()
    }

    /// Returns the number of frames per second.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate.get()
    }

    pub(crate) fn channel_count(&self) -> NonZero<u16> {
        self.channels
    }

    pub(crate) fn frame_rate(&self) -> NonZero<u32> {
        self.sample_rate
    }

    /// Opens an independent reader positioned at the start of the audio.
    pub(crate) fn reader(&self) -> Option<Box<dyn Iterator<Item = f32> + Send>> {
        match &self.data {
            AudioData::Encoded(bytes) => {
                // `from_bytes` already validated the data.
                let decoder = decode(Arc::clone(bytes)).ok()?;
                Some(Box::new(decoder))
            }
            AudioData::Samples(samples) => Some(Box::new(samples.clone())),
        }
    }
}

fn decode(bytes: Arc<[u8]>) -> Result<Decoder<Cursor<Arc<[u8]>>>, rodio::decoder::DecoderError> {
    Decoder::try_from(Cursor::new(bytes))
}
