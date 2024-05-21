use crate::prelude::*;

pub struct Dummy {}

impl Dummy {
    pub fn new() -> Self {
        Self {}
    }
}

impl MidiMapping for Dummy {
    fn name(&self) -> String {
        "DummyController".into()
    }

    fn on_midi_in<'a>(
        &mut self,
        dsp: &'a mut DSP,
        send_midi: SendMidi<'a>,
        midi_in: Midi,
    ) -> Result<(), String> {
        Ok(())
    }

    fn on_process<'a>(&mut self, dsp: &mut DSP, send_midi: SendMidi<'a>, state_changed: bool) {}
}
