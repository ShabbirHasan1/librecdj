use std::ops::{Deref, DerefMut};

macro_rules! impl_deref {
    ($ident:ident, $type:tt) => {
        impl Deref for $ident {
            type Target = $type;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }
        impl DerefMut for $ident {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }
    };
}

#[derive(Clone, Debug, Copy)]
pub struct Bpm(pub f32);

impl Bpm {
    pub fn beats_per_second(&self) -> Beats {
        Beats(self.0 / 60.0)
    }

    pub fn beats_to_seconds(&self, beats: Beats) -> Seconds {
        Seconds(*beats / *self.beats_per_second())
    }
    pub fn seconds_to_beats(&self, seconds: Seconds) -> Beats {
        Beats((*seconds * *self.beats_per_second()).round_ties_even())
    }
}

impl Default for Bpm {
    fn default() -> Self {
        Self(-1.0)
    }
}

impl_deref!(Bpm, f32);

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Beats(pub f32);
impl_deref!(Beats, f32);

impl Beats {
    pub fn to_seconds(&self, bpm: Bpm) -> Seconds {
        bpm.beats_to_seconds(*self)
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Seconds(pub f32);
impl_deref!(Seconds, f32);

impl Seconds {
    pub fn to_samples(&self, sample_rate: SampleRate) -> Samples {
        Samples(self.0 / *sample_rate)
    }

    pub fn to_beats(&self, bpm: Bpm) -> Beats {
        bpm.seconds_to_beats(*self)
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct SampleRate(pub f32);
impl_deref!(SampleRate, f32);

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Samples(pub f32);
impl_deref!(Samples, f32);

impl Samples {
    pub fn to_seconds(&self, sample_rate: SampleRate) -> Seconds {
        Seconds((self.0 as f32) / *sample_rate)
    }

    pub fn to_i64(&self) -> i64 {
        self.0 as i64
    }
}

/// A generic time unit container.
// TODO: Maybe TimeUnit is a better name?
#[derive(Debug, Copy, Clone)]
pub enum Unit {
    /// Time unit in beats.
    /// As [`libplayer`] doesn't hold information about the bpm of the currently
    /// loaded song, you need to pass it with this unit.
    Beats(Beats),
    /// Time unit in samples.
    // TODO: Is this in relation to the original sample rate of the
    /// loaded song? Or to the resampled?
    Samples(Samples),
    /// Time unit in seconds
    Seconds(Seconds),
}

impl Unit {
    pub fn to_samples(&self, sample_rate: SampleRate, bpm: Option<Bpm>) -> Samples {
        match self {
            Unit::Beats(beats) => beats
                .to_seconds(bpm.unwrap_or_default())
                .to_samples(sample_rate),
            Unit::Samples(samples) => *samples,
            Unit::Seconds(seconds) => seconds.to_samples(sample_rate),
        }
    }

    pub fn to_beats(&self, sample_rate: SampleRate, bpm: Option<Bpm>) -> Beats {
        match self {
            Unit::Beats(beats) => *beats,
            Unit::Samples(samples) => samples
                .to_seconds(sample_rate)
                .to_beats(bpm.unwrap_or_default()),
            Unit::Seconds(seconds) => seconds.to_beats(bpm.unwrap_or_default()),
        }
    }

    pub fn to_seconds(&self, sample_rate: SampleRate, bpm: Option<Bpm>) -> Seconds {
        match self {
            Unit::Beats(beats) => beats.to_seconds(bpm.unwrap_or_default()),
            Unit::Samples(samples) => samples.to_seconds(sample_rate),
            Unit::Seconds(seconds) => *seconds,
        }
    }
}

impl From<Beats> for Unit {
    fn from(beats: Beats) -> Self {
        Self::Beats(beats)
    }
}
impl From<Seconds> for Unit {
    fn from(seconds: Seconds) -> Self {
        Self::Seconds(seconds)
    }
}
impl From<Samples> for Unit {
    fn from(samples: Samples) -> Self {
        Self::Samples(samples)
    }
}

/// Generic container to specificy an absolute or relative Position.
#[derive(Debug, Copy, Clone)]
pub enum Position {
    Absolute(Unit),
    Relative(Unit),
}

impl Position {
    pub fn from_absolute_beats(beats: Beats) -> Self {
        Self::Absolute(beats.into())
    }
    pub fn from_relative_beats(beats: Beats) -> Self {
        Self::Relative(beats.into())
    }
    pub fn from_absolute_sample(samples: Samples) -> Self {
        Self::Absolute(samples.into())
    }
    pub fn from_relative_sample(samples: Samples) -> Self {
        Self::Relative(samples.into())
    }
}
