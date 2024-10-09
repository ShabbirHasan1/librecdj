use serde::{Deserialize, Serialize};

use crate::key_code::KeyCode;

#[derive(Debug, Deserialize, Serialize, Hash, PartialEq, Eq, Clone)]
#[serde(try_from = "String")]
pub enum KeyCombination {
    Single(KeyCode),
    Alt(KeyCode),
    Ctrl(KeyCode),
    Shift(KeyCode),
    CtrlShift(KeyCode),
    CtrlAlt(KeyCode),
    CtrlShiftAlt(KeyCode),
    Any(Vec<KeyCombination>),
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
        fn parse_key_combination(value: &str) -> Result<KeyCombination, KeyFromStrError> {
            Ok(if value.len() == 1 {
                KeyCombination::Single(KeyCode::Char(
                    *value.chars().collect::<Vec<char>>().first().unwrap(),
                ))
            } else if value.starts_with("C-") && value.len() == 3 {
                KeyCombination::Ctrl(KeyCode::Char(
                    *value.chars().collect::<Vec<char>>().last().unwrap(),
                ))
            } else if value.starts_with("S-") && value.len() == 3 {
                KeyCombination::Shift(KeyCode::Char(
                    *value.chars().collect::<Vec<char>>().last().unwrap(),
                ))
            } else if value.starts_with("A-") && value.len() == 3 {
                KeyCombination::Alt(KeyCode::Char(
                    *value.chars().collect::<Vec<char>>().last().unwrap(),
                ))
            } else if value.starts_with("CS-") && value.len() == 4 {
                KeyCombination::CtrlShift(KeyCode::Char(
                    *value.chars().collect::<Vec<char>>().last().unwrap(),
                ))
            } else if value.starts_with("CA-") && value.len() == 4 {
                KeyCombination::CtrlAlt(KeyCode::Char(
                    *value.chars().collect::<Vec<char>>().last().unwrap(),
                ))
            } else if value.starts_with("CSA-") && value.len() == 4 {
                KeyCombination::CtrlShiftAlt(KeyCode::Char(
                    *value.chars().collect::<Vec<char>>().last().unwrap(),
                ))
            } else {
                return Err(KeyFromStrError);
            })
        }

        let mut key_combinations = value
            .split(" ")
            .map(parse_key_combination)
            .collect::<Result<Vec<KeyCombination>, KeyFromStrError>>()?;

        Ok(if key_combinations.is_empty() {
            return Err(KeyFromStrError);
        } else if key_combinations.len() == 1 {
            key_combinations.pop().unwrap()
        } else {
            KeyCombination::Any(key_combinations)
        })
    }
}

impl std::fmt::Display for KeyFromStrError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("KeyFromStrError")
    }
}
