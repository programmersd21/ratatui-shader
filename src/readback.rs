use crate::error::ShaderError;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

// where a staging slot is in its life. the map callback only ever writes
// this, the render loop reads it and owns the buffer itself, so the two
// never fight over the same thing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlotState {
    Idle,
    Pending,
    Ready,
    Failed,
}

#[derive(Clone)]
struct SharedState(Arc<AtomicU8>);

impl SharedState {
    fn new() -> Self {
        Self(Arc::new(AtomicU8::new(SlotState::Idle as u8)))
    }

    fn get(&self) -> SlotState {
        match self.0.load(Ordering::Acquire) {
            x if x == SlotState::Pending as u8 => SlotState::Pending,
            x if x == SlotState::Ready as u8 => SlotState::Ready,
            x if x == SlotState::Failed as u8 => SlotState::Failed,
            _ => SlotState::Idle,
        }
    }

    fn begin(&self) {
        self.0.store(SlotState::Pending as u8, Ordering::Release);
    }

    fn complete(&self, ok: bool) {
        let next = if ok {
            SlotState::Ready
        } else {
            SlotState::Failed
        };
        self.0.store(next as u8, Ordering::Release);
    }

    fn reset(&self) {
        self.0.store(SlotState::Idle as u8, Ordering::Release);
    }
}

struct Slot {
    buf: wgpu::Buffer,
    // the flag is shared with the callback so the cpu knows when the gpu is done
    // being dramatic and the bytes are finally safe to look at
    state: SharedState,
}

// vulkan/dx12 throw a fit if copy_texture_to_buffer rows arent padded to 256 bytes
// so we pay the alignment tax and trim it back later like a responsible citizen
// done in u64 so an absurd width near u32::MAX fails instead of silently truncating, nobody
// has a terminal that wide but the arithmetic should still not lie about it
fn row_stride(width: u32) -> Option<u32> {
    if width == 0 {
        return None;
    }
    let bytes = u64::from(width).checked_mul(4)?;
    let stride = bytes.next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
    u32::try_from(stride).ok()
}

fn buffer_size(width: u32, height: u32) -> Option<u64> {
    if height == 0 {
        return None;
    }
    u64::from(row_stride(width)?).checked_mul(u64::from(height))
}

fn fits_limits(width: u32, height: u32, size: u64, limits: &wgpu::Limits) -> bool {
    width > 0
        && height > 0
        && width <= limits.max_texture_dimension_2d
        && height <= limits.max_texture_dimension_2d
        && size > 0
        && size <= limits.max_buffer_size
}

// using two staging buffers so i can read last frame while the gpu draws this one
// turns out asking the gpu nicely to wait is a great way to make 60fps into 6fps
pub(crate) struct ReadbackRing {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    tex: wgpu::Texture,
    pub view: wgpu::TextureView,
    slots: [Slot; 2],
    cursor: usize,
}

