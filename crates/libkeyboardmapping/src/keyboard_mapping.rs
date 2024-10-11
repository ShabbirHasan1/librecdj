use crate::{action::Action, key_combination::KeyCombination, KeyEventKind};
use libbackend::{
    audio_engine::AudioEngineCommand, backend::BackendCommand, libplayer::PlayerCommand,
    library::LibraryAction,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const fn default_bool<const V: bool>() -> bool {
    V
}

#[derive(Debug, Deserialize, Serialize, Clone)]
enum ActionOrVecExpr {
    Selected(Action),
    All(Action),
    Deck(Deck, Action),
    Expr(Vec<Expr>),
}

/// Parsing the KeyboardMapping is divided into
/// 2 Stages.
/// In the first we hold the raw dsl types and then simplify them
/// for evaluation.
#[derive(Debug, Deserialize, Serialize)]
pub struct PreKeyboardMapping {
    #[serde(default = "default_bool::<true>")]
    pub inherit: bool,
    key_bindings: HashMap<KeyCombination, ActionOrVecExpr>,
}

impl PreKeyboardMapping {
    pub fn load_from_str(input: &str) -> Result<KeyboardMapping, ron::de::SpannedError> {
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

        let inherit = kbdm.inherit;
        // Unroll all Actions into Vec<Expr>
        let key_bindings: HashMap<KeyCombination, Vec<Expr>> = kbdm
            .key_bindings
            .into_iter()
            .map(|(key, action_or_expr)| {
                let expr = match action_or_expr {
                    ActionOrVecExpr::Selected(a) => a.into_expr(Deck::Selected),
                    ActionOrVecExpr::All(a) => a.into_expr(Deck::All),
                    ActionOrVecExpr::Deck(deck, a) => a.into_expr(deck),
                    ActionOrVecExpr::Expr(e) => e,
                };
                (key, expr)
            })
            .collect();

        Ok(KeyboardMapping {
            inherit,
            key_bindings,
        })
    }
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
    pub fn load_from_str(input: &str) -> Result<Self, ron::de::SpannedError> {
        PreKeyboardMapping::load_from_str(input)
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum Expr {
    Command(KeyboardMappingCommand),
    IfPress(Box<Expr>),
    IfRepeat(Box<Expr>),
    IfPressOrRepeat(Box<Expr>),
    IfRelease(Box<Expr>),
    Combine(Vec<Expr>),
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
    AllDecks(PlayerCommand),
    SelectedDeck(PlayerCommand),
    CloneDeck(usize, usize),
    Library(LibraryAction),
    Backend(BackendCommand),
}

#[derive(Debug, Deserialize, Serialize, Copy, Clone, PartialEq)]
pub(crate) enum Deck {
    One,
    Two,
    Three,
    Four,
    All,
    Selected,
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
            KeyboardMappingCommand::AllDecks(command) => {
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

pub(crate) trait WithDeck {
    fn with_deck(self, deck: Deck) -> KeyboardMappingCommand;
}

impl WithDeck for PlayerCommand {
    fn with_deck(self, deck: Deck) -> KeyboardMappingCommand {
        match deck {
            Deck::One => KeyboardMappingCommand::Deck(0, self),
            Deck::Two => KeyboardMappingCommand::Deck(1, self),
            Deck::Three => KeyboardMappingCommand::Deck(2, self),
            Deck::Four => KeyboardMappingCommand::Deck(3, self),
            Deck::All => KeyboardMappingCommand::AllDecks(self),
            Deck::Selected => KeyboardMappingCommand::SelectedDeck(self),
        }
    }
}

impl From<KeyboardMappingCommand> for Expr {
    fn from(value: KeyboardMappingCommand) -> Self {
        Expr::Command(value)
    }
}
impl From<KeyboardMappingCommand> for Box<Expr> {
    fn from(value: KeyboardMappingCommand) -> Self {
        std::convert::Into::<Expr>::into(value).into()
    }
}

impl From<BackendCommand> for KeyboardMappingCommand {
    fn from(value: BackendCommand) -> Self {
        KeyboardMappingCommand::Backend(value)
    }
}

#[cfg(test)]
mod tests {
    use libbackend::libplayer::CueKind;

    use crate::key_code::KeyCode;

    use super::*;

    #[test]
    pub fn check_basic_keyboard_mapping() {
        let kbd = KeyboardMapping::load_from_str(
            r#"
        (
            key_bindings: {
               // Map `q` and `q` to this action
               "q o": Expr([
                   IfPress(Command(SelectedDeck(Cue(Press, None)))),
                   IfRelease(Command(SelectedDeck(Cue(Release, None))))
                ]),
                "z S-z": Selected(Cue),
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
        test_case(
            KeyCombination::Single(KeyCode::Char('z')),
            KeyEventKind::Press,
            Some(
                Action::Cue
                    .into_expr(Deck::Selected)
                    .into_iter()
                    .flat_map(|e| e.eval(KeyEventKind::Press))
                    .collect(),
            ),
        );
    }
}
