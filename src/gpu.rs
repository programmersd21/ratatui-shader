use crate::error::ShaderError;
use crate::uniforms::Uniforms;
use wgpu::util::DeviceExt;

const PRELUDE: &str = include_str!("prelude.wgsl");

pub(crate) struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub pipeline: wgpu::RenderPipeline,
    pub uniform_buf: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
    bind_layout: wgpu::BindGroupLayout,
}

impl Gpu {
    pub fn new(wgsl: &str) -> Result<Self, ShaderError> {
        let instance = wgpu::Instance::default();

        // blocking here once on startup is fine since we only init the gpu once
        let adapter = Self::request_adapter(&instance).ok_or(ShaderError::NoAdapter)?;

        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults(),
                default_queue: wgpu::QueueDescriptor::default(),
                experimental_features: wgpu::ExperimentalFeatures::default(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            }))?;

        let uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&Uniforms::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bind_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buf.as_entire_binding(),
            }],
        });

        let pipeline = Self::build_pipeline(&device, &bind_layout, wgsl)?;

        Ok(Self {
            device,
            queue,
            pipeline,
            uniform_buf,
            bind_group,
            bind_layout,
        })
    }

    fn request_adapter(instance: &wgpu::Instance) -> Option<wgpu::Adapter> {
        let opts = |force_fallback_adapter: bool| wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter,
            apply_limit_buckets: false,
        };
        if let Ok(adapter) = pollster::block_on(instance.request_adapter(&opts(false))) {
            return Some(adapter);
        }
        // a headless box with no real gpu at all still deserves llvmpipe instead of a hard error
        pollster::block_on(instance.request_adapter(&opts(true))).ok()
    }

    // lets you hot-reload broken shaders without tearing down the whole gpu context
    pub fn reload(&mut self, wgsl: &str) -> Result<(), ShaderError> {
        self.pipeline = Self::build_pipeline(&self.device, &self.bind_layout, wgsl)?;
        Ok(())
    }

    fn build_pipeline(
        device: &wgpu::Device,
        bind_layout: &wgpu::BindGroupLayout,
        user_wgsl: &str,
    ) -> Result<wgpu::RenderPipeline, ShaderError> {
        let src = format!("{PRELUDE}\n{user_wgsl}");

        // catching validation errors here so bad wgsl returns Err instead of panicking the thread
        // wgpu 31 hands back a guard that you have to pop yourself, like a very polite bouncer.
        // the scope wraps pipeline creation too, not just the module, because an incompatible
        // pipeline (missing entry point and friends) fails there and used to sail right past
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(src.into()),
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(bind_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_entry"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        if let Some(err) = pollster::block_on(scope.pop()) {
            // the scope error just points at get_compilation_info, which is useless on its own.
            // ask the module what actually broke so the message has a line number in it
            let info = pollster::block_on(module.get_compilation_info());
            let detail = format_compilation_info(&info).unwrap_or_else(|| err.to_string());
            return Err(ShaderError::Wgsl(detail));
        }

        Ok(pipeline)
    }
}

// error lines come back counted from the top of prelude+user glued together,
// so subtract the prelude back off or every error looks 30ish lines too far down
fn format_compilation_info(info: &wgpu::CompilationInfo) -> Option<String> {
    let user_offset = PRELUDE.matches('\n').count() as u32 + 1;
    let mut lines = Vec::new();
    for msg in &info.messages {
        if msg.message_type != wgpu::CompilationMessageType::Error {
            continue;
        }
        match msg.location {
            Some(loc) if loc.line_number > user_offset => {
                lines.push(format!(
                    "{} (your shader line {})",
                    msg.message,
                    loc.line_number - user_offset
                ));
            }
            Some(loc) => lines.push(format!(
                "{} (prelude line {})",
                msg.message, loc.line_number
            )),
            None => lines.push(msg.message.clone()),
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compilation_errors_are_formatted_with_user_line_numbers() {
        let info = wgpu::CompilationInfo {
            messages: vec![
                wgpu::CompilationMessage {
                    message: "expected ';', found '}'".into(),
                    message_type: wgpu::CompilationMessageType::Error,
                    location: Some(wgpu::SourceLocation {
                        line_number: PRELUDE.matches('\n').count() as u32 + 3,
                        line_position: 1,
                        offset: 0,
                        length: 1,
                    }),
                },
                wgpu::CompilationMessage {
                    message: "a warning nobody asked for".into(),
                    message_type: wgpu::CompilationMessageType::Warning,
                    location: None,
                },
            ],
        };

        let formatted = format_compilation_info(&info).expect("one error in there");
        assert!(formatted.contains("expected ';', found '}'"), "{formatted}");
        assert!(formatted.contains("your shader line 2"), "{formatted}");
        assert!(!formatted.contains("a warning"), "{formatted}");
        // nothing broken means the caller falls back to the raw wgpu error
        assert_eq!(
            format_compilation_info(&wgpu::CompilationInfo::default()),
            None
        );
    }
}
