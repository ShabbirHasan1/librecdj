use crate::{key_code::KeyCode, key_combination::KeyCombination, KeyEventKind};
use libbackend::{
    audio_engine::AudioEngineCommand, backend::BackendCommand, libplayer::PlayerCommand,
    library::LibraryAction,
};
use serde::{Deserialize, Serialize};
use std::{cell::LazyCell, collections::HashMap};

#[derive(Debug, Deserialize, Serialize)]
pub struct KeyboardMapping {
    actions: HashMap<KeyCombination, Vec<Expr>>,
}

impl KeyboardMapping {
    pub fn on_key_combination(
        &self,
        key_combination: KeyCombination,
        event_kind: KeyEventKind,
    ) -> Option<Vec<KeyboardMappingCommand>> {
        self.actions.get(&key_combination).map(|expressions| {
            expressions
                .iter()
                .flat_map(|e| e.eval(event_kind))
                .collect::<Vec<KeyboardMappingCommand>>()
        })
    }

    pub fn from_str(input: &str) -> Result<Self, ron::de::SpannedError> {
        let kbdm: Self = ron::from_str(input)?;

        Ok(kbdm)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub enum Expr {
    Command(KeyboardMappingCommand),
    IfPress(Box<Expr>),
    IfRepeat(Box<Expr>),
    IfPressOrRepeat(Box<Expr>),
    IfRelease(Box<Expr>),
}

impl Expr {
    pub fn eval(&self, event_kind: KeyEventKind) -> Vec<KeyboardMappingCommand> {
        match self {
            Expr::Command(cmd) => vec![cmd.clone()],
            Expr::IfPress(expr) if event_kind == KeyEventKind::Press => expr.eval(event_kind),
            Expr::IfRepeat(expr) if event_kind == KeyEventKind::Repeat => expr.eval(event_kind),
            Expr::IfPressOrRepeat(expr)
                if event_kind == KeyEventKind::Press || event_kind == KeyEventKind::Repeat =>
            {
                expr.eval(event_kind)
            }
            Expr::IfRelease(expr) if event_kind == KeyEventKind::Release => expr.eval(event_kind),
            _ => vec![],
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub enum KeyboardMappingCommand {
    Deck(usize, PlayerCommand),
    AllDecksPlayerCommand(PlayerCommand),
    SelectedDeck(PlayerCommand),
    CloneDeck(usize, usize),
    Library(LibraryAction),
    Backend(BackendCommand),
}

impl KeyboardMappingCommand {
    pub fn into_audio_engine_command(self, selected_deck: usize) -> AudioEngineCommand {
        let time = 0;
        match self {
            KeyboardMappingCommand::Deck(index, command) => AudioEngineCommand::Deck {
                index,
                time,
                command,
            },
            KeyboardMappingCommand::AllDecksPlayerCommand(command) => {
                AudioEngineCommand::AllDecks { time, command }
            }
            KeyboardMappingCommand::CloneDeck(from, to) => {
                AudioEngineCommand::CloneDeck { from, to }
            }
            KeyboardMappingCommand::Library(library_command) => {
                AudioEngineCommand::Library(library_command)
            }
            KeyboardMappingCommand::Backend(backend_command) => {
                AudioEngineCommand::Backend(backend_command)
            }
            KeyboardMappingCommand::SelectedDeck(command) => AudioEngineCommand::Deck {
                index: selected_deck,
                time,
                command,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use libbackend::libplayer::CueKind;

    use crate::key_code::KeyCode;

    use super::*;

    #[test]
    pub fn check_basic_keyboard_mapping() {
        let kbd = KeyboardMapping::from_str(
            r#"
        (
            actions: {
               "q": Combine([
                   IfPress(Command(SelectedDeck(Cue(Press, None)))),
                   IfRelease(Command(SelectedDeck(Cue(Release, None))))
                ]),
            }
        )
    "#,
        )
        .expect("Failed parsing keyboard mapping");

        let test_case = |key_combination: KeyCombination,
                         event_kind: KeyEventKind,
                         expect: Option<Vec<KeyboardMappingCommand>>| {
            assert_eq!(kbd.on_key_combination(key_combination, event_kind), expect);
        };

        test_case(
            KeyCombination::Single(KeyCode::Char('q')),
            KeyEventKind::Press,
            Some(vec![KeyboardMappingCommand::SelectedDeck(
                PlayerCommand::Cue(CueKind::Press, None),
            )]),
        );
        test_case(
            KeyCombination::Single(KeyCode::Char('q')),
            KeyEventKind::Release,
            Some(vec![KeyboardMappingCommand::SelectedDeck(
                PlayerCommand::Cue(CueKind::Release, None),
            )]),
        );
        test_case(
            KeyCombination::Single(KeyCode::Char('x')),
            KeyEventKind::Press,
            None,
        );
    }
}
