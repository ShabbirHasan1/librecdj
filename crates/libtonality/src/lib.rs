macro_rules! key_notations {
    ($(($num: tt, $is_major: tt, $lancelot: ident, $open_key: ident, $traditional: ident),)*) => {
        #[derive(Debug, PartialEq, Clone, Copy)]
        pub enum Lancelot {
            $(
                $lancelot,
            )*

        }

        #[derive(Debug, PartialEq, Clone, Copy)]
        pub enum OpenKey {
            $(
                $open_key,
            )*

        }

        #[derive(Debug, PartialEq, Clone, Copy)]
        pub enum Traditional {
            $(
                $traditional,
            )*

        }

        impl From<Lancelot> for OpenKey {
            fn from(value: Lancelot) -> Self {
                match value {
                    $(
                        Lancelot::$lancelot => OpenKey::$open_key,
                    )*
                }
            }
        }


        impl From<Traditional> for OpenKey {
            fn from(value: Traditional) -> Self {
                match value {
                    $(
                        Traditional::$traditional => OpenKey::$open_key,
                    )*
                }
            }
        }

        impl From<OpenKey> for Lancelot {
            fn from(value: OpenKey) -> Self {
                match value {
                    $(
                        OpenKey::$open_key => Lancelot::$lancelot,
                    )*
                }
            }
        }

        impl From<Traditional> for Lancelot {
            fn from(value: Traditional) -> Self {
                match value {
                    $(
                        Traditional::$traditional => Lancelot::$lancelot,
                    )*
                }
            }

        }

        impl From<OpenKey> for Traditional {
            fn from(value: OpenKey) -> Self {
                match value {
                    $(
                        OpenKey::$open_key => Traditional::$traditional,
                    )*
                }
            }
        }

        impl From<Lancelot> for Traditional {
            fn from(value: Lancelot) -> Self {
                match value {
                    $(
                        Lancelot::$lancelot => Traditional::$traditional,
                    )*
                }
            }
        }

        impl TryFrom<(u8, bool)> for Lancelot {
            type Error = ();
            fn try_from<'a>(value: (u8, bool)) -> Result<Self, Self::Error> {
                Ok(match value {
                    $(
                        ($num, $is_major) => Self::$lancelot,
                    )*
                    _ => return Err(())
                })
            }
        }


        impl TryFrom<(u8, bool)> for Traditional {
            type Error = ();
            fn try_from(value: (u8, bool)) -> Result<Self, Self::Error> {
                Ok(match value {
                    $(
                        ($num, $is_major) => Self::$traditional,
                    )*
                    _ => return Err(())
                })
            }
        }

        impl ToString for Lancelot {
            fn to_string(&self) -> String {
                match self {
                    $(
                        Self::$lancelot => format!("{}{}", $num, if !$is_major { "A"} else {"B"}),
                    )*
                }
            }
        }


    };
}

impl TryFrom<(u8, bool)> for OpenKey {
    type Error = ();
    fn try_from(value: (u8, bool)) -> Result<Self, Self::Error> {
        // OpenKey is offsetted by five, let's do it manual
        Ok(match value {
            (1, false) => Self::OneM,
            (1, true) => Self::OneD,
            (2, false) => Self::TwoM,
            (2, true) => Self::TwoD,
            (3, false) => Self::ThreeM,
            (3, true) => Self::ThreeD,
            (4, false) => Self::FourM,
            (4, true) => Self::FourD,
            (5, false) => Self::FiveM,
            (5, true) => Self::FiveD,
            (6, false) => Self::SixM,
            (6, true) => Self::SixD,
            (7, false) => Self::SevenM,
            (7, true) => Self::SevenD,
            (8, false) => Self::EightM,
            (8, true) => Self::EightD,
            (9, false) => Self::NineM,
            (9, true) => Self::NineD,
            (10, false) => Self::TenM,
            (10, true) => Self::TenD,
            (11, false) => Self::ElevenM,
            (11, true) => Self::ElevenD,
            (12, false) => Self::TwelveM,
            (12, true) => Self::TwelveD,
            _ => return Err(()),
        })
    }
}

impl ToString for OpenKey {
    fn to_string(&self) -> String {
        match self {
            OpenKey::SixM => "6m",
            OpenKey::SixD => "6d",
            OpenKey::SevenM => "7m",
            OpenKey::SevenD => "7d",
            OpenKey::EightM => "8m",
            OpenKey::EightD => "8d",
            OpenKey::NineM => "9m",
            OpenKey::NineD => "9d",
            OpenKey::TenM => "10m",
            OpenKey::TenD => "10d",
            OpenKey::ElevenM => "11m",
            OpenKey::ElevenD => "11d",
            OpenKey::TwelveM => "12m",
            OpenKey::TwelveD => "12d",
            OpenKey::OneM => "1m",
            OpenKey::OneD => "1d",
            OpenKey::TwoM => "2m",
            OpenKey::TwoD => "2d",
            OpenKey::ThreeM => "3m",
            OpenKey::ThreeD => "3d",
            OpenKey::FourM => "4m",
            OpenKey::FourD => "4d",
            OpenKey::FiveM => "5m",
            OpenKey::FiveD => "5d",
        }
        .to_string()
    }
}

