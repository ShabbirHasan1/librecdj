mod app;
mod colors;
mod egui_extension;
mod key_handling;
mod render_callback;
mod widgets;

use crate::app::App;
use eframe::{
    egui::mutex::RwLock,
    egui_wgpu::{
        RenderState, WgpuConfiguration, WgpuError, WgpuSetup::CreateNew, WgpuSetupCreateNew,
    },
    wgpu::{self, DeviceDescriptor, Instance, InstanceDescriptor, Limits, RequestAdapterOptions},
    Renderer,
};
use pollster::FutureExt;
use render_callback::RendererCallback;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};

pub static WGPU_RENDER_STATE: OnceLock<RenderState> = OnceLock::new();

fn main() {
    tracing_subscriber::fmt::init();

    let native_options = eframe::NativeOptions {
        wgpu_options: WgpuConfiguration {
            wgpu_setup: CreateNew(WgpuSetupCreateNew {
                device_descriptor: Arc::new(|adapter| {
                    let base_limits = if adapter.get_info().backend == wgpu::Backend::Gl {
                        wgpu::Limits::downlevel_webgl2_defaults()
                    } else {
                        wgpu::Limits::default()
                    };

                    wgpu::DeviceDescriptor {
                        label: Some("egui wgpu device"),
                        required_features: wgpu::Features::default(),
                        required_limits: wgpu::Limits {
                            // When using a depth buffer, we have to be able to create a texture
                            // large enough for the entire surface, and we want to support 4k+ displays.
                            max_texture_dimension_2d: 8192,

                            max_storage_buffers_per_shader_stage: 1,
                            max_storage_buffer_binding_size: 128 << 20,
                            ..base_limits
                        },
                        memory_hints: wgpu::MemoryHints::default(),
                    }
                }),
                ..Default::default()
            }),
            ..Default::default()
        },
        ..Default::default()
    };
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
