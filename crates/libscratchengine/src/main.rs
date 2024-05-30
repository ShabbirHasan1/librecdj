mod jack;

use std::{f32::consts::TAU, thread::sleep, time::Duration};

use crate::jack::{Event, JackBackend};
use eframe::{
    egui::{self, vec2, Color32, Pos2, Sense, Stroke, Ui, Vec2},
    Frame,
};
use egui_plot::{Line, Plot, PlotPoint, PlotPoints};
use rtrb::Consumer;
use tracing::{debug, info};

struct LowPass {
    b: f64,
    y: f64,
}

impl LowPass {
    pub fn new(decay: f64) -> Self {
        Self {
            b: 1.0 - decay,
            y: 0.0,
        }
    }
    pub fn reset(&mut self) {
        self.y = 0.0;
    }

    pub fn filter(&mut self, x: f64) -> f64 {
        self.y += self.b * (x - self.y);
        self.y
    }
}

fn main() {
    tracing_subscriber::fmt::init();

    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(|cc| Box::new(MyEguiApp::new(cc))),
    )
    .expect("Failed starting gui");
}

struct MyEguiApp {
    angle: f32,
    lp_angle: f32,
    jack_backend: JackBackend,
    accum: i32,
    raw_points: Vec<[f64; 2]>,
    lp_points: Vec<[f64; 2]>,
    lp_filter: LowPass,
}

impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        let jack_backend = JackBackend::new();
        Self {
            angle: 0.0,
            lp_angle: 0.0,
            jack_backend,
            accum: 0,
            raw_points: vec![],
            lp_points: vec![],
            lp_filter: LowPass::new(0.5),
        }
    }
    fn reset(&mut self) {
        self.angle = 0.0;
        self.lp_angle = 0.0;
        self.accum = 0;
        self.raw_points.clear();
    }
}

impl eframe::App for MyEguiApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        while !self.jack_backend.consumer.is_empty() {
            let event = self.jack_backend.consumer.pop().expect("Failed popping");
            match event {
                Event::Jog { frame, time, value } => {
                    let angle = 360.0 * (value as f32) / 2048.0;
                    self.angle -= angle;
                    self.accum += value;
                    let value = value as f64;
                    let x = (frame + time) as f64;
                    let lp_value = self.lp_filter.filter(value);
                    let lp_angle = 360.0 * (lp_value as f32) / 2048.0;
                    self.lp_angle -= lp_angle;
                    self.raw_points.push([x, value as f64]);
                    self.lp_points.push([x, lp_value]);
                    debug!("self.angle={}", self.angle);
                    debug!("self.accum={}", self.accum);
                }
            }
            info!("event={event:?}");
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Hello World!");
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    draw_circle(ui, self.angle);
                    draw_circle(ui, self.lp_angle);
                    if ui.button("reset").clicked() {
                        self.reset()
                    }
                });
                ui.vertical_centered_justified(|ui| {
                    let raw_line = Line::new(self.raw_points.clone()).color(Color32::BLUE);
                    let lp_line = Line::new(self.lp_points.clone()).color(Color32::RED);
                    Plot::new("my_plot").show(ui, |plot_ui| {
                        plot_ui.line(raw_line);
                        plot_ui.line(lp_line);
                    });
                });
            });
            ctx.request_repaint();
        });
    }
}

const CIRCLE_SIZE: f32 = 256.0;

pub fn draw_circle(ui: &mut Ui, angle: f32) {
    let size = Vec2::splat(CIRCLE_SIZE);
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    let rect = response.rect;
    let c = rect.center();
    let r = rect.width() / 2.0 - 1.0;

    let color = Color32::from_gray(128);
    let stroke = Stroke::new(1.0, color);
    painter.circle_stroke(c, r, stroke);

    let line_point_a = rotate_point(c - vec2(0.0, r), c, angle);
    let line_point_b = rotate_point(c + vec2(0.0, r), c, angle);
    painter.line_segment([line_point_a, line_point_b], stroke);
}

pub fn rotate_point(point: Pos2, center: Pos2, angle: f32) -> Pos2 {
    let angle = angle.to_radians();
    let s: f32 = angle.sin();
    let c: f32 = angle.cos();

    // Translate point back to origin
    let translated_point = point - center;

    // Rotate point
    let translated_point = Pos2::new(
        translated_point.x * c - translated_point.y * s,
        translated_point.x * s - translated_point.y * c,
    );

    // Translate point back
    let translated_point = translated_point + center.to_vec2();
    translated_point
}
