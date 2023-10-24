use tracing::debug;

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
   (1, false, OneA, SixM, AFlatMinor),       // Abm | A♭m  | G#m
   (1, true, OneB, SixD, BMajor),            // B
   (2, false, TwoA, SevenM, EFlatMinor),     // Ebm | E♭m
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

enum KeyNotationInner {
    Traditional(Traditional),
    OpenKey(OpenKey),
    Lancelot(Lancelot),
}
macro_rules! impl_from_notation_inner_for {
    ($type:ident) => {
        impl From<KeyNotationInner> for $type {
            fn from(v: KeyNotationInner) -> Self {
                match v {
                    KeyNotationInner::Traditional(t) => t.into(),
                    KeyNotationInner::OpenKey(t) => t.into(),
                    KeyNotationInner::Lancelot(t) => t.into(),
                }
            }
        }
    };
}
impl_from_notation_inner_for!(OpenKey);
impl_from_notation_inner_for!(Traditional);
impl_from_notation_inner_for!(Lancelot);

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum KeyNotationType {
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
    CompleteLancelot(Lancelot),
    CompleteOpenKey(OpenKey),
}

pub struct KeyNotation {
    inner: KeyNotationInner,
}

impl KeyNotation {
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

        macro_rules! ok_traditional {
            ($traditional:expr) => {
                return Ok(Self {
                    inner: KeyNotationInner::Traditional($traditional),
                })
            };
        }
        macro_rules! ok_open_key {
            ($open_key:expr) => {
                return Ok(Self {
                    inner: KeyNotationInner::OpenKey($open_key),
                })
            };
        }
        macro_rules! ok_self_lancelot {
            ($lancelot:expr) => {
                return Ok(Self {
                    inner: KeyNotationInner::Lancelot($lancelot),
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

                ParserState::CompleteLancelot(lancelot) => ok_self_lancelot!(lancelot),
                ParserState::CompleteOpenKey(open_key) => ok_open_key!(open_key),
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
                Alphabetic::A => ok_traditional!(Traditional::AMajor),
                Alphabetic::B => ok_traditional!(Traditional::BMajor),
                Alphabetic::C => ok_traditional!(Traditional::CMajor),
                Alphabetic::D => ok_traditional!(Traditional::DMajor),
                Alphabetic::E => ok_traditional!(Traditional::EMajor),
                Alphabetic::F => ok_traditional!(Traditional::FMajor),
                Alphabetic::G => ok_traditional!(Traditional::GMajor),
                Alphabetic::M => Err("M is not a valid key notation"),
            },
            ParserState::Number(_) => Err("Missing major or minor indicator (A,B,D,M)"),
            ParserState::AlphabeticFlat(alphabetic) => match alphabetic {
                Alphabetic::A => ok_traditional!(Traditional::AFlatMajor),
                Alphabetic::B => ok_traditional!(Traditional::BFlatMajor),
                Alphabetic::C => ok_traditional!(Traditional::BMinor), // Cb == Bm

                Alphabetic::D => ok_traditional!(Traditional::DFlatMajor),
                Alphabetic::E => ok_traditional!(Traditional::EFlatMajor),
                Alphabetic::F => not_implemented!(),
                Alphabetic::G => ok_traditional!(Traditional::FSharpMajor),
                Alphabetic::M => Err("M is not a valid key notation"),
            },
            ParserState::AlphabeticSharp(alphabetic) => match alphabetic {
                Alphabetic::A => not_implemented!(),
                Alphabetic::B => not_implemented!(),
                Alphabetic::C => not_implemented!(),
                Alphabetic::D => not_implemented!(),
                Alphabetic::E => not_implemented!(),
                Alphabetic::F => ok_traditional!(Traditional::FSharpMajor),
                Alphabetic::G => not_implemented!(),
                Alphabetic::M => not_implemented!(),
            },
            ParserState::CompleteLancelot(lancelot) => ok_self_lancelot!(lancelot),
            ParserState::CompleteOpenKey(open_key) => ok_open_key!(open_key),
            ParserState::AlphabeticFlatMinor(alphabetic) => match alphabetic {
                Alphabetic::A => ok_traditional!(Traditional::AFlatMinor),
                Alphabetic::B => ok_traditional!(Traditional::BFlatMinor),
                Alphabetic::C => not_implemented!(),
                Alphabetic::D => ok_traditional!(Traditional::DFlatMinor),
                Alphabetic::E => ok_traditional!(Traditional::EFlatMinor),
                Alphabetic::F => not_implemented!(),
                Alphabetic::G => not_implemented!(),
                Alphabetic::M => not_implemented!(),
            },
            ParserState::AlphabeticSharpMinor(alphabetic) => match alphabetic {
                Alphabetic::A => not_implemented!(),
                Alphabetic::B => not_implemented!(),
                Alphabetic::C => ok_traditional!(Traditional::DFlatMinor), // C#m == Dbm
                Alphabetic::D => not_implemented!(),
                Alphabetic::E => not_implemented!(),
                Alphabetic::F => ok_traditional!(Traditional::FSharpMinor),
                Alphabetic::G => ok_traditional!(Traditional::AFlatMinor), // G#m == Abm
                Alphabetic::M => not_implemented!(),
            },
            ParserState::AlphabeticMinor(alphabetic) => match alphabetic {
                Alphabetic::A => ok_traditional!(Traditional::AMinor),
                Alphabetic::B => ok_traditional!(Traditional::BMinor),
                Alphabetic::C => ok_traditional!(Traditional::CMinor),
                Alphabetic::D => ok_traditional!(Traditional::DMinor),
                Alphabetic::E => ok_traditional!(Traditional::EMinor),
                Alphabetic::F => ok_traditional!(Traditional::FMinor),
                Alphabetic::G => ok_traditional!(Traditional::GMinor),
                Alphabetic::M => not_implemented!(),
            },
        }
    }

    pub fn r#type(&self) -> KeyNotationType {
        match &self.inner {
            KeyNotationInner::Traditional(_) => KeyNotationType::Traditional,
            KeyNotationInner::OpenKey(_) => KeyNotationType::OpenKey,
            KeyNotationInner::Lancelot(_) => KeyNotationType::Lancelot,
        }
    }
    pub fn into_lancelot(self) -> Lancelot {
        self.inner.into()
    }
    pub fn into_open_key(self) -> OpenKey {
        self.inner.into()
    }
    pub fn into_traditional(self) -> Traditional {
        self.inner.into()
    }
    fn into_inner(self) -> KeyNotationInner {
        self.inner
    }
}

