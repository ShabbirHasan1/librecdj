use crate::audio_engine;
use std::sync::mpsc;

use log::{error, info};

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
            self.out_deck_a_l.as_mut_slice(ps),
            self.out_deck_a_r.as_mut_slice(ps),
            self.out_deck_b_l.as_mut_slice(ps),
            self.out_deck_b_r.as_mut_slice(ps),
            self.out_deck_c_l.as_mut_slice(ps),
            self.out_deck_c_r.as_mut_slice(ps),
            self.out_deck_d_l.as_mut_slice(ps),
            self.out_deck_d_r.as_mut_slice(ps),
            sample_rate_out,
        );
        jack::Control::Continue
    }

    fn buffer_size(&mut self, _: &jack::Client, buffer_size_frames: jack::Frames) -> jack::Control {
        info!("buffer size changed to {buffer_size_frames} frames");
        jack::Control::Continue
    }
}

pub enum JackNotification {
    SampleRateChanged(usize),
}

/// JackNotificationHandler receives notifications from JACK and sends them over
/// a channel to the appropriate targets that needs to respond to them.
struct JackNotificationHandler {
    tx: mpsc::SyncSender<JackNotification>,
}

impl JackNotificationHandler {
    pub fn new(tx: mpsc::SyncSender<JackNotification>) -> JackNotificationHandler {
        JackNotificationHandler { tx }
    }
}

impl jack::NotificationHandler for JackNotificationHandler {
    fn shutdown(&mut self, status: jack::ClientStatus, reason: &str) {
        info!("shutdown with status {status:?} because \"{reason}\"");
    }

    fn freewheel(&mut self, _: &jack::Client, is_enabled: bool) {
        info!(
            "freewheel mode {}",
            if is_enabled { "enabled" } else { "disabled" }
        );
    }

    fn sample_rate(&mut self, _: &jack::Client, sample_rate: jack::Frames) -> jack::Control {
        info!("sample rate changed to {sample_rate}");
        let _ = self
            .tx
            .send(JackNotification::SampleRateChanged(sample_rate as usize));
        jack::Control::Continue
    }

    fn xrun(&mut self, _: &jack::Client) -> jack::Control {
        info!("xrun occurred");
        jack::Control::Continue
    }
}

/// JackBackend initializes a new JACK client, creates and connects its ports,
/// and tells JACK to start processing.
pub struct JackBackend {
    _async_client: jack::AsyncClient<(), JackProcessHandler>,
}

fn check_jack_connection(result: Result<(), jack::Error>, port_number: usize) {
    if result.is_err() {
        error!("Error connecting to JACK output system:playback_{port_number}: {result:?}");
    }
}

impl JackBackend {
    pub fn new(audio_engine: audio_engine::AudioEngine) -> JackBackend {
        let (jack_client, _status) =
            jack::Client::new(crate::app_name(), jack::ClientOptions::NO_START_SERVER).unwrap();

        let out_deck_a_l = jack_client
            .register_port("deck_a_L", jack::AudioOut::default())
            .unwrap();
        let out_deck_a_r = jack_client
            .register_port("deck_a_R", jack::AudioOut::default())
            .unwrap();
        let out_deck_b_l = jack_client
            .register_port("deck_b_L", jack::AudioOut::default())
            .unwrap();
        let out_deck_b_r = jack_client
            .register_port("deck_b_R", jack::AudioOut::default())
            .unwrap();
        let out_deck_c_l = jack_client
            .register_port("deck_c_L", jack::AudioOut::default())
            .unwrap();
        let out_deck_c_r = jack_client
            .register_port("deck_c_R", jack::AudioOut::default())
            .unwrap();
        let out_deck_d_l = jack_client
            .register_port("deck_d_L", jack::AudioOut::default())
            .unwrap();
        let out_deck_d_r = jack_client
            .register_port("deck_d_R", jack::AudioOut::default())
            .unwrap();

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
        let jack_client = async_client.as_client();

        // JACK2 requires that connections are made *after* the client starts processing
        // and Pipewire JACK deadlocks if ports are connected in the process callback, so
        // ports need to be connected here. However JackProcessHandler::new had to take
        // ownership of the ports created above, so create new handles to the ports.
        let out_deck_a_l = jack_client
            .port_by_name(&format!("{}:deck_a_L", crate::app_name()))
            .unwrap();
        let out_deck_a_r = jack_client
            .port_by_name(&format!("{}:deck_a_R", crate::app_name()))
            .unwrap();
        let out_deck_b_l = jack_client
            .port_by_name(&format!("{}:deck_b_L", crate::app_name()))
            .unwrap();
        let out_deck_b_r = jack_client
            .port_by_name(&format!("{}:deck_b_R", crate::app_name()))
            .unwrap();
        let out_deck_c_l = jack_client
            .port_by_name(&format!("{}:deck_c_L", crate::app_name()))
            .unwrap();
        let out_deck_c_r = jack_client
            .port_by_name(&format!("{}:deck_c_R", crate::app_name()))
            .unwrap();
        let out_deck_d_l = jack_client
            .port_by_name(&format!("{}:deck_d_L", crate::app_name()))
            .unwrap();
        let out_deck_d_r = jack_client
            .port_by_name(&format!("{}:deck_d_R", crate::app_name()))
            .unwrap();

        let out_system_1 = jack_client.port_by_name("system:playback_1").unwrap();
        let out_system_2 = jack_client.port_by_name("system:playback_2").unwrap();

        check_jack_connection(jack_client.connect_ports(&out_deck_a_l, &out_system_1), 1);
        check_jack_connection(jack_client.connect_ports(&out_deck_a_r, &out_system_2), 2);
        check_jack_connection(jack_client.connect_ports(&out_deck_b_l, &out_system_1), 1);
        check_jack_connection(jack_client.connect_ports(&out_deck_b_r, &out_system_2), 2);
        check_jack_connection(jack_client.connect_ports(&out_deck_c_l, &out_system_1), 1);
        check_jack_connection(jack_client.connect_ports(&out_deck_c_r, &out_system_2), 2);
        check_jack_connection(jack_client.connect_ports(&out_deck_d_l, &out_system_1), 1);
        check_jack_connection(jack_client.connect_ports(&out_deck_d_r, &out_system_2), 2);

        JackBackend {
            _async_client: async_client,
        }
    }
}
