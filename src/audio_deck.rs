use crate::AudioClipPlay;
use crate::audio_clip::AudioClip;

/// AudioDeck handles one audio track on the timeline. An AudioDeck
/// can contain an arbitrary number of AudioClips.
pub struct AudioDeck {
    pub clip: Option<AudioClip>,
    pub buffer_out: Vec<Vec<f32>>,
}

impl AudioDeck {
    pub fn new() -> AudioDeck {
        AudioDeck {
            clip: None,
            buffer_out: vec![Vec::<f32>::new(); 2],
        }
    }

    pub fn load_clip(&mut self, new_clip: AudioClip) {
        self.clip = Some(new_clip);
    }

    pub fn set_play(&mut self, play: AudioClipPlay) {
        if let Some(clip) = self.clip.as_mut() {
            clip.set_play(play);
        }
    }

    pub fn seek_clip(&mut self, diff_seconds: f32) {
        if let Some(clip) = self.clip.as_mut() {
            clip.seek(diff_seconds);
        }
    }

    pub fn process(&mut self) -> f32 {
        let mut any_clips_processed = false;
        if let Some(clip) = &mut self.clip {
            let clip_processed = clip.process(
                &mut self.buffer_out,
            );
            any_clips_processed = true;
        }
        if !any_clips_processed {
            for channel in self.buffer_out.iter_mut() {
                channel.fill(0f32);
            }
        }
        if let Some(clip) = &mut self.clip {
            clip.playhead()
        } else {
            0.0
        }
    }

    pub fn set_tempo_ratio(&mut self, tempo_ratio: f32) -> Option<f32> {
        if let Some(clip) = &mut self.clip {
            return Some(clip.set_tempo_ratio(tempo_ratio));
        }
        None
    }

    pub fn set_buffer_size(&mut self, buffer_size_frames: usize) {
        for channel in &mut self.buffer_out {
            channel.resize(buffer_size_frames, 0f32);
        }

        if let Some(clip) = &mut self.clip {
            clip.set_buffer_size(buffer_size_frames);
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: usize) {
        if let Some(clip) = &mut self.clip {
            clip.set_sample_rate(sample_rate);
        }
    }
}

