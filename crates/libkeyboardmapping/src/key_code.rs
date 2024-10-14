/// Copyright belongs to crossterm.
/// Shamelessly copied
use serde::{Deserialize, Serialize};

use crate::key_combination::KeyFromStrError;

/// Represents a key.
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash, Serialize, Deserialize)]
pub enum KeyCode {
    /// Backspace key.
    Backspace,
    /// Enter key.
    Enter,
    /// Left arrow key.
    Left,
    /// Right arrow key.
    Right,
    /// Up arrow key.
    Up,
    /// Down arrow key.
    Down,
    /// Home key.
    Home,
    /// End key.
    End,
    /// Page up key.
    PageUp,
    /// Page down key.
    PageDown,
    /// Tab key.
    Tab,
    /// Shift + Tab key.
    BackTab,
    /// Delete key.
    Delete,
    /// Insert key.
    Insert,
    /// F key.
    ///
    /// `KeyCode::F(1)` represents F1 key, etc.
    F(u8),
    /// A character.
    ///
    /// `KeyCode::Char('c')` represents `c` character, etc.
    Char(char),
    /// Null.
    Null,
    /// Escape key.
    Esc,
    /// Caps Lock key.
    CapsLock,
    /// Scroll Lock key.
    ScrollLock,
    /// Num Lock key.
    NumLock,
    /// Print Screen key.
    PrintScreen,
    /// Pause key.
    Pause,
    /// Menu key.
    Menu,
    /// The "Begin" key (often mapped to the 5 key when Num Lock is turned on).
    KeypadBegin,
}

impl TryFrom<String> for KeyCode {
    type Error = KeyFromStrError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(if value.len() == 1 {
            KeyCode::Char(value.chars().nth(0).unwrap())
        } else if value.starts_with('F') && value.len() == 2 {
            let num = value.chars().nth(1).ok_or(KeyFromStrError)?;
            let num = num
                .to_string()
                .as_str()
                .parse::<u8>()
                .map_err(|_| KeyFromStrError)?;
            KeyCode::F(num)
        } else if value == "Up" {
            KeyCode::Up
        } else if value == "Down" {
            KeyCode::Down
        } else if value == "Left" {
            KeyCode::Left
        } else if value == "Right" {
            KeyCode::Right
        } else if value == "Esc" {
            KeyCode::Esc
        } else if value == "Enter" {
            KeyCode::Enter
        } else if value == "PageUp" {
            KeyCode::PageUp
        } else if value == "PageDown" {
            KeyCode::PageDown
        } else if value == "PrintScreen" {
            KeyCode::PrintScreen
        } else if value == "Insert" {
            KeyCode::Insert
        } else if value == "Backspace" {
            KeyCode::Backspace
        } else if value == "Tab" {
            KeyCode::Tab
        } else if value == "Home" {
            KeyCode::Home
        } else if value == "End" {
            KeyCode::End
        } else if value == "Delete" {
            KeyCode::Delete
        } else if value == "Spacebar" {
            KeyCode::Char(' ')
        } else {
            return Err(KeyFromStrError);
        })
    }
}

/// Represents a keyboard event kind.
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash, Serialize, Deserialize)]
pub enum KeyEventKind {
    Press,
    Repeat,
    Release,
}