impl ReadbackRing {
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Result<Self, ShaderError> {
        // check the shape before asking wgpu for anything, creating a texture
        // the device cant afford is how you get a validation error in the terminal
        let stride = row_stride(width).ok_or(ShaderError::Dimensions(width, height))?;
        let buf_size = buffer_size(width, height).ok_or(ShaderError::Dimensions(width, height))?;
        if !fits_limits(width, height, buf_size, &device.limits()) {
            return Err(ShaderError::Dimensions(width, height));
        }

        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });

        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let slots = [
            Self::make_slot(device, buf_size),
            Self::make_slot(device, buf_size),
        ];

        Ok(Self {
            width,
            height,
            stride,
            tex,
            view,
            slots,
            cursor: 0,
        })
    }

    fn make_slot(device: &wgpu::Device, size: u64) -> Slot {
        Slot {
            buf: device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }),
            state: SharedState::new(),
        }
    }

    pub fn encode_copy(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let slot = &mut self.slots[self.cursor];
        // a failed map used to wedge this slot forever (pending=true, ready never set).
        // unmap clears the mapped state wgpu keeps on its side too, so the slot is reusable.
        // wgpu says unmap on an unmapped buffer is a no-op, lost nothing by being sure here
        if slot.state.get() == SlotState::Failed {
            slot.buf.unmap();
            slot.state.reset();
        }
        // if the gpu is still chewing on this slot, just skip copying this frame instead of stalling
        // a dropped frame is fine, a frozen terminal is not
        if slot.state.get() != SlotState::Idle {
            return;
        }

        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &slot.buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn request_map(&mut self) {
        let slot = &mut self.slots[self.cursor];
        if slot.state.get() != SlotState::Idle {
            return;
        }

        // mark pending BEFORE map_async because the callback can fire synchronously
        // (already-mapped buffers fail right away) and i do not want it stomped back
        slot.state.begin();
        let state = slot.state.clone();

        slot.buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |res| {
                state.complete(res.is_ok());
            });

        // flip to the other buffer so the next frame can draw while this one gets read
        self.cursor ^= 1;
    }

    pub fn read_prev<F>(&mut self, device: &wgpu::Device, mut f: F)
    where
        F: FnMut(&[u8], u32),
    {
        let _ = device.poll(wgpu::PollType::Poll);

        let slot = &mut self.slots[self.cursor];
        match slot.state.get() {
            SlotState::Ready => {
                {
                    // if the range somehow isnt there anymore, just skip the frame
                    // instead of panicking mid-draw, the next frame gets another shot
                    if let Ok(view) = slot.buf.slice(..).get_mapped_range() {
                        f(&view, self.stride);
                    }
                    // wgpu 31 panics on unmap if the mapped range view is still alive, so drop it here
                }
                slot.buf.unmap();
                slot.state.reset();
            }
            // same recovery as encode_copy, in case the read side reaches it first
            SlotState::Failed => {
                slot.buf.unmap();
                slot.state.reset();
            }
            SlotState::Idle | SlotState::Pending => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_stride_pads_to_256() {
        assert_eq!(row_stride(1), Some(256));
        assert_eq!(row_stride(64), Some(256));
        assert_eq!(row_stride(65), Some(512));
        assert_eq!(row_stride(0), None);
    }

    #[test]
    fn dimension_math_does_not_wrap() {
        assert_eq!(buffer_size(u32::MAX, u32::MAX), None);
        assert_eq!(buffer_size(80, 0), None);
        assert_eq!(buffer_size(0, 24), None);
        assert_eq!(buffer_size(65, 2), Some(1024));
    }

    #[test]
    fn oversized_dimensions_fail_the_limit_check() {
        let limits = wgpu::Limits::downlevel_defaults();
        // downlevel caps 2d textures at 2048, which is still plenty of terminal
        assert!(fits_limits(2048, 2048, 1024, &limits));
        assert!(!fits_limits(2049, 10, 1024, &limits));
        assert!(!fits_limits(10, 2049, 1024, &limits));
        assert!(!fits_limits(0, 10, 1024, &limits));
        assert!(!fits_limits(10, 10, 0, &limits));
        assert!(!fits_limits(10, 10, limits.max_buffer_size + 1, &limits));
    }

    #[test]
    fn failed_map_state_recovers_for_reuse() {
        let state = SharedState::new();
        assert_eq!(state.get(), SlotState::Idle);

        state.begin();
        assert_eq!(state.get(), SlotState::Pending);

        // the old code only ever set ready on Ok, so Err wedged the slot forever
        state.complete(false);
        assert_eq!(state.get(), SlotState::Failed);

        state.reset();
        assert_eq!(state.get(), SlotState::Idle);

        // and the same slot can go round again after a failure
        state.begin();
        state.complete(true);
        assert_eq!(state.get(), SlotState::Ready);
        state.reset();
        assert_eq!(state.get(), SlotState::Idle);
    }
}
