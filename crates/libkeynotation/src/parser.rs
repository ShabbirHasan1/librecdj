use crate::ChromaticKey;

use tracing::debug;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Alphabetic {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    M,
}

impl TryFrom<char> for Alphabetic {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'A' | 'a' => Self::A,
            'B' | 'b' => Self::B,
            'C' | 'c' => Self::C,
            'D' | 'd' => Self::D,
            'E' | 'e' => Self::E,
            'F' | 'f' => Self::F,
            'G' | 'g' => Self::G,
            'M' | 'm' => Self::M,
            _ => return Err(()),
        })
    }
}

#[derive(Debug, PartialEq)]
pub enum Token {
    Number(u8),             // 0-12
    Alphabetic(Alphabetic), // A, B, C, D, E, F, G, a, b, c, d, e, f, g, M, m
    Flat,                   // ♭
    Sharp,                  // #
}

impl Token {
    fn try_from_char(c: char) -> Option<Self> {
        if c.is_ascii_digit() {
            Some(Self::Number(
                c.to_digit(10).expect("Char::to_digit() failed?") as u8,
            ))
        } else if c == '#' {
            Some(Self::Sharp)
        } else if c == '♭' {
            Some(Self::Flat)
        } else if let Ok(alphabetic) = Alphabetic::try_from(c) {
            Some(Self::Alphabetic(alphabetic))
        } else {
            None
        }
    }

