use crate::{
    action::Action,
    key_combination::{KeyCombination, MultipleKeyCombinations},
    KeyEventKind,
};
use libbackend::{
    audio_engine::AudioEngineCommand, backend::BackendCommand, libplayer::PlayerCommand,
    library::LibraryAction,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize, Serialize, Clone)]
enum ActionOrVecExpr {
    Action(Action),
    Expr(Vec<Expr>),
}

impl ActionOrVecExpr {
    fn into_vec_expr(self) -> Vec<Expr> {
        match self {
            ActionOrVecExpr::Expr(e) => e,
            ActionOrVecExpr::Action(a) => a.into_expr(),
        }
    }
}

pub const fn default_bool<const V: bool>() -> bool {
    V
}

/// Parsing the KeyboardMapping is divided into
/// 2 Stages.
/// In the first we hold the raw dsl types and then simplify them
/// for evaluation.
#[derive(Debug, Deserialize, Serialize)]
pub struct PreKeyboardMapping {
    #[serde(default = "default_bool::<true>")]
    pub inherit: bool,
    key_bindings: HashMap<MultipleKeyCombinations, ActionOrVecExpr>,
}

impl PreKeyboardMapping {
    pub fn load_from_str(input: &str) -> Result<KeyboardMapping, ron::de::SpannedError> {
        let kbdm: Self = ron::from_str(input)?;
        let inherit = kbdm.inherit;

        // Flatten MultipleKeyCombination into Single KeyCombination to
        // ease the lookup. Also turn any Action into Vec<Expr>.
        let key_bindings: HashMap<KeyCombination, Vec<Expr>> = kbdm
            .key_bindings
            .into_iter()
            .flat_map(|(kcs, aove)| {
                let expressions = aove.into_vec_expr();
                kcs.into_inner()
                    .into_iter()
                    .map(|kc| (kc, expressions.clone()))
                    .collect::<Vec<(KeyCombination, Vec<Expr>)>>()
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

    use crate::{action::DeckAction, key_code::KeyCode};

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
                "z S-z": Action(Selected(Cue)),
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
                DeckAction::Cue
                    .into_expr(Deck::Selected)
                    .into_iter()
                    .flat_map(|e| e.eval(KeyEventKind::Press))
                    .collect(),
            ),
        );
    }
}
