use libplayer::PlayerAction;

use crate::{library::LibraryAction, midimapping::midi::Midi, state::State};

#[derive(Debug)]
pub enum Action {
    Player(usize, PlayerAction),
    Library(LibraryAction),
}

pub type MidiMappingState = ();
pub type MidiMappings = Vec<Box<dyn MidiMapping + Send>>;
pub type SendMidi<'a> = &'a mut dyn FnMut(Midi);
pub type SendAction<'a> = &'a mut dyn FnMut(Action);

pub trait MidiMapping {
    fn name(&self) -> String;
    fn on_midi_in<'a>(
        &mut self,
        state: &'a MidiMappingState,
        send_action: SendAction<'a>,
        send_midi: SendMidi<'a>,
        midi_in: Midi,
    ) -> Result<(), String>;
    fn on_process<'a>(
        &mut self,
        state: &'a MidiMappingState,
        send_action: SendAction<'a>,
        send_midi: SendMidi<'_>,
    );
}
