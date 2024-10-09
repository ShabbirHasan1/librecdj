use crate::key_combination::KeyCombination;
use libbackend::{
    audio_engine::AudioEngineCommand, backend::BackendCommand, libplayer::PlayerCommand,
    library::LibraryAction,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[derive(Debug, Deserialize, Serialize)]
pub struct KeyboardMapping {
    actions: HashMap<KeyCombination, Expr>,
}

impl KeyboardMapping {
    pub fn on_key_combination(
        &self,
        key_combination: KeyCombination,
        is_pressed: bool,
    ) -> Option<Vec<KeyboardMappingCommand>> {
        self.actions
            .get(&key_combination)
            .map(|expr| expr.eval(is_pressed))
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub enum Expr {
    Combine(Vec<Expr>),
    Command(KeyboardMappingCommand),
    OnPress(Box<Expr>),
    OnRelease(Box<Expr>),
}

impl Expr {
    pub fn eval(&self, is_pressed: bool) -> Vec<KeyboardMappingCommand> {
        match self {
            Expr::Combine(expressions) => expressions
                .iter()
                .flat_map(|e| e.eval(is_pressed))
                .collect::<Vec<KeyboardMappingCommand>>(),
            Expr::Command(cmd) => vec![cmd.clone()],
            Expr::OnPress(expr) if is_pressed => expr.eval(is_pressed),
            Expr::OnRelease(expr) if !is_pressed => expr.eval(is_pressed),
            _ => vec![],
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
enum KeyboardMappingCommand {
    Deck(usize, PlayerCommand),
    AllDecksPlayerCommand(PlayerCommand),
    SelectedDeck(PlayerCommand),
    CloneDeck(usize, usize),
    Library(LibraryAction),
    Backend(BackendCommand),
}

impl KeyboardMappingCommand {
    fn into_audio_engine_command(self, selected_deck: usize) -> AudioEngineCommand {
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
        let kbd: KeyboardMapping = ron::from_str(
            r#"
        (
            actions: {
               "q": Combine([
                   OnPress(Command(SelectedDeck(Cue(Press, None)))),
                   OnRelease(Command(SelectedDeck(Cue(Release, None))))
                ]),
            }
        )
    "#,
        )
        .expect("Failed parsing keyboard mapping");

        let test_case = |key_combination: KeyCombination,
                         is_pressed: bool,
                         expect: Option<Vec<KeyboardMappingCommand>>| {
            assert_eq!(kbd.on_key_combination(key_combination, is_pressed), expect);
        };

        test_case(
            KeyCombination::Single(KeyCode::Char('q')),
            true,
            Some(vec![KeyboardMappingCommand::SelectedDeck(
                PlayerCommand::Cue(CueKind::Press, None),
            )]),
        );
        test_case(
            KeyCombination::Single(KeyCode::Char('q')),
            false,
            Some(vec![KeyboardMappingCommand::SelectedDeck(
                PlayerCommand::Cue(CueKind::Release, None),
            )]),
        );
        test_case(KeyCombination::Single(KeyCode::Char('x')), false, None);
    }
}
