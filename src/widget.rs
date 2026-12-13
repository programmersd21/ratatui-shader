use crate::error::ShaderError;
use crate::gpu::Gpu;
use crate::readback::ReadbackRing;
use crate::uniforms::Uniforms;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Color;
use ratatui_core::widgets::StatefulWidget;

/// owns the wgpu device, pipeline and readback ring. one per canvas you render.
pub struct ShaderState {
    gpu: Gpu,
    uniforms: Uniforms,
    ring: Option<ReadbackRing>,
}

impl ShaderState {
    /// grabs a gpu adapter (software fallback included) and compiles `wgsl`.
    /// bad shader source comes back as [`ShaderError::Wgsl`] with line numbers
    /// counted in your shader, not in the injected prelude.
    pub fn new(wgsl: &str) -> Result<Self, ShaderError> {
        Ok(Self {
            gpu: Gpu::new(wgsl)?,
            uniforms: Uniforms::default(),
            ring: None,
        })
    }

    /// sets `u.time` and `u.dt` for the next render. both plain seconds in the examples.
    pub fn update(&mut self, time: f32, dt: f32) {
        self.uniforms.time = time;
        self.uniforms.dt = dt;
    }

    /// copies four floats straight into `u.mouse`. the crate has no opinion on
    /// what they mean, track mouse events yourself if you want them used
    pub fn set_mouse(&mut self, mouse: [f32; 4]) {
        self.uniforms.mouse = mouse;
    }

    /// hot-swaps the shader. on error the old pipeline keeps running untouched,
    /// so a typo mid-edit does not blank your terminal
    pub fn reload(&mut self, wgsl: &str) -> Result<(), ShaderError> {
        self.gpu.reload(wgsl)
    }

    fn step(&mut self, cols: u16, rows: u16, buf: &mut Buffer, area: Rect) {
        let w = u32::from(cols);
        // doubling height because each terminal cell packs two vertical pixels via ▀
        // the terminal gets twice the pixels for free, which feels like cheating but isn't
        let Some(h) = u32::from(rows).checked_mul(2) else {
            return;
        };

        // resizing the ring throws away in-flight frames, so only do it when the shape actually changed.
        // if the new shape is 0 or bigger than the device allows, drop the old ring and skip the
        // frame instead of handing wgpu a texture it is going to choke on (render() cannot return Err)
        let needs_resize = match &self.ring {
            Some(r) => r.width != w || r.height != h,
            None => true,
        };
        if needs_resize {
            match ReadbackRing::new(&self.gpu.device, w, h) {
                Ok(ring) => self.ring = Some(ring),
                Err(_) => {
                    self.ring = None;
                    return;
                }
            }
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
    if area.width == 0 || area.height == 0 {
        return;
    }

    // work out up front whether this frame actually has enough bytes for the area.
    // the old per-cell check bailed halfway through and left a half-old half-new
    // frame on screen, which looked great and was entirely the wrong kind of art
    let last_row = (u64::from(area.height) * 2 - 1) as usize;
    let needed = last_row
        .checked_mul(stride)
        .and_then(|row| row.checked_add((u64::from(area.width) - 1) as usize * 4))
        .and_then(|off| off.checked_add(3));
    match needed {
        Some(n) if n <= data.len() => {}
        _ => return,
    }

    for y in 0..area.height {
        let top_row = (y as usize * 2) * stride;
        let bot_row = (y as usize * 2 + 1) * stride;

        for x in 0..area.width {
            let px = x as usize * 4;
            let t = top_row + px;
            let b = bot_row + px;

            let fg = Color::Rgb(data[t], data[t + 1], data[t + 2]);
            let bg = Color::Rgb(data[b], data[b + 1], data[b + 2]);

            let cell = &mut buf[(area.x + x, area.y + y)];
            cell.set_symbol("▀");
            cell.set_fg(fg);
            cell.set_bg(bg);
        }
    }
}

/// stateless widget, all the state lives in [`ShaderState`]. render it with
/// `frame.render_stateful_widget(ShaderCanvas::new(), area, &mut shader)`.
/// the frame it draws is one frame behind (double-buffered readback), and
/// zero-sized or absurdly large areas are skipped instead of erroring.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blits_top_pixel_as_fg_and_bottom_as_bg() {
        // 2x2 cells = 2 wide, 4 pixel rows, stride 8 (no padding here, padding is below)
        let mut data = vec![0u8; 8 * 4];
        data[0..4].copy_from_slice(&[255, 0, 0, 255]); // top-left red
        data[8..12].copy_from_slice(&[0, 0, 255, 255]); // bottom-left blue
        data[4..8].copy_from_slice(&[0, 255, 0, 255]); // top-right green
        data[12..16].copy_from_slice(&[255, 255, 255, 255]); // bottom-right white

        let area = Rect::new(0, 0, 2, 2);
        let mut buf = Buffer::empty(area);
        blit_half_blocks(&data, 8, area, &mut buf);

        assert_eq!(buf[(0, 0)].symbol(), "▀");
        assert_eq!(buf[(0, 0)].fg, Color::Rgb(255, 0, 0));
        assert_eq!(buf[(0, 0)].bg, Color::Rgb(0, 0, 255));
        assert_eq!(buf[(1, 0)].fg, Color::Rgb(0, 255, 0));
        assert_eq!(buf[(1, 0)].bg, Color::Rgb(255, 255, 255));
    }

    #[test]
    fn blit_ignores_row_padding() {
        // real readback pads every row to 256 bytes, the padding garbage must not leak in
        let stride = 256;
        let mut data = vec![0xEEu8; stride * 2];
        data[0..4].copy_from_slice(&[10, 20, 30, 255]);
        data[stride..stride + 4].copy_from_slice(&[40, 50, 60, 255]);

        let area = Rect::new(0, 0, 1, 1);
        let mut buf = Buffer::empty(area);
        blit_half_blocks(&data, stride, area, &mut buf);

        assert_eq!(buf[(0, 0)].fg, Color::Rgb(10, 20, 30));
        assert_eq!(buf[(0, 0)].bg, Color::Rgb(40, 50, 60));
    }

    #[test]
    fn blit_with_short_data_leaves_cells_untouched() {
        // e.g. a resize raced the mapped frame. nothing should half-draw.
        let area = Rect::new(0, 0, 2, 2);
        let mut buf = Buffer::empty(area);
        blit_half_blocks(&[255, 0, 0, 255], 8, area, &mut buf);

        for x in 0..2 {
            for y in 0..2 {
                assert_eq!(buf[(x, y)].symbol(), " ");
            }
        }
    }
}
