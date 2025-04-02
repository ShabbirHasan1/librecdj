//! Render preview circles.
use crate::{render_callback::RendererCallback, wgpu_render_state};
use eframe::{
    egui::{self, load::SizedTexture, Image, TextureId},
    wgpu::{self, util::DeviceExt, *},
};
use libbackend::waveform::Waveform;
use once_cell::unsync::OnceCell;
use std::{
    cell::RefCell,
    num::{NonZero, NonZeroU64},
    sync::{LazyLock, Mutex},
};

const WAVEFORM_STORAGE_BUFFER_ARRAY_LEN: usize = 1024_usize * 100;

pub static WAVEFORM_PIPELINE: LazyLock<[WaveformPipeline; 4]> = LazyLock::new(|| {
    [
        WaveformPipeline::new(),
        WaveformPipeline::new(),
        WaveformPipeline::new(),
        WaveformPipeline::new(),
    ]
});

pub struct WaveformWidget {
    waveform_pipeline: &'static WaveformPipeline,
    waveform: Vec<u8>,
}

impl WaveformWidget {
    pub fn new(waveform_pipeline: &'static WaveformPipeline) -> Self {
        let len_samples = 1024;
        let mut waveform = vec![0_u8; len_samples * 4 * 4];
        for i in 0..len_samples {
            let value = (1. / len_samples as f32) * i as f32;
            waveform[i * 16 + 0..i * 16 + 4].copy_from_slice(value.to_le_bytes().as_slice());
        }
        Self {
            waveform_pipeline,
            waveform,
        }
    }
    pub fn update(&mut self, waveform: &Waveform, playhead_seconds: f32) {
        // let waveform_width_samples = 1024 * 32;
        // self.waveform.resize(4 * 4 * waveform_width_samples, 0);

        println!("playhead_seconds={playhead_seconds}");
        let playhead_samples =
            (playhead_seconds * waveform.sample_rate as f32) / waveform.window_size as f32;
        println!(
            "playhead_seconds={playhead_seconds} waveform.sample_rate={} playhead_samples={playhead_samples}",
            waveform.sample_rate
        );
        for i in 0..(self.waveform.len() / 16) {
            let (low, mid, high) = {
                // Center i
                // let i = i as i64 - (waveform_width_samples) as i64;
                let waveform_position_samples = playhead_samples as i64 + i as i64;
                if waveform_position_samples < 0
                    || waveform_position_samples >= waveform.bands.len() as i64
                {
                    (0., 0., 0.)
                } else {
                    let bands = waveform.bands[waveform_position_samples as usize];
                    (bands[0], bands[1], bands[2])
                }
            };
            self.waveform[i * 16 + 0..i * 16 + 4].copy_from_slice(low.to_le_bytes().as_slice());
            self.waveform[i * 16 + 4..i * 16 + 8].copy_from_slice(mid.to_le_bytes().as_slice());
            self.waveform[i * 16 + 8..i * 16 + 12].copy_from_slice(high.to_le_bytes().as_slice());
        }
    }
}

impl egui::Widget for WaveformWidget {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let mut encoder =
            wgpu_render_state()
                .device
                .create_command_encoder(&CommandEncoderDescriptor {
                    label: Some("Render animations"),
                });
        self.waveform_pipeline.run(&mut encoder, &self.waveform);
        RendererCallback::add(encoder.finish());
        ui.add(Image::new(SizedTexture::new(
            self.waveform_pipeline.texture_id,
            ui.available_size(),
        )))
    }
}

#[derive(Debug)]
pub struct WaveformPipeline {
    pipeline: RenderPipeline,
    bind_group: BindGroup,
    view: TextureView,
    texture_id: TextureId,
    waveform_buffer: Buffer,
}
unsafe impl Sync for WaveformPipeline {}

impl WaveformPipeline {
    fn new() -> Self {
        let texture_desc = TextureDescriptor {
            size: Extent3d {
                width: 1024 as u32,
                height: 1024 as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Bgra8Unorm,
            usage: TextureUsages::COPY_SRC
                | TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING,
            label: None,
            view_formats: &[TextureFormat::Bgra8Unorm],
        };

        let wgpu_render_state = wgpu_render_state();
        let device = &wgpu_render_state.device;

        let texture = device.create_texture(&texture_desc);
        let view = texture.create_view(&TextureViewDescriptor::default());

        let vertex_shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("preview vertex shader"),
            source: ShaderSource::Wgsl(include_str!("../shaders/vertex.wgsl").into()),
        });

        let fragment_shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("preview fragment shader"),
            source: ShaderSource::Wgsl(include_str!("../shaders/waveform.wgsl").into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("preview bind group layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(WAVEFORM_STORAGE_BUFFER_ARRAY_LEN as u64),
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("preview pipeline layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            cache: None,
            label: Some("preview pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &vertex_shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &fragment_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(TextureFormat::Bgra8Unorm.into())],
                compilation_options: Default::default(),
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            multiview: None,
        });

        let texture_id = wgpu_render_state.renderer.write().register_native_texture(
            &device,
            &view,
            wgpu::FilterMode::Nearest,
        );
        let contents = [0u8; WAVEFORM_STORAGE_BUFFER_ARRAY_LEN];
        let waveform_descriptor = util::BufferInitDescriptor {
            label: Some("animation uniform buffer"),
            contents: &contents,
            usage: BufferUsages::COPY_DST | BufferUsages::STORAGE,
        };
        let waveform = device.create_buffer_init(&waveform_descriptor);

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("animation bind group"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: waveform.as_entire_binding(),
            }],
        });

        Self {
            pipeline,
            bind_group,
            view,
            texture_id,
            waveform_buffer: waveform,
        }
    }

    pub fn run(&self, encoder: &mut CommandEncoder, waveform: &[u8]) {
        let queue = &wgpu_render_state().queue;
        if let Some(mut view) = queue.write_buffer_with(
            &self.waveform_buffer,
            0,
            NonZero::new(waveform.len() as u64).expect("Contents length is zero"),
        ) {
            view.copy_from_slice(waveform);
        }

        let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("Renderer Pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &self.view,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 1.0,
                    }),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.draw(0..3, 0..1);
    }

    pub fn texture_id(&self) -> TextureId {
        self.texture_id
    }
}
