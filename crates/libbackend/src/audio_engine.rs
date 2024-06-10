use libmetadata::Metadata;
use libplayer::{csv_writer::CSVWriter, Player, PlayerAction, PlayerState};
use thiserror::Error;
use tracing::{debug, error};
use waveform::{calculate_waveform, Waveform};

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};
use std::sync::Arc;
use std::time::Duration;

use crate::{
    backend::BackendAction,
    library::LibraryAction,
    midimapping::{
        midi_mapping::{Action, SendMidi},
        registered_midi_mappings, Midi, MidiMapping, MidiMappings,
    },
};

const JOB_LOOP_SLEEP: Duration = Duration::from_millis(1000 / 60);

#[derive(Debug)]
pub enum GuiToAudioMessage {
    Deck {
        deck_index: usize,
        time: u32,
        player_action: PlayerAction,
    },
    AllDecks {
        time: u32,
        player_action: PlayerAction,
    },
    CloneDeck {
        from: usize,
        to: usize,
    },
}

#[derive(Debug)]
pub enum AudioEngineToGUIMessage {
    MetadataChanged(usize, Metadata),
    PlayerStates([PlayerState; 4]),
    Waveform(usize, Waveform),
    LibraryAction(LibraryAction),
    BackendAction(BackendAction),
}

#[derive(Error, Debug)]
pub enum AudioEngineError {}

/// AudioEngine is the central entry point into the audio processing code.
/// When the audio backend API (currently only JACK) requests new buffers
/// of audio to pass to the audio interface, AudioEngine is responsible for
/// telling everything that generates audio to do so, then mixing the signals
/// into buffers that get passed to the audio backend (currently only
/// JackProcessHandler).
pub struct AudioEngine {
    decks: [Player; 4],

    to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
    from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,

    send_job: rtrb::Producer<Job>,
    recv_job_result: rtrb::Consumer<JobResult>,

    midi_mappings: MidiMappings,

    /// The number of frames in the current process cycle.
    frame_count: u32,

    csv_writer: CSVWriter,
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

