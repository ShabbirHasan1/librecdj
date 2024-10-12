use serde::{Deserialize, Serialize};

use crate::key_code::KeyCode;

#[derive(Debug, Deserialize, Serialize, Hash, PartialEq, Eq, Clone)]
#[serde(try_from = "String")]
pub struct MultipleKeyCombinations(Vec<KeyCombination>);

impl MultipleKeyCombinations {
    pub fn into_inner(self) -> Vec<KeyCombination> {
        self.0
    }
}

impl TryFrom<String> for MultipleKeyCombinations {
    type Error = KeyFromStrError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let key_combinations = value
            .split(" ")
            .map(KeyCombination::try_from)
            .collect::<Result<Vec<KeyCombination>, KeyFromStrError>>()?;

        if key_combinations.is_empty() {
            return Err(KeyFromStrError);
        }
        Ok(Self(key_combinations))
    }
}

#[derive(Debug, Deserialize, Serialize, Hash, PartialEq, Eq, Clone)]
#[serde(try_from = "String")]
pub enum KeyCombination {
    Single(KeyCode),
    Alt(KeyCode),
    AltShift(KeyCode),
    Ctrl(KeyCode),
    Shift(KeyCode),
    CtrlShift(KeyCode),
    CtrlAlt(KeyCode),
    CtrlAltShift(KeyCode),
}

impl std::fmt::Display for KeyCombination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct KeyFromStrError;

impl TryFrom<&str> for KeyCombination {
    type Error = KeyFromStrError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(if value.starts_with("C-") {
            KeyCombination::Ctrl(KeyCode::try_from(
                value.chars().skip(2).collect::<String>(),
            )?)
        } else if value.starts_with("S-") {
            KeyCombination::Shift(KeyCode::try_from(
                value.chars().skip(2).collect::<String>(),
            )?)
        } else if value.starts_with("A-") {
            KeyCombination::Alt(KeyCode::try_from(
                value.chars().skip(2).collect::<String>(),
            )?)
        } else if value.starts_with("AS-") {
            KeyCombination::AltShift(KeyCode::try_from(
                value.chars().skip(3).collect::<String>(),
            )?)
        } else if value.starts_with("CS-") {
            KeyCombination::CtrlShift(KeyCode::try_from(
                value.chars().skip(3).collect::<String>(),
            )?)
        } else if value.starts_with("CA-") {
            KeyCombination::CtrlAlt(KeyCode::try_from(
                value.chars().skip(3).collect::<String>(),
            )?)
        } else if value.starts_with("CAS-") {
            KeyCombination::CtrlAltShift(KeyCode::try_from(
                value.chars().skip(4).collect::<String>(),
            )?)
        } else {
            KeyCombination::Single(KeyCode::try_from(value.to_string())?)
        })
    }
}
impl TryFrom<String> for KeyCombination {
    type Error = KeyFromStrError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}

impl std::fmt::Display for KeyFromStrError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("KeyFromStrError")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_key_combination_from_string() {
        macro_rules! test_case {
            ($s: tt, $expect: expr) => {
                assert_eq!(KeyCombination::try_from($s.to_string()), Ok($expect));
            };
        }

        test_case!("C-S", KeyCombination::Ctrl(KeyCode::Char('S')));
        test_case!("A-S", KeyCombination::Alt(KeyCode::Char('S')));
        test_case!("CA-S", KeyCombination::CtrlAlt(KeyCode::Char('S')));
        test_case!("AS-S", KeyCombination::AltShift(KeyCode::Char('S')));
        test_case!("CS-S", KeyCombination::CtrlShift(KeyCode::Char('S')));
        test_case!("CAS-S", KeyCombination::CtrlAltShift(KeyCode::Char('S')));
        test_case!("CAS-Up", KeyCombination::CtrlAltShift(KeyCode::Up));
    }

    #[test]
    fn check_multiple_key_combination_from_string() {
        macro_rules! test_case {
            ($s: tt, $expect: expr) => {
                assert_eq!(
                    MultipleKeyCombinations::try_from($s.to_string()),
                    Ok($expect)
                );
            };
        }
        test_case!(
            "q o",
            MultipleKeyCombinations(vec![
                KeyCombination::Single(KeyCode::Char('q')),
                KeyCombination::Single(KeyCode::Char('o')),
            ])
        );
    }
}
