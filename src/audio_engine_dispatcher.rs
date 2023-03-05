use crate::read_metadata;
use crate::AudioClip;
use crate::AudioClipPlay;
use crate::Metadata;
use rtrb::{Consumer, Producer};
use std::any::Any;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::{AudioEngineToGUIMessage, GuiToAudioMessage};

#[derive(Clone, Default, Debug)]
pub struct Deck {
    pub deck_short: char,
    pub tempo: f32,
    pub length: f32,
    pub playhead: f32,
    pub metadata: Metadata,
}

impl Deck {
    pub fn with_deck_short(deck_short: char) -> Self {
        Deck {
            deck_short,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug)]
pub struct State {
    pub sample_rate: usize,
    pub buffer_size_frames: usize,
    pub time_elapsed: f32,
    pub decks: [Deck; 4],
}

impl Default for State {
    fn default() -> Self {
        let deck_a = Deck::with_deck_short('A');
        let deck_b = Deck::with_deck_short('B');
        let deck_c = Deck::with_deck_short('C');
        let deck_d = Deck::with_deck_short('D');
        Self {
            sample_rate: 0,
            buffer_size_frames: 0,
            time_elapsed: 0.0,
            decks: [deck_a, deck_b, deck_c, deck_d],
        }
    }
}

pub struct AudioEngineDispatcher {
    stop: Arc<AtomicBool>,
    to_audio_dispatcher_thread: JoinHandle<()>,
    from_audio_dispatcher_thread: JoinHandle<()>,
    to_audio_mpsc_tx: crossbeam::channel::Sender<GuiToAudioMessage>,
    from_audio_mpsc_rx: crossbeam::channel::Receiver<AudioEngineToGUIMessage>,
    from_audio_mpsc_tx: crossbeam::channel::Sender<AudioEngineToGUIMessage>,
    pub state: State,
}

impl AudioEngineDispatcher {
    pub fn new(
        mut from_audio_rx: Consumer<AudioEngineToGUIMessage>,
        mut to_audio_tx: Producer<GuiToAudioMessage>,
    ) -> Self {
        let (to_audio_mpsc_tx, to_audio_mpsc_rx) = crossbeam::channel::bounded(2048);
        let (from_audio_mpsc_tx, from_audio_mpsc_rx) = crossbeam::channel::bounded(2048);

        let stop = Arc::new(AtomicBool::new(false));

        let cloned_stop = stop.clone();
        let to_audio_dispatcher_thread = std::thread::spawn(move || {
            debug!("to_audio_dispatcher_thread started");
            while cloned_stop.load(Ordering::Relaxed) == false {
                if let Ok(to_audio_message) = to_audio_mpsc_rx.recv() {
                    to_audio_tx.push(to_audio_message).unwrap();
                }
            }
            debug!("to_audio_dispatcher_thread stopped");
        });

        let cloned_stop = stop.clone();
        let from_audio_mpsc_tx_clone = from_audio_mpsc_tx.clone();
        let from_audio_dispatcher_thread = std::thread::spawn(move || {
            debug!("from_audio_dispatcher_thread started");
            while cloned_stop.load(Ordering::Relaxed) == false {
                if let Ok(message) = from_audio_rx.pop() {
                    from_audio_mpsc_tx_clone.send(message).unwrap();
                } else {
                    std::thread::sleep(Duration::from_millis(30));
                }
            }
            debug!("from_audio_dispatcher_thread stopped");
        });

        Self {
            stop,
            to_audio_dispatcher_thread,
            from_audio_dispatcher_thread,
            to_audio_mpsc_tx,
            from_audio_mpsc_rx,
            from_audio_mpsc_tx,
            state: State::default(),
        }
    }

    pub fn calculate_state(&mut self) {
        let mut state_changed = false;
        while let Ok(message) = self.from_audio_mpsc_rx.try_recv() {
            state_changed = true;
            match message {
                AudioEngineToGUIMessage::BufferSizeChanged(buffer_size_frames) => {
                    debug!("BufferSizeChanged: {}", buffer_size_frames);
                    self.state.buffer_size_frames = buffer_size_frames;
                }
                AudioEngineToGUIMessage::SampleRateChanged(sample_rate) => {
                    debug!("SampleRateChanged: {}", sample_rate);
                    self.state.sample_rate = sample_rate;
                }
                AudioEngineToGUIMessage::ElapsedTime(time) => {
                    self.state.time_elapsed = time;
                    //info!("ElapsedTime: {}", time);
                }
                AudioEngineToGUIMessage::Playheads(playheads) => {
                    for i in 0..playheads.len() {
                        self.state.decks[i].playhead = playheads[i];
                    }
                }
                AudioEngineToGUIMessage::TempoChanged(deck_index, tempo) => {
                    self.state.decks[deck_index].tempo = tempo;
                }
                AudioEngineToGUIMessage::LengthChanged(deck_index, length) => {
                    self.state.decks[deck_index].length = length;
                }
                AudioEngineToGUIMessage::MetadataChanged(deck_index, metadata) => {
                    self.state.decks[deck_index].metadata = metadata;
                }
            }
        }

        if state_changed {
            //debug!("calculate_state: state_changed: {:?}", self.state);
        }
    }

    pub fn load_clip(&self, deck_index: usize, path: String) {
        let state = self.state.clone();
        let to_audio_mpsc_tx = self.to_audio_mpsc_tx.clone();
        let from_audio_mpsc_tx = self.from_audio_mpsc_tx.clone();
        std::thread::spawn(move || {
            let dialog_opened = std::time::Instant::now();
            let start_on_timeline_seconds =
                state.time_elapsed + dialog_opened.elapsed().as_secs_f32();

            let metadata = read_metadata(&path).unwrap();
            from_audio_mpsc_tx
                .send(AudioEngineToGUIMessage::MetadataChanged(
                    deck_index, metadata,
                ))
                .expect("GUI to audio channel full!");

            let audio_clip = AudioClip::new(
                Path::new(&path),
                state.sample_rate,
                state.buffer_size_frames,
                start_on_timeline_seconds,
                0.0,
                None,
            );

            let length = audio_clip.length.clone();
            to_audio_mpsc_tx
                .send(GuiToAudioMessage::LoadClip {
                    deck_index,
                    clip: audio_clip,
                })
                .expect("GUI to audio channel full!");

            debug!("load_clip: length: {}", length);
        });
    }

    pub fn play_pause(&mut self, deck_index: usize, play: AudioClipPlay) {
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::PlayPauseClip { deck_index, play })
            .expect("GUI to audio channel full!");
    }

    pub fn seek(&mut self, deck_index: usize, diff_seconds: f32) {
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::ClipMoved {
                deck_index,
                diff_seconds,
            })
            .expect("GUI to audio channel full!");
    }
    pub fn tempo(&mut self, deck_index: usize, value: f32) {
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::TempoChanged { deck_index, value })
            .expect("GUI to audio channel full!");
    }

    pub fn stop(self) -> Result<(), Box<dyn Any + Send>> {
        self.stop.store(true, Ordering::Relaxed);
        self.to_audio_dispatcher_thread.join()?;
        self.from_audio_dispatcher_thread.join()?;
        Ok(())
    }
}