// Generate Lancelot, OpenKey and Traditional enums with all From<_> traits
key_notations! {
   (1, false, OneA, SixM, AFlatMinor),       // Abm | A♭m  | G#m | gis
   (1, true, OneB, SixD, BMajor),            // B
   (2, false, TwoA, SevenM, EFlatMinor),     // Ebm
   (2, true, TwoB, SevenD, FSharpMajor),     // F# | Gb | G♭
   (3, false, ThreeA, EightM, BFlatMinor),   // Bbm
   (3, true, ThreeB, EightD, DFlatMajor),    // Db | D♭
   (4, false, FourA, NineM, FMinor),         // Fm
   (4, true, FourB, NineD, AFlatMajor),      // Ab | A♭
   (5, false, FiveA, TenM, CMinor),          // Cm
   (5, true, FiveB, TenD, EFlatMajor),       // Eb | E♭
   (6, false, SixA, ElevenM, GMinor),        // Gm
   (6, true, SixB, ElevenD, BFlatMajor),     // Bb | B♭
   (7, false, SevenA, TwelveM, DMinor),      // Dm
   (7, true, SevenB, TwelveD, FMajor),       // F
   (8, false, EightA, OneM, AMinor),         // Am
   (8, true, EightB, OneD, CMajor),          // C
   (9, false, NineA, TwoM, EMinor),          // Em
   (9, true, NineB, TwoD, GMajor),           // G
   (10, false, TenA, ThreeM, BMinor),        // Bm | Cb | C♭
   (10, true, TenB, ThreeD, DMajor),         // D
   (11, false, ElevenA, FourM, FSharpMinor), // F#m
   (11, true, ElevenB, FourD, AMajor),       // A
   (12, false, TwelveA, FiveM, DFlatMinor),  // Dbm | D♭m | C#m
   (12, true, TwelveB, FiveD, EMajor),       // E
}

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

pub struct Parser {}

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
    CompleteTraditional(Traditional),
    CompleteLancelot(Lancelot),
    CompleteOpenKey(OpenKey),
}

impl Parser {
    pub fn from_string<'a>(s: &str) -> Result<Lancelot, &'a str> {
        Self::from_tokens(Token::from_string(s))
    }

