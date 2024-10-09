use crate::{key_combination::KeyCombination, KeyEventKind};
use libbackend::{
    audio_engine::AudioEngineCommand, backend::BackendCommand, libplayer::PlayerCommand,
    library::LibraryAction,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const fn default_bool<const V: bool>() -> bool {
    V
}

#[derive(Debug, Deserialize, Serialize)]
pub struct KeyboardMapping {
    #[serde(default = "default_bool::<true>")]
    pub inherit: bool,
    key_bindings: HashMap<KeyCombination, Vec<Expr>>,
}

impl KeyboardMapping {
    pub fn on_key_combination(
        &self,
        key_combination: KeyCombination,
        event_kind: KeyEventKind,
    ) -> Option<Vec<KeyboardMappingCommand>> {
        self.key_bindings.get(&key_combination).map(|expressions| {
            expressions
                .iter()
                .flat_map(|e| e.eval(event_kind))
                .collect::<Vec<KeyboardMappingCommand>>()
        })
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(input: &str) -> Result<Self, ron::de::SpannedError> {
        let mut kbdm: Self = ron::from_str(input)?;

        // Little hack to unroll KeyCombination::Any into seperate key/value pairs.
        // This makes the lookup easier
        let any_keys = kbdm
            .key_bindings
            .keys()
            .filter_map(|kc| {
                if let KeyCombination::Any(kcs) = kc {
                    Some(kcs.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<Vec<KeyCombination>>>();

        for any_key in any_keys.into_iter() {
            let expression = kbdm
                .key_bindings
                .remove(&KeyCombination::Any(any_key.clone()))
                .unwrap();
            for key in any_key {
                kbdm.key_bindings.insert(key, expression.clone());
            }
        }

        Ok(kbdm)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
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
            key_bindings: {
               // Map `q` and `q` to this action
               "q o": [
                   IfPress(Command(SelectedDeck(Cue(Press, None)))),
                   IfRelease(Command(SelectedDeck(Cue(Release, None))))
                ],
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
            KeyCombination::Single(KeyCode::Char('o')),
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
