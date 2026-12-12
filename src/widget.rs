use crate::error::ShaderError;
use crate::gpu::Gpu;
use crate::readback::ReadbackRing;
use crate::uniforms::Uniforms;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Color;
use ratatui_core::widgets::StatefulWidget;

pub struct ShaderState {
    gpu: Gpu,
    uniforms: Uniforms,
    ring: Option<ReadbackRing>,
}

impl ShaderState {
    pub fn new(wgsl: &str) -> Result<Self, ShaderError> {
        Ok(Self {
            gpu: Gpu::new(wgsl)?,
            uniforms: Uniforms::default(),
            ring: None,
        })
    }

    pub fn update(&mut self, time: f32, dt: f32) {
        self.uniforms.time = time;
        self.uniforms.dt = dt;
    }

    pub fn set_mouse(&mut self, mouse: [f32; 4]) {
        self.uniforms.mouse = mouse;
    }

    pub fn reload(&mut self, wgsl: &str) -> Result<(), ShaderError> {
        self.gpu.reload(wgsl)
    }

    fn step(&mut self, cols: u16, rows: u16, buf: &mut Buffer, area: Rect) {
        let w = u32::from(cols);
        // doubling height because each terminal cell packs two vertical pixels via ▀
        // the terminal gets twice the pixels for free, which feels like cheating but isn't
        let h = u32::from(rows) * 2;

        // resizing the ring throws away in-flight frames, so only do it when the shape actually changed
        let needs_resize = match &self.ring {
            Some(r) => r.width != w || r.height != h,
            None => true,
        };
        if needs_resize {
            self.ring = Some(ReadbackRing::new(&self.gpu.device, w, h));
        }

        let Some(ring) = &mut self.ring else {
            return;
        };

        self.uniforms.res = [w as f32, h as f32];
        self.gpu
            .queue
            .write_buffer(&self.gpu.uniform_buf, 0, bytemuck::bytes_of(&self.uniforms));

        let mut enc = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &ring.view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.gpu.pipeline);
            pass.set_bind_group(0, &self.gpu.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        ring.encode_copy(&mut enc);
        self.gpu.queue.submit(Some(enc.finish()));
        ring.request_map();

        ring.read_prev(&self.gpu.device, |data, stride| {
            blit_half_blocks(data, stride as usize, area, buf);
        });
    }
}

fn blit_half_blocks(data: &[u8], stride: usize, area: Rect, buf: &mut Buffer) {
    for y in 0..area.height {
        let top_row = (y as usize * 2) * stride;
        let bot_row = (y as usize * 2 + 1) * stride;

        for x in 0..area.width {
            let px = x as usize * 4;
            let t = top_row + px;
            let b = bot_row + px;

            // safety net in case a resize raced with a mapped buffer slice
            // slicing past the end is a great way to make the terminal cry
            if b + 2 >= data.len() {
                return;
            }

            let fg = Color::Rgb(data[t], data[t + 1], data[t + 2]);
            let bg = Color::Rgb(data[b], data[b + 1], data[b + 2]);

            let cell = &mut buf[(area.x + x, area.y + y)];
            cell.set_symbol("▀");
            cell.set_fg(fg);
            cell.set_bg(bg);
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ShaderCanvas;

impl ShaderCanvas {
    pub fn new() -> Self {
        Self
    }
}

impl StatefulWidget for ShaderCanvas {
    type State = ShaderState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        // terminals fire 0x0 frames during split-pane transitions, ignore them
        // asking the gpu for a 0x0 texture is just mean
        if area.width == 0 || area.height == 0 {
            return;
        }
        state.step(area.width, area.height, buf, area);
    }
}
