use crate::keyboard_mapping::{
    Deck,
    Expr::{self, Command, IfPress, IfPressOrRepeat, IfRelease},
    KeyboardMappingCommand::SelectedDeck,
    WithDeck,
};
use serde::{Deserialize, Serialize};

use libbackend::{
    backend::BackendCommand,
    libplayer::{
        Conditional::*,
        CueKind, Direction,
        LoopKind::{self, *},
        LoopSize, NudgeKind,
        PlayerCommand::{self, *},
        Position::*,
        TempoKind,
        Unit::*,
    },
};
#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum NudgeSize {
    Small,
    Big,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum RelativeOrAbsolute {
    Relative,
    Absolute,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum Action {
    Cue,
    CueReset,
    Play,
    Nudge(Direction, NudgeSize),
    Tempo(TempoKind),
    BeatLoop(f32),
    ToggleLoop,
    BeatJump(f32),
    ToggleWaveformZoom,
}

impl Action {
    pub fn into_expr(self, deck: Deck) -> Vec<Expr> {
        match self {
            Action::Cue => vec![
                IfPress(Cue(CueKind::Press, None).with_deck(deck).into()),
                IfRelease(Cue(CueKind::Release, None).with_deck(deck).into()),
            ],
            Action::CueReset => vec![IfPress(Cue(CueKind::Reset, None).with_deck(deck).into())],
            Action::Play => vec![IfPress(Play(None, None).with_deck(deck).into())],
            Action::Nudge(direction, size) => vec![
                IfPress(
                    Nudge(NudgeKind::Enable {
                        direction,
                        tempo_playing: match size {
                            NudgeSize::Small => 0.1,
                            NudgeSize::Big => 0.2,
                        },
                        tempo_paused: match size {
                            NudgeSize::Small => 0.2,
                            NudgeSize::Big => 0.4,
                        },
                    })
                    .with_deck(deck)
                    .into(),
                ),
                IfRelease(Nudge(NudgeKind::Disable).with_deck(deck).into()),
            ],
            Action::Tempo(tempo_kind) => {
                vec![IfPressOrRepeat(Tempo(tempo_kind).with_deck(deck).into())]
            }

            Action::BeatLoop(size) => vec![IfPress(
                Loop(Set(Enable, LoopSize::Relative(Beat(size))))
                    .with_deck(deck)
                    .into(),
            )],
            Action::ToggleLoop => vec![IfPress(Loop(Enabled(Toggle)).with_deck(deck).into())],
            Action::BeatJump(size) => {
                vec![IfPress(Seek(Relative(Beat(size))).with_deck(deck).into())]
            }
            Action::ToggleWaveformZoom => vec![IfPress(
                Command(crate::keyboard_mapping::KeyboardMappingCommand::Backend(
                    BackendCommand::WaveformMode(None),
                ))
                .into(),
            )],
        }
    }
}
