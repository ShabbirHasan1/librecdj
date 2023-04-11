use libplayer::{Player, PlayerAction, PlayerState};
use tracing::debug;
use waveform::{calculate_waveform, Waveform};

use crate::read_metadata;
use crate::Metadata;

#[cfg(target_arch = "x86")]
use std::arch::x86::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};
use std::sync::Arc;
use std::time::Duration;

const JOB_LOOP_SLEEP: Duration = Duration::from_millis(1000 / 60);

#[derive(Debug)]
pub enum GuiToAudioMessage {
    LoadFile {
        deck_index: usize,
        path: String,
        sync_bpm: Option<f32>,
    },
    Deck(usize, PlayerAction),
}

#[derive(Debug)]
pub enum AudioEngineToGUIMessage {
    MetadataChanged(usize, Metadata),
    PlayerStates([PlayerState; 4]),
    Waveform(usize, Waveform),
}

/// AudioEngine is the central entry point into the audio processing code.
/// When the audio backend API (currently only JACK) requests new buffers
/// of audio to pass to the audio interface, AudioEngine is responsible for
/// telling everything that generates audio to do so, then mixing the signals
/// into buffers that get passed to the audio backend (currently only
/// JackProcessHandler).
pub struct AudioEngine {
    decks: [Player; 4],
    waveforms: [Option<Waveform>; 4],

    to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
    from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,

    send_job: rtrb::Producer<Job>,
    recv_job_result: rtrb::Consumer<JobResult>,
}

impl AudioEngine {
    pub fn new(
        to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
        from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,
    ) -> AudioEngine {
        let decks = [Player::new(), Player::new(), Player::new(), Player::new()];

        let (send_job, recv_job) = rtrb::RingBuffer::new(8);
        let (send_job_result, recv_job_result) = rtrb::RingBuffer::new(8);

        std::thread::spawn(move || {
            let mut recv_job = recv_job;
            let mut send_job_result = send_job_result;

            loop {
                if let Ok(job) = recv_job.pop() {
                    match job {
                        Job::CalculateWaveform {
                            deck_index,
                            stereo_samples,
                            sample_rate,
                        } => {
                            let waveform = calculate_waveform(stereo_samples, sample_rate, 64);
                            send_job_result
                                .push(JobResult::Waveform(deck_index, waveform))
                                .expect("Failed sending job result");
                        }
                    }
                } else {
                    std::thread::sleep(JOB_LOOP_SLEEP);
                }
            }
        });

        AudioEngine {
            decks,
            to_gui_tx,
            from_gui_rx,

            waveforms: [None, None, None, None],

            send_job,
            recv_job_result,
        }
    }

    pub fn process(&mut self, buffers_out_interleaved: [&mut [f32]; 8], sample_rate_out: usize) {
        //assert_no_alloc::assert_no_alloc(|| {

        self.process_gui_messages();

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            _MM_SET_FLUSH_ZERO_MODE(_MM_FLUSH_ZERO_ON);
        }

        let [out_deck_a_l, out_deck_a_r, out_deck_b_l, out_deck_b_r, out_deck_c_l, out_deck_c_r, out_deck_d_l, out_deck_d_r] =
            buffers_out_interleaved;

        self.decks[0]
            .proceed_and_fill_buffer(out_deck_a_l, out_deck_a_r, sample_rate_out)
            .expect("failed");
        self.decks[1]
            .proceed_and_fill_buffer(out_deck_b_l, out_deck_b_r, sample_rate_out)
            .expect("failed");
        self.decks[2]
            .proceed_and_fill_buffer(out_deck_c_l, out_deck_c_r, sample_rate_out)
            .expect("failed");
        self.decks[3]
            .proceed_and_fill_buffer(out_deck_d_l, out_deck_d_r, sample_rate_out)
            .expect("failed");

        let mut states = [
            PlayerState::default(),
            PlayerState::default(),
            PlayerState::default(),
            PlayerState::default(),
        ];

        for i in 0..4 {
            while let Some(event) = self.decks[i].event() {
                debug!("Event {:?} on deck {}", event, i);
                match event {
                    libplayer::Event::FileLoaded => {
                        if let Some(samples) = &self.decks[i].sample_loader.samples {
                            let stereo_samples = samples.samples.clone();
                            let sample_rate = samples.rate;
                            self.send_job
                                .push(Job::CalculateWaveform {
                                    deck_index: i,
                                    stereo_samples,
                                    sample_rate,
                                })
                                .expect("Failed sending job");
                        }
                        debug!("Fil");
                    }
                    libplayer::Event::ResamplerReady => todo!(),
                }
            }
            states[i] = self.decks[i].state;
        }

        while let Ok(job_result) = self.recv_job_result.pop() {
            match job_result {
                JobResult::Waveform(deck_index, waveform) => {
                    self.to_gui_tx
                        .push(AudioEngineToGUIMessage::Waveform(deck_index, waveform))
                        .ok();
                }
            }
        }

        self.to_gui_tx
            .push(AudioEngineToGUIMessage::PlayerStates(states))
            .ok();
    }

    fn process_gui_messages(&mut self) {
        while self.from_gui_rx.slots() > 0 {
            match self.from_gui_rx.pop().unwrap() {
                GuiToAudioMessage::LoadFile {
                    deck_index,
                    path,
                    sync_bpm,
                } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to load a clip to a deck that does not exist.");

                    let mut tempo = 1.0;
                    let metadata = read_metadata(&path).unwrap_or_default();
                    if metadata.bpm > 0.0 {
                        if let Some(sync_bpm) = sync_bpm {
                            tempo = calculate_tempo_to_match_bpm(metadata.bpm, sync_bpm);
                        }
                    }

                    self.to_gui_tx
                        .push(AudioEngineToGUIMessage::MetadataChanged(
                            deck_index, metadata,
                        ))
                        .expect("GUI to audio channel full!");

                    deck.action(PlayerAction::Load(path));
                    deck.action(PlayerAction::Tempo(libplayer::TempoKind::Absolute(tempo)));
                }
                GuiToAudioMessage::Deck(deck_index, player_action) => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to move a clip on a deck that does not exist.");
                    deck.action(player_action);
                }
            }
        }
    }
}

fn calculate_tempo_to_match_bpm(original_bpm: f32, target_bpm: f32) -> f32 {
    target_bpm / original_bpm
}

enum Job {
    CalculateWaveform {
        deck_index: usize,
        stereo_samples: Arc<Vec<Vec<f32>>>,
        sample_rate: usize,
    },
}

enum JobResult {
    Waveform(usize, Waveform),
}

#[cfg(test)]
mod tests {
    use crate::audio_engine::calculate_tempo_to_match_bpm;

    #[test]
    fn test_calculate_tempo_to_match_bpm() {
        assert_eq!(calculate_tempo_to_match_bpm(100.0, 200.0), 2.0);
        assert_eq!(calculate_tempo_to_match_bpm(100.0, 50.0), 0.5);
    }
}
