use crate::{
    audio_engine,
    midimapping::{registered_midi_mappings, Midi, MidiMapping, MAX_MIDI},
};

use jack::{Client, MidiWriter, Port, RawMidi};
use tracing::{debug, info};

/// JackProcessHandler responds to JACK's requests to generate new buffers
/// of audio to pass to the audio interface (or another JACK client).
struct JackProcessHandler {
    audio_engine: audio_engine::AudioEngine,
    out_deck_a_l: jack::Port<jack::AudioOut>,
    out_deck_a_r: jack::Port<jack::AudioOut>,
    out_deck_b_l: jack::Port<jack::AudioOut>,
    out_deck_b_r: jack::Port<jack::AudioOut>,
    out_deck_c_l: jack::Port<jack::AudioOut>,
    out_deck_c_r: jack::Port<jack::AudioOut>,
    out_deck_d_l: jack::Port<jack::AudioOut>,
    out_deck_d_r: jack::Port<jack::AudioOut>,

    midi_mappings: Vec<Box<dyn MidiMapping + Send>>,
    ports_midi_in: PortsMidiIn,
    ports_midi_out: PortsMidiOut,
}

impl JackProcessHandler {
    #[allow(clippy::too_many_arguments)]
    fn new(
        audio_engine: audio_engine::AudioEngine,
        out_deck_a_l: jack::Port<jack::AudioOut>,
        out_deck_a_r: jack::Port<jack::AudioOut>,
        out_deck_b_l: jack::Port<jack::AudioOut>,
        out_deck_b_r: jack::Port<jack::AudioOut>,
        out_deck_c_l: jack::Port<jack::AudioOut>,
        out_deck_c_r: jack::Port<jack::AudioOut>,
        out_deck_d_l: jack::Port<jack::AudioOut>,
        out_deck_d_r: jack::Port<jack::AudioOut>,

        midi_mappings: Vec<Box<dyn MidiMapping + Send>>,
        ports_midi_in: PortsMidiIn,
        ports_midi_out: PortsMidiOut,
    ) -> JackProcessHandler {
        JackProcessHandler {
            audio_engine,
            out_deck_a_l,
            out_deck_a_r,
            out_deck_b_l,
            out_deck_b_r,
            out_deck_c_l,
            out_deck_c_r,
            out_deck_d_l,
            out_deck_d_r,

            midi_mappings,
            ports_midi_in,
            ports_midi_out,
        }
    }

    fn handle_midi(&mut self, client: &jack::Client, ps: &jack::ProcessScope) {
        // Get all midi out writers in advance as they
        // clean the midi buffer whenever a new one is get.
        let mut midi_out_writers: Vec<MidiWriter<'_>> = self
            .ports_midi_out
            .iter_mut()
            .map(|midi_out_port| midi_out_port.writer(ps))
            .collect();

        for (i, midi_mapping) in self.midi_mappings.iter_mut().enumerate() {
            let midi_in_port = self.ports_midi_in.get(i).unwrap();
            let midi_out_writer = midi_out_writers.get_mut(i).unwrap();
            let mut send_midi = |midi: Midi| {
                debug!("Send midi: {midi:?}");
                midi_out_writer
                    .write(&RawMidi {
                        time: 0,
                        bytes: &midi.data[..],
                    })
                    .expect("Failed sending midi");
            };
            for midi in midi_in_port.iter(ps) {
                let midi: Midi = jack_midi_to_midi(midi);
                debug!("Midi in: {midi:?}");
                if let Err(err) = midi_mapping.on_midi_in(&mut self.dsp, &mut send_midi, midi) {
                    debug!("Error in midi_mapping.on_midi_in(): {}", err);
                }
                // state_changed = true;
            }
        }
    }
}

impl jack::ProcessHandler for JackProcessHandler {
    fn process(&mut self, client: &jack::Client, ps: &jack::ProcessScope) -> jack::Control {
        //assert_no_alloc::assert_no_alloc(|| {

        let sample_rate_out = client.sample_rate();

        self.handle_midi(client, ps);

        self.audio_engine.process(
            [
                self.out_deck_a_l.as_mut_slice(ps),
                self.out_deck_a_r.as_mut_slice(ps),
                self.out_deck_b_l.as_mut_slice(ps),
                self.out_deck_b_r.as_mut_slice(ps),
                self.out_deck_c_l.as_mut_slice(ps),
                self.out_deck_c_r.as_mut_slice(ps),
                self.out_deck_d_l.as_mut_slice(ps),
                self.out_deck_d_r.as_mut_slice(ps),
            ],
            sample_rate_out,
        );
        jack::Control::Continue
    }

