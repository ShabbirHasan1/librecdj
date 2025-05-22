use eframe::egui::Color32;
use std::cell::LazyCell;

macro_rules! colors {
    ($($key: ident: $hex: expr),*) => {
        $(
            pub const $key: LazyCell<Color32> = LazyCell::new(|| Color32::from_hex($hex).unwrap());
        )*
    }
}

colors! {
    COLOR_TEXT: "#0b0b0b",
    COLOR_TEXT_LIGHT: "#797979",
    COLOR_ROW_A: "#f3f3f3",
    COLOR_ROW_B: "#e6e6e6",
    COLOR_ROW_SELECTED: "#acc6f1"
}
