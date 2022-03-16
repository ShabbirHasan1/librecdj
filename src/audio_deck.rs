use crate::audio_clip::AudioClip;
use basedrop::Owned;

/// AudioDeck handles one audio track on the timeline. An AudioDeck
/// can contain an arbitrary number of AudioClips.
pub struct AudioDeck {
    clips: Option<Owned<Vec<AudioClip>>>,
    pub buffer_out: Vec<Vec<f32>>,
}

impl AudioDeck {
    pub fn new() -> AudioDeck {
        AudioDeck {
            clips: None,
            buffer_out: vec![Vec::<f32>::new(); 2],
        }
    }

    pub fn load_clip(&mut self, new_clip: AudioClip, mut new_vec: Owned<Vec<AudioClip>>) {
        // new_vec has a capacity enough for the old clips plus new_clip without
        // allocating on push, so move the old clips into new_vec.
        if let Some(clips) = &mut self.clips {
            for _ in 0..clips.len() {
                new_vec.push(clips.pop().unwrap());
            }
        }
        new_vec.push(new_clip);
        new_vec.sort_unstable_by(|a, b| {
            a.start_on_timeline_frames
                .partial_cmp(&b.start_on_timeline_frames)
                .unwrap()
        });
        self.clips = Some(new_vec);
    }

    pub fn seek_clip(&mut self, clip_index: usize, diff_seconds: f32) {
        self.clips.as_mut().unwrap()[clip_index].seek(diff_seconds);
    }

    pub fn process(&mut self, playhead_frames: f32) {
        let mut any_clips_processed = false;
        if let Some(clips) = &mut self.clips {
            for clip in clips.iter_mut() {
                let clip_processed = clip.process(
                    &mut self.buffer_out,
                    playhead_frames,
                );
                if !any_clips_processed && clip_processed {
                    any_clips_processed = true;
                }
            }
        }
        if !any_clips_processed {
            for channel in self.buffer_out.iter_mut() {
                channel.fill(0f32);
            }
        }
    }

    pub fn set_tempo_ratio(&mut self, tempo_ratio: f32) {
        if let Some(clips) = &mut self.clips {
            for clip in clips.iter_mut() {
                clip.set_tempo_ratio(tempo_ratio);
            }
        }
    }

    pub fn set_buffer_size(&mut self, buffer_size_frames: usize) {
        for channel in &mut self.buffer_out {
            channel.resize(buffer_size_frames, 0f32);
        }

        if let Some(clips) = &mut self.clips {
            for clip in clips.iter_mut() {
                clip.set_buffer_size(buffer_size_frames);
            }
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: usize) {
        if let Some(clips) = &mut self.clips {
            for clip in clips.iter_mut() {
                clip.set_sample_rate(sample_rate);
            }
        }
    }
}