        let midi_mappings = registered_midi_mappings();
        AudioEngine {
            decks,
            to_gui_tx,
            from_gui_rx,

            send_job,
            recv_job_result,
            midi_mappings,

            frame_count: 0,
            csv_writer: CSVWriter::new(),
        }
    }

    pub fn set_frame_count(&mut self, frame_count: u32) {
        self.frame_count = frame_count
    }

    pub fn on_midi(
        &mut self,
        midi_mapping_index: usize,
        midi: Midi,
        send_midi: SendMidi,
    ) -> Result<(), AudioEngineError> {
        debug!(
            "index={midi_mapping_index} midi={midi:?} frame_count={} time={}",
            self.frame_count, midi.time
        );
        if midi.status() == 0xB && midi.note() == 0x51 {
            self.csv_writer
                .write(format!("{},{}", self.frame_count + midi.time, midi.value()))
                .unwrap()
        }

        let mut send_action = AudioEngine::make_send_action(&mut self.decks, &mut self.to_gui_tx);
        match self.midi_mappings.get_mut(midi_mapping_index) {
            Some(midi_mapping) => {
                match midi_mapping.on_midi_in(&(), &mut send_action, send_midi, midi) {
                    Ok(()) => (),
                    Err(err) => error!("Error in midi mapping. err={err:?}"),
                }
            }
            None => todo!(),
        };
        Ok(())
    }

    pub fn make_send_action<'a>(
        decks: &'a mut [Player; 4],
        to_gui_tx: &'a mut rtrb::Producer<AudioEngineToGUIMessage>,
    ) -> impl FnMut(Action) + 'a {
        |action: Action| {
            debug!("send_action action={action:?}");
            match action {
                Action::Player {
                    deck_index,
                    time,
                    player_action,
                } => match decks.get_mut(deck_index) {
                    Some(deck) => deck.action(time, player_action),
                    None => error!("Invalid deck index: {deck_index}"),
                },
                Action::Library(library_action) => to_gui_tx
                    .push(AudioEngineToGUIMessage::LibraryAction(library_action))
                    .expect("channel full"),
                Action::Backend(backend_action) => to_gui_tx
                    .push(AudioEngineToGUIMessage::BackendAction(backend_action))
                    .expect("channel full"),
                Action::AllPlayer {
                    time,
                    player_action,
                } => decks
                    .iter_mut()
                    .for_each(|d| d.action(time, player_action.clone())),
            };
        }
    }

    pub fn before_process(&mut self) {
        self.process_gui_messages();
    }

    pub fn before_process_midi_mapping(&mut self, midi_mapping_index: usize, send_midi: SendMidi) {
        let mut send_action = AudioEngine::make_send_action(&mut self.decks, &mut self.to_gui_tx);
        let midi_mapping = self.midi_mappings.get_mut(midi_mapping_index);
        if let Some(midi_mapping) = midi_mapping {
            midi_mapping.before_process(&(), &mut send_action, send_midi);
        }
    }

    pub fn process(
        &mut self,
        buffers_out_interleaved: [&mut [f32]; 8],
        sample_rate_out: usize,
    ) -> [PlayerState; 4] {
        //assert_no_alloc::assert_no_alloc(|| {

        // TODO: use no_denormals crate
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            _MM_SET_FLUSH_ZERO_MODE(_MM_FLUSH_ZERO_ON);
        }

        let [out_deck_a_l, out_deck_a_r, out_deck_b_l, out_deck_b_r, out_deck_c_l, out_deck_c_r, out_deck_d_l, out_deck_d_r] =
            buffers_out_interleaved;

        {
            let mut decks = &mut self.decks;
            decks[0]
                .proceed_and_fill_buffer(out_deck_a_l, out_deck_a_r, sample_rate_out)
                .expect("failed");
            decks[1]
                .proceed_and_fill_buffer(out_deck_b_l, out_deck_b_r, sample_rate_out)
                .expect("failed");
            decks[2]
                .proceed_and_fill_buffer(out_deck_c_l, out_deck_c_r, sample_rate_out)
                .expect("failed");
            decks[3]
                .proceed_and_fill_buffer(out_deck_d_l, out_deck_d_r, sample_rate_out)
                .expect("failed");
        }

        let mut states = [
            PlayerState::default(),
            PlayerState::default(),
            PlayerState::default(),
            PlayerState::default(),
        ];

        #[allow(clippy::needless_range_loop)]
        {
            for (i, deck) in self.decks.iter_mut().enumerate() {
                while let Some(event) = deck.event() {
                    debug!("Event {:?} on deck {}", event, i);
                    match event {
                        libplayer::PlayerEvent::FileLoaded => {
                            if let Some(ref samples) = deck.sample_loader.samples {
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
                        libplayer::PlayerEvent::ResamplerReady => todo!(),
                    }
                }
                states[i] = deck.state;
            }
        }

        states
    }

    pub fn after_process_midi_mapping(&mut self, midi_mapping_index: usize, send_midi: SendMidi) {
        let mut send_action = AudioEngine::make_send_action(&mut self.decks, &mut self.to_gui_tx);
        let midi_mapping = self.midi_mappings.get_mut(midi_mapping_index);
        if let Some(midi_mapping) = midi_mapping {
            midi_mapping.after_process(&(), &mut send_action, send_midi);
        }
    }

    pub fn after_process(&mut self, states: [PlayerState; 4]) {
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
                GuiToAudioMessage::Deck {
                    deck_index,
                    player_action,
                    time,
                } => {
                    self.decks
                        .get_mut(deck_index)
                        .expect("Tried to move a clip on a deck that does not exist.")
                        .action(time, player_action);
                }
                GuiToAudioMessage::AllDecks {
                    time,
                    player_action,
                } => self
                    .decks
                    .iter_mut()
                    .for_each(|deck| deck.action(time, player_action.clone())),
                GuiToAudioMessage::CloneDeck { from, to } => {
                    let (from, to) = get_two_mut_players(&mut self.decks, from, to);
                    from.clone_from_player(to).expect("Failed cloning deck");
                }
            }
        }
    }

    pub(crate) fn midi_mappings(&self) -> &[Box<dyn MidiMapping + Send>] {
        &self.midi_mappings
    }
}

// Get two mutable references of an array
fn get_two_mut_players<'a>(
    arr: &'a mut [Player; 4],
    a_pos: usize,
    b_pos: usize,
) -> (&'a mut Player, &'a mut Player) {
    assert_ne!(a_pos, b_pos, "a_pos is not allowed to equal b_pos");
    if a_pos < b_pos {
        let (a, b) = arr.split_at_mut(b_pos);
        (&mut a[a_pos], &mut b[0])
    } else {
        let (b, a) = arr.split_at_mut(a_pos);
        (&mut a[0], &mut b[b_pos])
    }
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
