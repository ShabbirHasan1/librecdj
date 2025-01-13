mod app;
mod colors;
mod egui_extension;
mod key_handling;
mod render_callback;
mod widgets;

use crate::app::App;
use eframe::egui_wgpu::RenderState;
use render_callback::RendererCallback;
use std::sync::OnceLock;

pub static WGPU_RENDER_STATE: OnceLock<RenderState> = OnceLock::new();

fn main() {
    tracing_subscriber::fmt::init();

    let native_options = eframe::NativeOptions::default();
    RendererCallback::init();
    eframe::run_native(
        "librecdj",
        native_options,
        Box::new(|cc| {
            WGPU_RENDER_STATE
                .set(
                    cc.wgpu_render_state
                        .clone()
                        .expect("wgpu render state is not available"),
                )
                .map_err(|_err| ())
                .expect("Could not set wgpu render state");
            Ok(Box::new(App::new(cc)))
        }),
    )
    .expect("Failed starting gui");
}

pub fn wgpu_render_state() -> &'static RenderState {
    WGPU_RENDER_STATE
        .get()
        .expect("Could not find wgpu render state")
}