    pub fn from_tokens<'a>(tokens: Vec<Token>) -> Result<Lancelot, &'a str> {
        let mut state = ParserState::Init;
        macro_rules switch_state {
            ($new_state:path) => {
                {
                    let new_state = $new_state;
                    println!("Switch from old_state={state:?} to new_state={new_state:?}");
                    state = new_state;
                
                }
            
            }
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
                                switch_state!(ParserState::CompleteLancelot(
                                    (number, false).try_into().unwrap(),
                                ))
                            }
                            Alphabetic::B => {
                                // Lancelot major
                                switch_state!(ParserState::CompleteLancelot(
                                    (number, true).try_into().unwrap(),
                                ))
                            }
                            Alphabetic::M => {
                                // OpenKey minor
                                switch_state!(ParserState::CompleteOpenKey(
                                    (number, false).try_into().unwrap(),
                                ))
                            }
                            Alphabetic::D => {
                                // OpenKey major
                                switch_state!(ParserState::CompleteOpenKey(
                                    (number, true).try_into().unwrap(),
                                ))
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
                        Alphabetic::B => switch_state!(ParserState::Alphabetic(alphabetic)),
                        _ => todo!(),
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
                ParserState::CompleteTraditional(traditional) => return Ok(traditional.into()),
                ParserState::CompleteLancelot(lancelot) => return Ok(lancelot),
                ParserState::CompleteOpenKey(open_key) => return Ok(open_key.into()),
                ParserState::AlphabeticFlat(key) => match t {
                    Token::Number(_) => todo!(),
                    Token::Alphabetic(alphabetic) => match alphabetic {
                        Alphabetic::M => switch_state!(ParserState::AlphabeticFlatMinor(key)),
                        _ => todo!(),
                    },
                    Token::Flat => todo!(),
                    Token::Sharp => todo!(),
                },
                ParserState::AlphabeticSharp(key) => match t {
                    Token::Number(_) => todo!(),
                    Token::Alphabetic(alphabetic) => match alphabetic {
                        Alphabetic::M => switch_state!(ParserState::AlphabeticSharpMinor(key)),
                        _ => todo!(),
                    },
                    Token::Flat => todo!(),
                    Token::Sharp => todo!(),
                },
                ParserState::AlphabeticFlatMinor(_) => todo!(),
                ParserState::AlphabeticSharpMinor(_) => todo!(),
                ParserState::AlphabeticMinor(_) => todo!(),
            }
        }
        match state {
            ParserState::Init => Err("No tokens"),
            ParserState::Alphabetic(alphabetic) => match alphabetic {
                Alphabetic::A => Ok(Traditional::AMajor.into()),
                Alphabetic::B => Ok(Traditional::BMajor.into()),
                Alphabetic::C => Ok(Traditional::CMajor.into()),
                Alphabetic::D => Ok(Traditional::DMajor.into()),
                Alphabetic::E => Ok(Traditional::EMajor.into()),
                Alphabetic::F => Ok(Traditional::FMajor.into()),
                Alphabetic::G => Ok(Traditional::GMajor.into()),
                Alphabetic::M => Err("M is not a valid key notation"),
            },
            ParserState::Number(_) => Err("Missing major or minor indicator (A,B,D,M)"),
            ParserState::AlphabeticFlat(alphabetic) => match alphabetic {
                Alphabetic::A => Ok(Traditional::AFlatMajor.into()),
                Alphabetic::B => Ok(Traditional::BFlatMajor.into()),
                Alphabetic::C => todo!(),

                Alphabetic::D => Ok(Traditional::DFlatMajor.into()),
                Alphabetic::E => Ok(Traditional::EFlatMajor.into()),
                Alphabetic::F => todo!(),
                Alphabetic::G => Ok(Traditional::FSharpMajor.into()),
                Alphabetic::M => Err("M is not a valid key notation"),
            },
            ParserState::AlphabeticSharp(alphabetic) => match alphabetic {
                Alphabetic::A => todo!(),
                Alphabetic::B => todo!(),
                Alphabetic::C => todo!(),
                Alphabetic::D => todo!(),
                Alphabetic::E => todo!(),
                Alphabetic::F => Ok(Traditional::FSharpMajor.into()),
                Alphabetic::G => todo!(),
                Alphabetic::M => todo!(),
            },
            ParserState::CompleteTraditional(traditional) => Ok(traditional.into()),
            ParserState::CompleteLancelot(lancelot) => Ok(lancelot),
            ParserState::CompleteOpenKey(open_key) => Ok(open_key.into()),
            ParserState::AlphabeticFlatMinor(alphabetic) => match alphabetic {
                Alphabetic::A => Ok(Traditional::AFlatMinor.into()),
                Alphabetic::B => Ok(Traditional::BFlatMinor.into()),
                Alphabetic::C => todo!(),
                Alphabetic::D => Ok(Traditional::DFlatMinor.into()),
                Alphabetic::E => Ok(Traditional::EFlatMinor.into()),
                Alphabetic::F => todo!(),
                Alphabetic::G => todo!(),
                Alphabetic::M => todo!(),
            },
            ParserState::AlphabeticSharpMinor(alphabetic) => match alphabetic {
                Alphabetic::A => todo!(),
                Alphabetic::B => todo!(),
                Alphabetic::C => todo!(),
                Alphabetic::D => todo!(),
                Alphabetic::E => todo!(),
                Alphabetic::F => Ok(Traditional::FSharpMinor.into()),
                Alphabetic::G => todo!(),
                Alphabetic::M => todo!(),
            },
            ParserState::AlphabeticMinor(alphabetic) => match alphabetic {
                Alphabetic::A => Ok(Traditional::AMinor.into()),
                Alphabetic::B => Ok(Traditional::BMinor.into()),
                Alphabetic::C => Ok(Traditional::CMinor.into()),
                Alphabetic::D => Ok(Traditional::DMinor.into()),
                Alphabetic::E => Ok(Traditional::EMinor.into()),
                Alphabetic::F => Ok(Traditional::FMinor.into()),
                Alphabetic::G => Ok(Traditional::GMinor.into()),
                Alphabetic::M => todo!(),
            },
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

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
        assert_eq!(Parser::from_string("1A"), Ok(Lancelot::OneA));
        assert_eq!(Parser::from_string("1A"), Ok(Lancelot::OneA));
        assert_eq!(Parser::from_string("1B"), Ok(Lancelot::OneB));
        assert_eq!(Parser::from_string("F#m"), Ok(Lancelot::ElevenA));
        assert_eq!(Parser::from_string("1D"), Ok(Lancelot::EightB));
        assert_eq!(Parser::from_string("Abm"), Ok(Lancelot::OneA));
    }

    #[test]
    fn to_string() {
        let test_cases = vec!["1A", "1B", "11A"];
        for t in &test_cases {
            let parsed = Parser::from_string(t).unwrap();
            assert_eq!(parsed.to_string(), t.to_string());
        }

        let test_cases: Vec<String> = (1..13)
            .flat_map(|i| [format!("{}m", i), format!("{}d", i)])
            .collect();
        for t in &test_cases {
            let parsed: OpenKey = Parser::from_string(t).unwrap().try_into().unwrap();
            assert_eq!(parsed.to_string(), t.to_string());
        }
    }
}