    fn buffer_size(&mut self, _: &jack::Client, buffer_size_frames: jack::Frames) -> jack::Control {
        info!("buffer size changed to {buffer_size_frames} frames");
        jack::Control::Continue
    }
}

/// JackBackend initializes a new JACK client, creates and connects its ports,
/// and tells JACK to start processing.
pub struct JackBackend {
    _async_client: jack::AsyncClient<(), JackProcessHandler>,
}

impl JackBackend {
    pub fn new(audio_engine: audio_engine::AudioEngine) -> JackBackend {
        let (jack_client, _status) =
            jack::Client::new("librecdj", jack::ClientOptions::NO_START_SERVER).unwrap();

        macro_rules! register_port_audio_out {
            ($name:expr) => {
                jack_client
                    .register_port($name, jack::AudioOut)
                    .expect(&format!("Failed registering audio out port {}", $name))
            };
        }
        let out_deck_a_l = register_port_audio_out!("deck_a_L");
        let out_deck_a_r = register_port_audio_out!("deck_a_R");
        let out_deck_b_l = register_port_audio_out!("deck_b_L");
        let out_deck_b_r = register_port_audio_out!("deck_b_R");
        let out_deck_c_l = register_port_audio_out!("deck_c_L");
        let out_deck_c_r = register_port_audio_out!("deck_c_R");
        let out_deck_d_l = register_port_audio_out!("deck_d_L");
        let out_deck_d_r = register_port_audio_out!("deck_d_R");

        let (midi_mappings, ports_midi_in, ports_midi_out) = jack_register_midi_ports(&jack_client);

        let process_handler = JackProcessHandler::new(
            audio_engine,
            out_deck_a_l,
            out_deck_a_r,
            out_deck_b_l,
            out_deck_b_r,
            out_deck_c_l,
            out_deck_c_r,
            out_deck_d_l,
            out_deck_d_r,
            midi_mappings,
            ports_midi_in,
            ports_midi_out,
        );
        let async_client = jack_client.activate_async((), process_handler).unwrap();
        // activate_async consumes the client but it is still needed below.

        JackBackend {
            _async_client: async_client,
        }
    }
}

pub type MidiMappings = Vec<Box<dyn MidiMapping + Send>>;
pub type PortsMidiIn = Vec<Port<jack::MidiIn>>;
pub type PortsMidiOut = Vec<Port<jack::MidiOut>>;

pub fn jack_register_midi_ports(jack_client: &Client) -> (MidiMappings, PortsMidiIn, PortsMidiOut) {
    macro_rules! register_port_midi_in {
        ($name:expr) => {
            jack_client
                .register_port($name, jack::MidiIn)
                .expect(&format!("Failed registering midi in port {}", $name))
        };
    }
    macro_rules! register_port_midi_out {
        ($name:expr) => {
            jack_client
                .register_port($name, jack::MidiOut)
                .expect(&format!("Failed registering midi out port {}", $name))
        };
    }
    let mut ports_midi_in: PortsMidiIn = Vec::new();
    let mut ports_midi_out: PortsMidiOut = Vec::new();

    let midi_mappings = registered_midi_mappings();

    for midi_mapping in &midi_mappings {
        let name = midi_mapping.name();
        ports_midi_in.push(register_port_midi_in!(&format!("{} in", name)));
        ports_midi_out.push(register_port_midi_out!(&format!("{} out", name)));
    }

    (midi_mappings, ports_midi_in, ports_midi_out)
}

pub fn jack_midi_to_midi(jack_midi: jack::RawMidi<'_>) -> Midi {
    let len = std::cmp::min(MAX_MIDI, jack_midi.bytes.len());
    let mut data = [0; MAX_MIDI];
    data[..len].copy_from_slice(&jack_midi.bytes[..len]);
    Midi {
        len,
        data,
        time: jack_midi.time,
    }
}
