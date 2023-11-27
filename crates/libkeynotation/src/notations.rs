use crate::KeyParser;

pub fn wrap(number: i32) -> i32 {
    number.rem_euclid(24).abs()
}

macro_rules! generate_key {
    ($(($chromatic:tt, $chromatic_num: tt, $lancelot_num: tt, $open_key_num: tt, $is_major: tt, $chromatic_str: tt),)*) => {
        #[derive(Debug, PartialEq, Clone, Copy)]
        pub enum Key {
            $(
                $chromatic
            ),*
        }

        impl Key {
            pub fn from_string(s: &str) -> Result<Self, ()> {
                Ok(KeyParser::try_from_string(s).map_err(|_| ())?.key())
            }
            pub fn from_number(number: i32) -> Result<Self, ()> {
                Ok(match number {
                    $(
                        $chromatic_num => Self::$chromatic,
                    )*
                    _ => return Err(())
                })
            }
            pub fn from_number_wrapping(number: i32) -> Self {
                let number = wrap(number);
                Self::from_number(number).expect("unreachable")
            }

            pub fn number(&self) -> i32 {
                match self {
                    $(
                        Self::$chromatic => $chromatic_num
                    ),*
                }
            }

            pub fn from_open_key_numeric(number: i32, is_major: bool) -> Result<Self, ()> {
                Ok(match (number, is_major) {
                    $(
                       ($open_key_num, $is_major) => Self::$chromatic,
                    )*
                    _ => return Err(())
                })

            }

            pub fn from_open_key_numeric_wrapping(number: i32, is_major: bool) -> Result<Self, ()> {
                let number = wrap(number);
                Self::from_open_key_numeric(number, is_major)
            }

            pub fn open_key_numeric(&self) -> (i32, bool) {
                match self {
                    $(
                        Self::$chromatic => ($open_key_num, $is_major)
                    ),*
                }
            }

            pub fn from_lancelot_numeric(number: i32, is_major: bool) -> Result<Self, ()> {
                if number > 24 {
                }
                Ok(match (number, is_major) {
                    $(
                       ($lancelot_num, $is_major) => Self::$chromatic,
                    )*
                    _ => return Err(())
                })

            }

            pub fn from_lancelot_numeric_wrapping(number: i32, is_major: bool) -> Result<Self, ()> {
                Self::from_lancelot_numeric(wrap(number), is_major)
            }

            pub fn lancelot_numeric(&self) -> (i32, bool) {
                match self {
                    $(
                        Self::$chromatic => ($lancelot_num, $is_major)
                    ),*
                }
            }

            pub fn transpose_semitones(&self, semitones: i32) -> Self {
                Self::from_number_wrapping(self.number() as i32 + semitones)
            }


            pub fn transpose_tones(&self, tones: i32) -> Self {
                Self::from_number_wrapping(self.number() as i32 + tones * 2)
            }

            pub fn transpose_factor(&self, factor: f32) -> Self {
                self.transpose_tones(factor_to_semitones(factor).round() as i32)
            }


            pub fn chromatic(&self) -> String {
                match self {
                    $(
                        Self::$chromatic => $chromatic_str
                    ),*
                }.to_string()
            }

            pub fn open_key(&self) -> String {
                match self {
                    $(
                        Self::$chromatic => format!("{}{}", $open_key_num, if $is_major { "d" } else { "m" })
                    ),*
                }.to_string()

            }

            pub fn lancelot(&self) -> String {
                match self {
                    $(
                        Self::$chromatic => format!("{}{}", $lancelot_num, if $is_major { "B" } else { "A" })
                    ),*
                }.to_string()

            }
        }

        impl std::fmt::Display for Key {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.chromatic())
            }
        }
    }
}
/*
- First column describes the chromatic ordering. This is helpful for semitone tansposing.
- Second column describes the open key ordering. This is helpful for
circle of fifths/knowing which keys are harmonic to each other.
- Third colum is the identifier of the Key enum variant
- Fourth column is the string representation of the chromatic key variant
- Sixth column is the lancelot string representation
- Seventh column is the open key string representation
*/

generate_key! {
    (CMajor       ,  0,  8,  1,  true, "C"),
    (DFlatMajor   ,  1,  3,  8,  true, "Db"),
    (DMajor       ,  2, 10,  3,  true, "D"),
    (EFlatMajor   ,  3,  5, 10,  true, "Eb"),
    (EMajor       ,  4, 12,  5,  true, "E"),
    (FMajor       ,  5,  7,  0,  true, "F"),
    (FSharpMajor  ,  6,  2,  7,  true, "F#"),
    (GMajor       ,  7,  9,  2,  true, "G"),
    (AFlatMajor   ,  8,  4,  9,  true, "Ab"),
    (AMajor       ,  9, 11,  4,  true, "A"),
    (BFlatMajor   , 10,  6, 11,  true, "Bb"),
    (BMajor       , 11,  1,  6,  true, "B"),
    (CMinor       , 12,  5, 10, false, "Cm"),
    (CSharpMinor  , 13, 12,  5, false, "C#m"),
    (DMinor       , 14,  7,  0, false, "Dm"),
    (EFlatMinor   , 15,  2,  7, false, "Ebm"),
    (EMinor       , 16,  9,  2, false, "Em"),
    (FMinor       , 17,  4,  9, false, "Fm"),
    (FSharpMinor  , 18, 11,  4, false, "F#m"),
    (GMinor       , 19,  6, 11, false, "Gm"),
    (GSharpMinor  , 20,  1,  6, false, "G#m"),
    (AMinor       , 21,  8,  1, false, "Am"),
    (BFlatMinor   , 22,  3,  8, false, "Bbm"),
    (BMinor       , 23, 10,  3, false, "Bm"),
}
pub fn factor_to_semitones(factor: f32) -> f32 {
    factor.log2() * 24.0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn from_number() {
        assert_eq!(Key::from_number_wrapping(-1), Key::BMinor);
        assert_eq!(Key::from_number_wrapping(0), Key::CMajor);
        assert_eq!(Key::from_number_wrapping(1), Key::DFlatMajor);
        assert_eq!(Key::from_number_wrapping(2), Key::DMajor);
        assert_eq!(Key::from_number_wrapping(22), Key::BFlatMinor);
        assert_eq!(Key::from_number_wrapping(23), Key::BMinor);
        assert_eq!(Key::from_number_wrapping(24), Key::CMajor);
    }

    #[test]
    fn test_transpose_semitones() {
        let root = Key::from_number_wrapping(0);
        println!("root={root:?}, root.number()={}", root.number());
        let transposed = root.transpose_semitones(24);
        println!("transposed={transposed:?}");

        assert_eq!(transposed, root);
        assert_eq!(root.transpose_semitones(2), Key::DMajor);
    }

    #[test]
    fn test_transpose_factor() {
        let root = Key::CMajor;
        println!("root={root:?}");

        assert_eq!(root.transpose_factor(2.0), root);
    }

    #[test]
    fn test_factor_to_semitones() {
        assert_eq!(factor_to_semitones(1.0), 0.0);
        assert_eq!(factor_to_semitones(2.0), 24.0);
        assert_eq!(factor_to_semitones(1.0595).round(), 2.0);
    }
}