macro_rules! impl_from_notation_for {
    ($type:ident) => {
        impl From<KeyNotation> for $type {
            fn from(v: KeyNotation) -> Self {
                v.into_inner().into()
            }
        }
    };
}

impl_from_notation_for!(OpenKey);
impl_from_notation_for!(Traditional);
impl_from_notation_for!(Lancelot);

#[cfg(test)]
mod test {
    use super::*;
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
            ($str:expr, KeyNotationType::$t:ident, Lancelot::$l:ident) => {{
                let notation = KeyNotation::try_from_string($str).unwrap();
                assert_eq!(notation.r#type(), KeyNotationType::$t);

                assert_eq!(notation.into_lancelot(), Lancelot::$l);
            }};
        }
        test_case!("1A", KeyNotationType::Lancelot, Lancelot::OneA);
        test_case!("1A", KeyNotationType::Lancelot, Lancelot::OneA);
        test_case!("1B", KeyNotationType::Lancelot, Lancelot::OneB);
        test_case!("F#m", KeyNotationType::Traditional, Lancelot::ElevenA);
        test_case!("1D", KeyNotationType::OpenKey, Lancelot::EightB);
        test_case!("Abm", KeyNotationType::Traditional, Lancelot::OneA);
        test_case!("A♭m", KeyNotationType::Traditional, Lancelot::OneA);
        test_case!("G#m", KeyNotationType::Traditional, Lancelot::OneA);
        test_case!("B", KeyNotationType::Traditional, Lancelot::OneB);
        test_case!("Ebm", KeyNotationType::Traditional, Lancelot::TwoA);
        test_case!("E♭m", KeyNotationType::Traditional, Lancelot::TwoA);
        test_case!("F#", KeyNotationType::Traditional, Lancelot::TwoB);
        test_case!("Gb", KeyNotationType::Traditional, Lancelot::TwoB);
        test_case!("G♭", KeyNotationType::Traditional, Lancelot::TwoB);
        test_case!("Bbm", KeyNotationType::Traditional, Lancelot::ThreeA);
        test_case!("Db", KeyNotationType::Traditional, Lancelot::ThreeB);
        test_case!("D♭", KeyNotationType::Traditional, Lancelot::ThreeB);
        test_case!("Fm", KeyNotationType::Traditional, Lancelot::FourA);
        test_case!("Ab", KeyNotationType::Traditional, Lancelot::FourB);
        test_case!("A♭", KeyNotationType::Traditional, Lancelot::FourB);
        test_case!("Cm", KeyNotationType::Traditional, Lancelot::FiveA);
        test_case!("Eb", KeyNotationType::Traditional, Lancelot::FiveB);
        test_case!("E♭", KeyNotationType::Traditional, Lancelot::FiveB);
        test_case!("Gm", KeyNotationType::Traditional, Lancelot::SixA);
        test_case!("Bb", KeyNotationType::Traditional, Lancelot::SixB);
        test_case!("B♭", KeyNotationType::Traditional, Lancelot::SixB);
        test_case!("Dm", KeyNotationType::Traditional, Lancelot::SevenA);
        test_case!("F", KeyNotationType::Traditional, Lancelot::SevenB);
        test_case!("Am", KeyNotationType::Traditional, Lancelot::EightA);
        test_case!("C", KeyNotationType::Traditional, Lancelot::EightB);
        test_case!("Em", KeyNotationType::Traditional, Lancelot::NineA);
        test_case!("G", KeyNotationType::Traditional, Lancelot::NineB);
        test_case!("Bm", KeyNotationType::Traditional, Lancelot::TenA);
        test_case!("Cb", KeyNotationType::Traditional, Lancelot::TenA);
        test_case!("C♭", KeyNotationType::Traditional, Lancelot::TenA);
        test_case!("D", KeyNotationType::Traditional, Lancelot::TenB);
        test_case!("F#m", KeyNotationType::Traditional, Lancelot::ElevenA);
        test_case!("A", KeyNotationType::Traditional, Lancelot::ElevenB);
        test_case!("Dbm", KeyNotationType::Traditional, Lancelot::TwelveA);
        test_case!("D♭m", KeyNotationType::Traditional, Lancelot::TwelveA);
        test_case!("C#m", KeyNotationType::Traditional, Lancelot::TwelveA);
        test_case!("E", KeyNotationType::Traditional, Lancelot::TwelveB);

        test_case!("1A (Abm)", KeyNotationType::Lancelot, Lancelot::OneA);
    }

    #[test]
    fn to_string() {
        let test_cases: Vec<String> = (1..13)
            .flat_map(|i| [format!("{}A", i), format!("{}B", i)])
            .collect();
        for t in &test_cases {
            let parsed = KeyNotation::try_from_string(t).unwrap();
            assert_eq!(parsed.into_lancelot().to_string(), t.to_string());
        }

        let test_cases: Vec<String> = (1..13)
            .flat_map(|i| [format!("{}m", i), format!("{}d", i)])
            .collect();
        for t in &test_cases {
            let parsed: OpenKey = KeyNotation::try_from_string(t).unwrap().try_into().unwrap();
            assert_eq!(parsed.to_string(), t.to_string());
        }
    }
}
