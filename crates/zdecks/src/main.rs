mod app;
mod colors;
mod egui_extension;
mod key_handling;
mod render_callback;
mod widgets;

use crate::app::App;
use eframe::{
    egui::mutex::RwLock, egui_wgpu::{RenderState, WgpuError}, wgpu::{DeviceDescriptor, Instance, InstanceDescriptor, Limits, RequestAdapterOptions}, Renderer
};
use pollster::FutureExt;
use render_callback::RendererCallback;
use std::{path::Path, sync::{Arc, OnceLock}};

pub static WGPU_RENDER_STATE: OnceLock<RenderState> = OnceLock::new();

fn main() {
    tracing_subscriber::fmt::init();

    let native_options = eframe::NativeOptions::default();
    RendererCallback::init();
    eframe::run_native(
        "librecdj",
        native_options,
        Box::new(|cc| {
            let instance_descriptor = InstanceDescriptor::default();
            let mut wgpu_instance = Instance::new(instance_descriptor);

            let request_adapter_options = RequestAdapterOptions {
                ..Default::default()
            };
            let adapter = wgpu_instance
                .request_adapter(&request_adapter_options)
                .block_on()
                .expect("No suitable adapter found");

            let device_descriptor = DeviceDescriptor {
                required_limits: Limits {
                    max_storage_buffers_per_shader_stage: 1,
                    ..Default::default()
                },
                ..Default::default()
            };

            let device = adapter
                .request_device(&device_descriptor, Some(Path::new("gui/waveform")))
                .block_on()
                .expect("No suitable device found");
 
        let render_state = {
                crate::profile_scope!("RenderState::create"); // async yield give bad names using `profile_function`

                // This is always an empty list on web.
                #[cfg(not(target_arch = "wasm32"))]
                let available_adapters = instance.enumerate_adapters(wgpu::Backends::all());

                let adapter = {
                    crate::profile_scope!("request_adapter");
                    instance
                        .request_adapter(&wgpu::RequestAdapterOptions {
                            power_preference: config.power_preference,
                            compatible_surface: Some(surface),
                            force_fallback_adapter: false,
                        })
                        .block_on()
                        .ok_or_else(|| {
                            #[cfg(not(target_arch = "wasm32"))]
                            if available_adapters.is_empty() {
                                log::info!("No wgpu adapters found");
                            } else if available_adapters.len() == 1 {
                                log::info!(
                                    "The only available wgpu adapter was not suitable: {}",
                                    adapter_info_summary(&available_adapters[0].get_info())
                                );
                            } else {
                                log::info!(
                                    "No suitable wgpu adapter found out of the {} available ones: {}",
                                    available_adapters.len(),
                                    describe_adapters(&available_adapters)
                                );
                            }

                            WgpuError::NoSuitableAdapterFound
                        })?
                };

                #[cfg(target_arch = "wasm32")]
                log::debug!(
                    "Picked wgpu adapter: {}",
                    adapter_info_summary(&adapter.get_info())
                );

                #[cfg(not(target_arch = "wasm32"))]
                if available_adapters.len() == 1 {
                    log::debug!(
                        "Picked the only available wgpu adapter: {}",
                        adapter_info_summary(&adapter.get_info())
                    );
                } else {
                    log::info!(
                        "There were {} available wgpu adapters: {}",
                        available_adapters.len(),
                        describe_adapters(&available_adapters)
                    );
                    log::debug!(
                        "Picked wgpu adapter: {}",
                        adapter_info_summary(&adapter.get_info())
                    );
                }

                let capabilities = {
                    crate::profile_scope!("get_capabilities");
                    surface.get_capabilities(&adapter).formats
                };
                let target_format = crate::preferred_framebuffer_format(&capabilities)?;

                let (device, queue) = {
                    crate::profile_scope!("request_device");
                    adapter
                        .request_device(&(*config.device_descriptor)(&adapter), None)
                        .block_on()?
                };

                let renderer = Renderer::new(
                    &device,
                    target_format,
                    depth_format,
                    msaa_samples,
                    dithering,
                );

                // On wasm, depending on feature flags, wgpu objects may or may not implement sync.
                // It doesn't make sense to switch to Rc for that special usecase, so simply disable the lint.
                #[allow(clippy::arc_with_non_send_sync)]
                Ok(RenderState {
                    adapter: Arc::new(adapter),
                    #[cfg(not(target_arch = "wasm32"))]
                    available_adapters: available_adapters.into(),
                    device: Arc::new(device),
                    queue: Arc::new(queue),
                    target_format,
                    renderer: Arc::new(RwLock::new(renderer)),
                })
            }; 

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
