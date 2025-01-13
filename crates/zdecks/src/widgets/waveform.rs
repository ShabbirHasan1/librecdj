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
};

const WAVEFORM_UNIFORM_BUFFER_LEN: usize = 3 * 4 * 1024;

pub struct WaveformWidget {
    pipeline: WaveformPipeline,
    waveform_data: [u8; WAVEFORM_UNIFORM_BUFFER_LEN],
}

impl WaveformWidget {
    pub fn new() -> Self {
        Self {
            pipeline: WaveformPipeline::new(),
            waveform_data: [0; WAVEFORM_UNIFORM_BUFFER_LEN],
        }
    }
    pub fn set_buffer(&mut self, waveform: &Waveform) {
        for (i, [low, mid, high]) in waveform.bands.iter().enumerate() {
            self.waveform_data[i * 12 + 0..i * 12 + 4].copy_from_slice(&low.to_be_bytes());
            self.waveform_data[i * 12 + 4..i * 12 + 8].copy_from_slice(&mid.to_be_bytes());
            self.waveform_data[i * 12 + 8..i * 12 + 12].copy_from_slice(&high.to_be_bytes());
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
        self.pipeline.run(&mut encoder, &self.waveform_data);
        RendererCallback::add(encoder.finish());
        ui.add(Image::new(SizedTexture::new(
            self.pipeline.texture_id,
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
    uniform: Buffer,
}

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
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(WAVEFORM_UNIFORM_BUFFER_LEN as u64),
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
        let contents = [0u8; WAVEFORM_UNIFORM_BUFFER_LEN];
        let uniform = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("animation uniform buffer"),
            contents: &contents,
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("animation bind group"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });

        Self {
            pipeline,
            bind_group,
            view,
            texture_id,
            uniform,
        }
    }

    pub fn run(
        &self,
        encoder: &mut CommandEncoder,
        waveform_data: &[u8; WAVEFORM_UNIFORM_BUFFER_LEN],
    ) {
        let queue = &wgpu_render_state().queue;
        if let Some(mut view) = queue.write_buffer_with(
            &self.uniform,
            0,
            NonZero::new(waveform_data.len() as u64).expect("Contents length is zero"),
        ) {
            view.copy_from_slice(waveform_data);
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
