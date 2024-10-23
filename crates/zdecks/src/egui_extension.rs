use eframe::egui::{InnerResponse, Rect, TextWrapMode, Ui, UiBuilder, Vec2};

pub trait LibreCDJUI {
    fn add_min_space<R>(
        &mut self,
        size: Vec2,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R>;

    fn add_horizontal_min_space<R>(
        &mut self,
        size: Vec2,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<()>;
}

impl LibreCDJUI for Ui {
    fn add_min_space<R>(
        &mut self,
        size: Vec2,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let (id, rect) = self.allocate_space(size);
        self.allocate_new_ui(UiBuilder::new().max_rect(rect), |ui| {
            ui.set_min_width(size.x);
            ui.set_min_height(size.y);
            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
            add_contents(ui)
        })
    }

    fn add_horizontal_min_space<R>(
        &mut self,
        size: Vec2,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<()> {
        self.horizontal(|ui| {
            ui.add_min_space(size, add_contents);
        })
    }
}