    fn from_string(s: &str) -> Vec<Token> {
        s.chars()
            .into_iter()
            .map(|c| Token::try_from_char(c))
            .flatten()
            .collect()
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum NotationType {
    Traditional,
    OpenKey,
    Lancelot,
}

#[derive(Debug, Clone, Copy)]
enum ParserState {
    Init,
    Number(u8), // A number < 12
    Alphabetic(Alphabetic),
    AlphabeticFlat(Alphabetic),
    AlphabeticFlatMinor(Alphabetic),
    AlphabeticSharp(Alphabetic),
    AlphabeticSharpMinor(Alphabetic),
    AlphabeticMinor(Alphabetic),
}

pub struct Parser {
    notation_type: NotationType,
    chromatic: ChromaticKey,
}

impl Parser {
    pub fn try_from_string<'a>(s: &str) -> Result<Self, &'a str> {
        Self::try_from_tokens(Token::from_string(s))
    }

    pub fn try_from_tokens<'a>(tokens: Vec<Token>) -> Result<Self, &'a str> {
        debug!("from_tokens tokens={tokens:?}");
        let mut state = ParserState::Init;
        macro_rules! switch_state {
            ($new_state:expr) => {{
                let new_state = $new_state;
                debug!("Switch from old_state={state:?} to new_state={new_state:?}");
                state = new_state;
            }};
        }

        macro_rules! not_implemented {
            () => {
                return Err("Not implemented yet :/")
            };
        }

        macro_rules! ok_chromatic {
            ($chromatic:ident) => {
                return Ok(Self {
                    notation_type: NotationType::Traditional,
                    chromatic: ChromaticKey::$chromatic,
                })
            };
        }

        for t in tokens {
            match state {
                ParserState::Init => match t {
                    Token::Number(number) => switch_state!(ParserState::Number(number)),

                    Token::Alphabetic(alphabetic) => {
                        switch_state!(ParserState::Alphabetic(alphabetic))
                    }
                    Token::Flat => return Err("Should not start with flat (♭)"),
                    Token::Sharp => return Err("Should not start with sharp (#)"),
                },
                ParserState::Number(number) => match t {
                    Token::Number(another_number) => {
                        let combined_number = number * 10 + another_number;
                        if combined_number > 12 {
                            return Err("Number > 12");
                        }
                        switch_state!(ParserState::Number(combined_number))
                    }
                    Token::Alphabetic(alphabetic) => {
                        match alphabetic {
                            Alphabetic::A => {
                                // Lancelot minor
                                return Ok(Self {
                                    notation_type: NotationType::Lancelot,
                                    chromatic: ChromaticKey::from_lancelot_number(number * 2 - 1)
                                        .map_err(|_| "Not a key")?,
                                });
                            }
                            Alphabetic::B => {
                                // Lancelot major
                                return Ok(Self {
                                    notation_type: NotationType::Lancelot,
                                    chromatic: ChromaticKey::from_lancelot_number(number * 2)
                                        .map_err(|_| "Not a key")?,
                                });
                            }
                            Alphabetic::M => {
                                // OpenKey minor
                                let number = (number + 6).rem_euclid(12) + 1;
                                println!("number={number}");
                                return Ok(Self {
                                    notation_type: NotationType::OpenKey,
                                    chromatic: ChromaticKey::from_open_key_number(number * 2 - 1)
                                        .map_err(|_| "Not a key")?,
                                });
                            }
                            Alphabetic::D => {
                                // OpenKey major
                                let number = (number + 6).rem_euclid(12) + 1;
                                return Ok(Self {
                                    notation_type: NotationType::OpenKey,
                                    chromatic: ChromaticKey::from_open_key_number(number * 2)
                                        .map_err(|_| "Not a key")?,
                                });
                            }
                            _ => return Err("Illegal alphabetic character following number"),
                        }
                    }
                    Token::Flat => return Err("Illegal flat character following number"),
                    Token::Sharp => return Err("Illegal sharp character following number"),
                },
                ParserState::Alphabetic(alphabetic) => match t {
                    Token::Number(_) => return Err("Illegal number following alphabetic"),
                    Token::Alphabetic(alpha) => match alpha {
                        Alphabetic::M => switch_state!(ParserState::AlphabeticMinor(alphabetic)),
                        Alphabetic::B => switch_state!(ParserState::AlphabeticFlat(alphabetic)),
                        _ => return Err("Illegal alphabetic following alphabetic"),
                    },
                    Token::Flat => {
                        // TODO: Make sure only legal alphabetics for flat
                        switch_state!(ParserState::AlphabeticFlat(alphabetic))
                    }
                    Token::Sharp => {
                        // TODO: Make sure only legal alphabetics for sharp
                        switch_state!(ParserState::AlphabeticSharp(alphabetic))
                    }
                },

                ParserState::AlphabeticFlat(key) => match t {
                    Token::Number(_) => return Err("Illegal Number following alphabetic flat"),
                    Token::Alphabetic(alphabetic) => match alphabetic {
                        Alphabetic::M => switch_state!(ParserState::AlphabeticFlatMinor(key)),
                        _ => return Err("Illegal alphabetic following Alphabetic Flat"),
                    },
                    Token::Flat => return Err("Illegal Flat following Alphabetic Flat"),
                    Token::Sharp => return Err("Illegal Sharp following Alphabetic Flat"),
                },
                ParserState::AlphabeticSharp(key) => match t {
                    Token::Number(_) => return Err("Illegal Number following Alphabetic Sharp"),
                    Token::Alphabetic(alphabetic) => match alphabetic {
                        Alphabetic::M => switch_state!(ParserState::AlphabeticSharpMinor(key)),
                        _ => return Err("Illegal Alphabetic following Alphabetic Sharp"),
                    },
                    Token::Flat => return Err("Illegal Flat following Alphabetic sharp"),
                    Token::Sharp => return Err("Illegal sharp following Alphabetic sharp"),
                },
                ParserState::AlphabeticFlatMinor(_) => not_implemented!(),
                ParserState::AlphabeticSharpMinor(_) => not_implemented!(),
                ParserState::AlphabeticMinor(_) => not_implemented!(),
            }
        }
        match state {
            ParserState::Init => Err("No tokens"),
            ParserState::Alphabetic(alphabetic) => match alphabetic {
                Alphabetic::A => ok_chromatic!(AMajor),
                Alphabetic::B => ok_chromatic!(BMajor),
                Alphabetic::C => ok_chromatic!(CMajor),
                Alphabetic::D => ok_chromatic!(DMajor),
                Alphabetic::E => ok_chromatic!(EMajor),
                Alphabetic::F => ok_chromatic!(FMajor),
                Alphabetic::G => ok_chromatic!(GMajor),
                Alphabetic::M => Err("M is not a valid key notation"),
            },
            ParserState::Number(_) => Err("Missing major or minor indicator (A,B,D,M)"),
            ParserState::AlphabeticFlat(alphabetic) => match alphabetic {
                Alphabetic::A => ok_chromatic!(AFlatMajor), //Abm
                Alphabetic::B => ok_chromatic!(BFlatMajor), // Bb
                Alphabetic::C => ok_chromatic!(BMinor),     // Cb == Bm

                Alphabetic::D => ok_chromatic!(DFlatMajor),
                Alphabetic::E => ok_chromatic!(EFlatMajor),
                Alphabetic::F => not_implemented!(),
                Alphabetic::G => ok_chromatic!(FSharpMajor),
                Alphabetic::M => Err("M is not a valid key notation"),
            },
            ParserState::AlphabeticSharp(alphabetic) => match alphabetic {
                Alphabetic::A => not_implemented!(),
                Alphabetic::B => not_implemented!(),
                Alphabetic::C => not_implemented!(),
                Alphabetic::D => not_implemented!(),
                Alphabetic::E => not_implemented!(),
                Alphabetic::F => ok_chromatic!(FSharpMajor),
                Alphabetic::G => not_implemented!(),
                Alphabetic::M => not_implemented!(),
            },
            ParserState::AlphabeticFlatMinor(alphabetic) => match alphabetic {
                Alphabetic::A => ok_chromatic!(GSharpMinor),
                Alphabetic::B => ok_chromatic!(BFlatMinor),
                Alphabetic::C => not_implemented!(),
                Alphabetic::D => ok_chromatic!(CSharpMinor),
                Alphabetic::E => ok_chromatic!(EFlatMinor),
                Alphabetic::F => not_implemented!(),
                Alphabetic::G => not_implemented!(),
                Alphabetic::M => not_implemented!(),
            },
            ParserState::AlphabeticSharpMinor(alphabetic) => match alphabetic {
                Alphabetic::A => not_implemented!(),
                Alphabetic::B => not_implemented!(),
                Alphabetic::C => ok_chromatic!(CSharpMinor), // C#m == Dbm
                Alphabetic::D => not_implemented!(),
                Alphabetic::E => not_implemented!(),
                Alphabetic::F => ok_chromatic!(FSharpMinor),
                Alphabetic::G => ok_chromatic!(GSharpMinor), // G#m == Abm
                Alphabetic::M => not_implemented!(),
            },
            ParserState::AlphabeticMinor(alphabetic) => match alphabetic {
                Alphabetic::A => ok_chromatic!(AMinor),
                Alphabetic::B => ok_chromatic!(BMinor),
                Alphabetic::C => ok_chromatic!(CMinor),
                Alphabetic::D => ok_chromatic!(DMinor),
                Alphabetic::E => ok_chromatic!(EMinor),
                Alphabetic::F => ok_chromatic!(FMinor),
                Alphabetic::G => ok_chromatic!(GMinor),
                Alphabetic::M => not_implemented!(),
            },
        }
    }

    pub fn notation_type(&self) -> NotationType {
        self.notation_type
    }
    pub fn chromatic(&self) -> ChromaticKey {
        self.chromatic
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::ChromaticKey;
    use test_log::test;

    #[test]
    fn token_parsing() {
        assert_eq!(
            Token::try_from_char('a'),
            Some(Token::Alphabetic(Alphabetic::A))
        );
        assert_eq!(Token::try_from_char('x'), None);
        assert_eq!(
            Token::try_from_char('m'),
            Some(Token::Alphabetic(Alphabetic::M))
        );
        assert_eq!(Token::try_from_char('♭'), Some(Token::Flat));

        assert_eq!(
            Token::from_string("10m"),
            vec![
                Token::Number(1),
                Token::Number(0),
                Token::Alphabetic(Alphabetic::M)
            ]
        );

        assert_eq!(
            Token::from_string("F#m"),
            vec![
                Token::Alphabetic(Alphabetic::F),
                Token::Sharp,
                Token::Alphabetic(Alphabetic::M)
            ]
        );
    }

    #[test]
    fn parse_from_string() {
        macro_rules! test_case {
            ($str:expr, NotationType::$t:ident, ChromaticKey::$l:ident) => {{
                let notation = Parser::try_from_string($str).expect("Failed parsing");
                assert_eq!(notation.notation_type(), NotationType::$t);

                assert_eq!(notation.chromatic(), ChromaticKey::$l);
            }};
        }
        test_case!("1A", NotationType::Lancelot, ChromaticKey::GSharpMinor);
        test_case!("1A", NotationType::Lancelot, ChromaticKey::GSharpMinor);
        test_case!("1B", NotationType::Lancelot, ChromaticKey::BMajor);
        test_case!("F#m", NotationType::Traditional, ChromaticKey::FSharpMinor);
        test_case!("1D", NotationType::OpenKey, ChromaticKey::CMajor);
        test_case!("Abm", NotationType::Traditional, ChromaticKey::GSharpMinor);
        test_case!("A♭m", NotationType::Traditional, ChromaticKey::GSharpMinor);
        test_case!("G#m", NotationType::Traditional, ChromaticKey::GSharpMinor);
        test_case!("B", NotationType::Traditional, ChromaticKey::BMajor);
        test_case!("Ebm", NotationType::Traditional, ChromaticKey::EFlatMinor);
        test_case!("E♭m", NotationType::Traditional, ChromaticKey::EFlatMinor);
        test_case!("F#", NotationType::Traditional, ChromaticKey::FSharpMajor);
        test_case!("Gb", NotationType::Traditional, ChromaticKey::FSharpMajor);
        test_case!("G♭", NotationType::Traditional, ChromaticKey::FSharpMajor);
        test_case!("Bbm", NotationType::Traditional, ChromaticKey::BFlatMinor);
        test_case!("Db", NotationType::Traditional, ChromaticKey::DFlatMajor);
        test_case!("D♭", NotationType::Traditional, ChromaticKey::DFlatMajor);
        test_case!("Fm", NotationType::Traditional, ChromaticKey::FMinor);
        test_case!("Ab", NotationType::Traditional, ChromaticKey::AFlatMajor);
        test_case!("A♭", NotationType::Traditional, ChromaticKey::AFlatMajor);
        test_case!("Cm", NotationType::Traditional, ChromaticKey::CMinor);
        test_case!("Eb", NotationType::Traditional, ChromaticKey::EFlatMajor);
        test_case!("E♭", NotationType::Traditional, ChromaticKey::EFlatMajor);
        test_case!("Gm", NotationType::Traditional, ChromaticKey::GMinor);
        test_case!("Bb", NotationType::Traditional, ChromaticKey::BFlatMajor);
        test_case!("B♭", NotationType::Traditional, ChromaticKey::BFlatMajor);
        test_case!("Dm", NotationType::Traditional, ChromaticKey::DMinor);
        test_case!("F", NotationType::Traditional, ChromaticKey::FMajor);
        test_case!("Am", NotationType::Traditional, ChromaticKey::AMinor);
        test_case!("C", NotationType::Traditional, ChromaticKey::CMajor);
        test_case!("Em", NotationType::Traditional, ChromaticKey::EMinor);
        test_case!("G", NotationType::Traditional, ChromaticKey::GMajor);
        test_case!("Bm", NotationType::Traditional, ChromaticKey::BMinor);
        test_case!("Cb", NotationType::Traditional, ChromaticKey::BMinor);
        test_case!("C♭", NotationType::Traditional, ChromaticKey::BMinor);
        test_case!("D", NotationType::Traditional, ChromaticKey::DMajor);
        test_case!("F#m", NotationType::Traditional, ChromaticKey::FSharpMinor);
        test_case!("A", NotationType::Traditional, ChromaticKey::AMajor);
        test_case!("Dbm", NotationType::Traditional, ChromaticKey::CSharpMinor);
        test_case!("D♭m", NotationType::Traditional, ChromaticKey::CSharpMinor);
        test_case!("C#m", NotationType::Traditional, ChromaticKey::CSharpMinor);
        test_case!("E", NotationType::Traditional, ChromaticKey::EMajor);

        test_case!(
            "1A (Abm)",
            NotationType::Lancelot,
            ChromaticKey::GSharpMinor
        );
    }

    #[test]
    fn to_string() {
        let test_cases: Vec<String> = (1..13)
            .flat_map(|i| [format!("{}A", i), format!("{}B", i)])
            .collect();
        for t in &test_cases {
            let parsed = Parser::try_from_string(t).expect("Failed parsing");
            assert_eq!(parsed.chromatic().to_string(), t.to_string());
        }

        let test_cases: Vec<String> = (1..13)
            .flat_map(|i| [format!("{}m", i), format!("{}d", i)])
            .collect();
        for t in &test_cases {
            let parsed = Parser::try_from_string(t).expect("Failed parsing key");
            assert_eq!(parsed.notation_type(), NotationType::OpenKey);
            assert_eq!(parsed.chromatic().open_key(), t.to_string());
        }
    }
}
