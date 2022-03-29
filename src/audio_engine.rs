use crate::Metadata;
use crate::AudioClipPlay;
use crate::AudioClip;
use crate::audio_deck::AudioDeck;
use crate::jack_backend::JackNotification;
use std::sync::mpsc;

#[cfg(target_arch = "x86")]
use std::arch::x86::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};

#[derive(Debug)]
pub enum GuiToAudioMessage {
    LoadClip {
        deck_index: usize,
        clip: AudioClip,
    },
    PlayPauseClip {
        deck_index: usize,
        play: AudioClipPlay,
    },
    TempoChanged {
        deck_index: usize,
        value: f32,
    },
    ClipMoved {
        deck_index: usize,
        diff_seconds: f32,
    },
}

#[derive(Debug)]
pub enum AudioEngineToGUIMessage {
    ElapsedTime(f32),
    BufferSizeChanged(usize),
    SampleRateChanged(usize),
    Playheads([f32; 4]),
    // Tempo Changed for deck with index
    TempoChanged(usize, f32),
    LengthChanged(usize, f32),
    MetadataChanged(usize, Metadata)
}

/// AudioEngine is the central entry point into the audio processing code.
/// When the audio backend API (currently only JACK) requests new buffers
/// of audio to pass to the audio interface, AudioEngine is responsible for
/// telling everything that generates audio to do so, then mixing the signals
/// into buffers that get passed to the audio backend (currently only
/// JackProcessHandler).
pub struct AudioEngine {
    pub buffer_out: Vec<Vec<f32>>,
    decks: Vec<AudioDeck>,
    sample_rate: usize,
    jack_notification_rx: Option<mpsc::Receiver<JackNotification>>,

    to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
    from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,
    playhead_frames: f32,
}

impl AudioEngine {
    pub fn new(
        to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
        from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,
    ) -> AudioEngine {
        let mut decks: Vec<AudioDeck> = Vec::with_capacity(8); 
        for _ in 0..4 {
            decks.push(AudioDeck::new());
        }

        AudioEngine {
            buffer_out: vec![Vec::<f32>::new(); 8],
            decks,
            sample_rate: 0,
            jack_notification_rx: None,
            to_gui_tx,
            from_gui_rx,
            playhead_frames: 0f32,
        }
    }

    pub fn process(&mut self) {
        //assert_no_alloc::assert_no_alloc(|| {
            
            #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
            unsafe {
                _MM_SET_FLUSH_ZERO_MODE(_MM_FLUSH_ZERO_ON);
            }

            if let Some(rx) = &self.jack_notification_rx {
                if let Ok(message) = rx.try_recv() {
                    match message {
                        JackNotification::SampleRateChanged(sample_rate) => {
                            debug!("SampleRateChanged {}", sample_rate);
                            self.sample_rate = sample_rate;
                            for deck in self.decks.iter_mut() {
                                deck.set_sample_rate(sample_rate);
                            }
                            self.to_gui_tx
                                .push(AudioEngineToGUIMessage::SampleRateChanged(sample_rate))
                                .unwrap();
                        }
                    }
                }
            }

            while self.from_gui_rx.slots() > 0 {
                match self.from_gui_rx.pop().unwrap() {
                    GuiToAudioMessage::LoadClip {
                        deck_index,
                        clip,
                    } => {
                        let deck = self.decks
                            .get_mut(deck_index)
                            .expect("Tried to load a clip to a deck that does not exist.");
                        
                        deck.load_clip(clip);
                        if let Some(clip) = &deck.clip {
                            self.to_gui_tx
                                .push(AudioEngineToGUIMessage::TempoChanged(deck_index, clip.tempo_ratio))
                                .unwrap();
                            self.to_gui_tx
                                .push(AudioEngineToGUIMessage::LengthChanged(deck_index, clip.length))
                                .unwrap();
                            
                        }
                    }
                    GuiToAudioMessage::PlayPauseClip {
                        deck_index,
                        play
                    } => {
                        let deck = self.decks
                            .get_mut(deck_index)
                            .expect("Tried to load a clip to a deck that does not exist.");
                        deck.set_play(play);

                    }
                    GuiToAudioMessage::TempoChanged { deck_index, value } => {
                        let deck = self.decks
                            .get_mut(deck_index)
                            .expect("Tried to set volume of a deck that does not exist.");
                        if let Some(new_tempo)= deck.set_tempo_ratio(value) {
                            self.to_gui_tx
                                .push(AudioEngineToGUIMessage::TempoChanged(deck_index, new_tempo))
                                .unwrap();
                        }
                    }
                    GuiToAudioMessage::ClipMoved {
                        deck_index,
                        diff_seconds,
                    } => {
                        let deck = self.decks
                            .get_mut(deck_index)
                            .expect("Tried to move a clip on a deck that does not exist.");
                        deck.seek_clip(diff_seconds);
                    }
                }
            }

            for channel in self.buffer_out.iter_mut() {
                channel.fill(0f32);
            }

            let mut playheads = [0.0 as f32; 4];

            let mut index_output = 0;
            let mut index_deck = 0;
            for deck in self.decks.iter_mut() {
                let playhead = deck.process();
                playheads[index_deck] = playhead;

                for c in 0..deck.buffer_out.len() {
                    for (i, sample) in deck.buffer_out[c].iter().enumerate() {
                        self.buffer_out[index_output][i] += sample;
                    }
                    index_output = index_output + 1;

                }
                index_deck = index_deck + 1;            
            }

            self.playhead_frames += self.buffer_out[0].len() as f32;
            let _ = self.to_gui_tx.push(AudioEngineToGUIMessage::ElapsedTime(
                self.playhead_frames / self.sample_rate as f32,
            ));
            let _ = self.to_gui_tx.push(AudioEngineToGUIMessage::Playheads(
                playheads
            ));
        //})
    }

    pub fn set_buffer_size(&mut self, buffer_size_frames: usize) {
        for channel in &mut self.buffer_out {
            channel.resize(buffer_size_frames, 0f32);
        }

        for deck in self.decks.iter_mut() {
            deck.set_buffer_size(buffer_size_frames);
        }

        let _ = self
            .to_gui_tx
            .push(AudioEngineToGUIMessage::BufferSizeChanged(
                buffer_size_frames,
            ));
    }

    pub fn set_jack_notification_rx(&mut self, rx: mpsc::Receiver<JackNotification>) {
        self.jack_notification_rx = Some(rx);
    }
}

