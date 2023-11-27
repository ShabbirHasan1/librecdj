mod notations;
mod parser;

//use parser::KeyNotationType;

pub use crate::notations::Key;
pub use crate::parser::KeyParser;

/*
pub struct KeyNotation {
    chromatic: Key,
    notation_type: KeyNotationType,
}
impl KeyNotation {
    pub fn try_from(string: &str) -> Result<Self, &str> {
        let parser = Parser::try_from_string(string)?;

        Ok(Self {
            chromatic: parser.chromatic(),
            notation_type: parser.notation_type(),
        })
    }

    pub fn notation_type(&self) -> KeyNotationType {
        self.notation_type
    }

    pub fn key(&self) -> Key {
        self.chromatic
    }

    pub fn chromatic(&self) -> String {
        self.chromatic.chromatic()
    }

    pub fn open_key(&self) -> String {
        self.chromatic.open_key()
    }
    pub fn lancelot(&self) -> String {
        self.chromatic.lancelot()
    }
}
*/
