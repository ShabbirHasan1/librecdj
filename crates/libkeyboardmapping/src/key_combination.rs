use serde::{Deserialize, Serialize};

use crate::key_code::KeyCode;

#[derive(Debug, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(try_from = "String")]
pub enum KeyCombination {
    Single(KeyCode),
    Alt(KeyCode),
    Ctrl(KeyCode),
    Shift(KeyCode),
    CtrlShift(KeyCode),
    CtrlAlt(KeyCode),
    CtrlShiftAlt(KeyCode),
}

impl std::fmt::Display for KeyCombination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

pub struct KeyFromStrError;

impl TryFrom<String> for KeyCombination {
    type Error = KeyFromStrError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(if value.len() == 1 {
            Self::Single(KeyCode::Char(
                *value.chars().collect::<Vec<char>>().first().unwrap(),
            ))
        } else if value.starts_with("C-") && value.len() == 3 {
            Self::Ctrl(KeyCode::Char(
                *value.chars().collect::<Vec<char>>().last().unwrap(),
            ))
        } else if value.starts_with("S-") && value.len() == 3 {
            Self::Shift(KeyCode::Char(
                *value.chars().collect::<Vec<char>>().last().unwrap(),
            ))
        } else if value.starts_with("A-") && value.len() == 3 {
            Self::Alt(KeyCode::Char(
                *value.chars().collect::<Vec<char>>().last().unwrap(),
            ))
        } else if value.starts_with("CS-") && value.len() == 4 {
            Self::CtrlShift(KeyCode::Char(
                *value.chars().collect::<Vec<char>>().last().unwrap(),
            ))
        } else if value.starts_with("CA-") && value.len() == 4 {
            Self::CtrlAlt(KeyCode::Char(
                *value.chars().collect::<Vec<char>>().last().unwrap(),
            ))
        } else if value.starts_with("CSA-") && value.len() == 4 {
            Self::CtrlShiftAlt(KeyCode::Char(
                *value.chars().collect::<Vec<char>>().last().unwrap(),
            ))
        } else {
            return Err(KeyFromStrError);
        })
    }
}

impl std::fmt::Display for KeyFromStrError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("KeyFromStrError")
    }
}
