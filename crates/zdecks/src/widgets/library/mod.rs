use eframe::egui::{
    self, Color32, Label, Rect, Rounding, Sense, TextWrapMode, Ui, UiBuilder, Vec2,
};

pub struct LibraryWidget<'a> {
    pub library_state: &'a libbackend::library::LibraryState,
}

impl<'a> egui::Widget for LibraryWidget<'a> {
    fn ui(mut self, ui: &mut Ui) -> egui::Response {
        let clip_rect = ui.clip_rect();
        ui.style_mut().spacing.item_spacing = Vec2::new(0.0, 0.0);
        ui.painter()
            .rect_filled(clip_rect, Rounding::default(), Color32::WHITE);

        let mut response = ui.allocate_rect(clip_rect, egui::Sense::click());

        ui.allocate_ui_at_rect(clip_rect, |ui| {
            let height = clip_rect.height();
            let width = clip_rect.width();
            println!("height={height} width={width}");
            const MIN_ITEM_HEIGHT: f32 = 70.0;
            let count_fitting_items = (height / MIN_ITEM_HEIGHT).floor() as usize;
            let real_item_height = height / (count_fitting_items as f32);

            let first_item_display = self
                .library_state
                .selected
                .saturating_sub(count_fitting_items.saturating_sub(1) / 2);

            let last_item_display = first_item_display + (count_fitting_items - 1);
            for i in first_item_display..=last_item_display {
                ui.horizontal(|ui| {
                    let (rect, mut response) = ui.allocate_exact_size(
                        Vec2::new(width, real_item_height),
                        egui::Sense::click(),
                    );
                    ui.allocate_ui_at_rect(rect, |ui| {
                        self.item(ui, i);
                    });
                });
            }
        });

        response
    }
}

impl<'a> LibraryWidget<'a> {
    pub fn item(&mut self, ui: &mut Ui, i: usize) {
        let item_space = ui.available_rect_before_wrap();
        if let Some(item) = self.library_state.items.get(i) {
            let is_selected = i == self.library_state.selected;

            ui.painter().rect_filled(
                item_space,
                Rounding::default(),
                if is_selected {
                    Color32::LIGHT_BLUE
                } else {
                    Color32::WHITE
                },
            );

            let mut render_library_item = |artist: &str, track_title: &str| {
                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                ui.style_mut().override_text_valign = Some(egui::Align::Min);
                ui.add_space(28.0);
                ui.add_sized([200.0, 20.0], Label::new(artist).halign(egui::Align::Min));
                ui.add_space(28.0);
                ui.add_sized([200.0, 20.0], Label::new(track_title));
            };
            match item {
                libbackend::library::LibraryItem::Dir(dir_name) => {
                    render_library_item(&dir_name, "")
                }
                libbackend::library::LibraryItem::File {
                    name,
                    path,
                    metadata,
                } => {
                    let artist = metadata
                        .as_ref()
                        .map(|m| m.artist.clone().to_string())
                        .unwrap_or(name.to_string());
                    let title = metadata
                        .as_ref()
                        .map(|m| m.title.clone().to_string())
                        .unwrap_or("".to_string());
                    render_library_item(&artist, &title)
                }

                libbackend::library::LibraryItem::Section { name } => {
                    render_library_item(&name, "")
                }
            }
        } else {
            ui.painter()
                .rect_filled(item_space, Rounding::default(), Color32::WHITE);
        }
    }
}
