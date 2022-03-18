use std::time::Duration;
use crate::AudioClipPlay;
use crate::AudioClip;
use std::path::PathBuf;
use std::any::Any;
use std::path::Path;
use std::sync::Arc;
use rtrb::{Producer, Consumer};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

use crate::{GuiToAudioMessage, AudioEngineToGUIMessage};

#[derive(Clone, Default)]
pub struct Deck {
    pub deck_short: char,
    pub artist: String,
    pub title: String,
    pub bpm: f32,
    pub key: String,
    pub tempo: f32,
    pub length: f32,
    pub playhead: f32
}

#[derive(Clone)]
pub struct State {
    pub sample_rate: usize,
    pub buffer_size_frames: usize,
    pub time_elapsed: f32,
    pub decks: [Deck; 4]
}

impl Default for State {
    fn default() -> Self {
        let deck_a = Deck::default();
        let deck_b = Deck::default();
        let deck_c = Deck::default();
        let deck_d = Deck::default();
        Self {
            sample_rate: 0,
            buffer_size_frames: 0,
            time_elapsed: 0.0,
            decks: [deck_a, deck_b, deck_c, deck_d]
        }

    }
}

pub struct AudioEngineDispatcher {
    stop: Arc<AtomicBool>,
    from_audio_dispatcher_thread: JoinHandle<()>,
    to_audio_dispatcher_thread: JoinHandle<()>,
    from_audio_mpsc_rx: crossbeam::channel::Receiver<AudioEngineToGUIMessage>,
    to_audio_mpsc_tx: crossbeam::channel::Sender<GuiToAudioMessage>,
    pub state: State
}

impl AudioEngineDispatcher {
    pub fn new(mut from_audio_rx: Consumer<AudioEngineToGUIMessage>, mut to_audio_tx: Producer<GuiToAudioMessage>) -> Self {

        let (from_audio_mpsc_tx, from_audio_mpsc_rx) = crossbeam::channel::bounded(2048);
        let (to_audio_mpsc_tx, to_audio_mpsc_rx) = crossbeam::channel::bounded(2048);

        let stop = Arc::new(AtomicBool::new(false));

        let cloned_stop = stop.clone();
        let from_audio_dispatcher_thread = std::thread::spawn(move || {
            while cloned_stop.load(Ordering::Relaxed) {
                if let Ok(from_audio_rx_message) = from_audio_rx.pop() {
                    from_audio_mpsc_tx.send(from_audio_rx_message);
                } else {
                    std::thread::sleep(Duration::from_secs_f32(0.1));
                }
            }
        });
        let cloned_stop = stop.clone();
        let to_audio_dispatcher_thread = std::thread::spawn(move || {
            while cloned_stop.load(Ordering::Relaxed) {
                if let Ok(to_audio_message) = to_audio_mpsc_rx.recv() {
                    to_audio_tx.push(to_audio_message);
                }
            }
        });

        Self {
            stop,
            from_audio_dispatcher_thread,
            to_audio_dispatcher_thread,
            from_audio_mpsc_rx,
            to_audio_mpsc_tx,
            state: State::default()
        }
    }

    pub fn calculate_state(&mut self) {
        while let Ok(message) = self.from_audio_mpsc_rx.try_recv() {
            match message {
                AudioEngineToGUIMessage::BufferSizeChanged(buffer_size_frames) => {
                    debug!("BufferSizeChanged: {}", buffer_size_frames);
                    self.state.buffer_size_frames = buffer_size_frames;
                },
                AudioEngineToGUIMessage::SampleRateChanged(sample_rate) => {
                    debug!("SampleRateChanged: {}", sample_rate);
                    self.state.sample_rate = sample_rate;
                },
                AudioEngineToGUIMessage::ElapsedTime(time) => {
                    self.state.time_elapsed = time;
                    //info!("ElapsedTime: {}", time);
                },
                AudioEngineToGUIMessage::Playheads(playheads) => {
                    for i in 0..playheads.len() {
                        self.state.decks[i].playhead = playheads[i];
                    }
                }
            }

        }
    }

    pub fn load_clip(&self, deck_index: usize, path: String) {
        let state = self.state.clone();
        let to_audio_mpsc_tx = self.to_audio_mpsc_tx.clone();
        std::thread::spawn(move || {
            let dialog_opened = std::time::Instant::now();
            let start_on_timeline_seconds = state.time_elapsed + dialog_opened.elapsed().as_secs_f32();
            let audio_clip = AudioClip::new(
               Path::new(&path),
               state.sample_rate,
               state.buffer_size_frames,
                start_on_timeline_seconds,
                0.0,
                None,
            );

            to_audio_mpsc_tx.send(GuiToAudioMessage::LoadClip {
                deck_index: 0,
                clip: audio_clip,
            })
            .expect("GUI to audio channel full!");
        });
    }

    pub fn playPause(&mut self, deck_index: usize, play: AudioClipPlay) {
        self.to_audio_mpsc_tx.send(
            GuiToAudioMessage::PlayPauseClip {
                deck_index,
                play
            }
        )
        .expect("GUI to audio channel full!");

    }

    pub fn seek(&mut self, deck_index: usize, diff_seconds: f32) {
        self.to_audio_mpsc_tx.send(
            GuiToAudioMessage::ClipMoved {
                deck_index,
                diff_seconds
            }
        )
        .expect("GUI to audio channel full!");
    }

    pub fn stop(self) -> Result<(), Box<dyn Any + Send>> {
        self.stop.store(true, Ordering::Relaxed);        
        self.from_audio_dispatcher_thread.join()?;
        self.to_audio_dispatcher_thread.join()?;
        Ok(())
    }
}
