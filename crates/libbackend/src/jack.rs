use crate::audio_engine;

use tracing::info;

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
        }
    }
}

impl jack::ProcessHandler for JackProcessHandler {
    fn process(&mut self, client: &jack::Client, ps: &jack::ProcessScope) -> jack::Control {
        //assert_no_alloc::assert_no_alloc(|| {
        let sample_rate_out = client.sample_rate();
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
        );
        let async_client = jack_client.activate_async((), process_handler).unwrap();
        // activate_async consumes the client but it is still needed below.

        JackBackend {
            _async_client: async_client,
        }
    }
}
