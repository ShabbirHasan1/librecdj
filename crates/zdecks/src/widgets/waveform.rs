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

const WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN: usize = 4 * 4 * 1024;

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
    low: [u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
    mid: [u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
    high: [u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
}

impl WaveformWidget {
    pub fn new(waveform_pipeline: &'static WaveformPipeline) -> Self {
        Self {
            waveform_pipeline,
            low: [0; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
            mid: [0; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
            high: [0; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
        }
    }
    pub fn set_buffer(&mut self, waveform: &Waveform) {
        println!("{:?}", &waveform.bands[0..1024]);
        for (i, [low, mid, high]) in waveform.bands.iter().enumerate().take(1024) {
            self.low[i * 16 + 0..i * 16 + 4].copy_from_slice(&low.to_le_bytes());
            self.mid[i * 16 + 0..i * 16 + 4].copy_from_slice(&mid.to_le_bytes());
            self.high[i * 16 + 0..i * 16 + 4].copy_from_slice(&high.to_le_bytes());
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
        self.waveform_pipeline
            .run(&mut encoder, &self.low, &self.mid, &self.high);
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
    low: Buffer,
    mid: Buffer,
    high: Buffer,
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
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN as u64),
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN as u64),
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN as u64),
                    },
                    count: None,
                },
            ],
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
                entry_point: "vs_main",
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &fragment_shader,
                entry_point: "fs_main",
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
        let contents = [0u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN];
        let low_descriptor = util::BufferInitDescriptor {
            label: Some("animation uniform buffer"),
            contents: &contents,
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
        };
        let contents = [0u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN];
        let mid_descriptor = util::BufferInitDescriptor {
            label: Some("animation uniform buffer"),
            contents: &contents,
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
        };
        let contents = [0u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN];
        let high_descriptor = util::BufferInitDescriptor {
            label: Some("animation uniform buffer"),
            contents: &contents,
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
        };
        let low = device.create_buffer_init(&low_descriptor);
        let mid = device.create_buffer_init(&mid_descriptor);
        let high = device.create_buffer_init(&high_descriptor);

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("animation bind group"),
            layout: &bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: low.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: mid.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: high.as_entire_binding(),
                },
            ],
        });

        Self {
            pipeline,
            bind_group,
            view,
            texture_id,
            low,
            mid,
            high,
        }
    }

    pub fn run(
        &self,
        encoder: &mut CommandEncoder,
        low: &[u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
        mid: &[u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
        high: &[u8; WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN],
    ) {
        let queue = &wgpu_render_state().queue;
        if let Some(mut view) = queue.write_buffer_with(
            &self.low,
            0,
            NonZero::new(WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN as u64)
                .expect("Contents length is zero"),
        ) {
            view.copy_from_slice(low);
        }
        if let Some(mut view) = queue.write_buffer_with(
            &self.mid,
            0,
            NonZero::new(WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN as u64)
                .expect("Contents length is zero"),
        ) {
            view.copy_from_slice(mid);
        }
        if let Some(mut view) = queue.write_buffer_with(
            &self.high,
            0,
            NonZero::new(WAVEFORM_UNIFORM_BUFFER_ARRAY_LEN as u64)
                .expect("Contents length is zero"),
        ) {
            view.copy_from_slice(high);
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
