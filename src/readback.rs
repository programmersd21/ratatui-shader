use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

struct Slot {
    buf: wgpu::Buffer,
    ready: Arc<AtomicBool>,
    pending: bool,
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
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        // vulkan/dx12 throw a fit if copy_texture_to_buffer rows arent padded to 256 bytes
        // so we pay the alignment tax and trim it back later like a responsible citizen
        let stride = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buf_size = u64::from(stride * height);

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

        Self {
            width,
            height,
            stride,
            tex,
            view,
            slots,
            cursor: 0,
        }
    }

    fn make_slot(device: &wgpu::Device, size: u64) -> Slot {
        Slot {
            buf: device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }),
            // the flag is shared with the callback so the cpu knows when the gpu is done
            // being dramatic and the bytes are finally safe to look at
            ready: Arc::new(AtomicBool::new(false)),
            pending: false,
        }
    }

    pub fn encode_copy(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let slot = &self.slots[self.cursor];
        // if the gpu is still chewing on this slot, just skip copying this frame instead of stalling
        // a dropped frame is fine, a frozen terminal is not
        if slot.pending {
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
        if slot.pending {
            return;
        }

        slot.pending = true;
        slot.ready.store(false, Ordering::Release);
        let ready = Arc::clone(&slot.ready);

        slot.buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |res| {
                if res.is_ok() {
                    ready.store(true, Ordering::Release);
                }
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
        if !slot.pending || !slot.ready.load(Ordering::Acquire) {
            return;
        }

        {
            let view = slot
                .buf
                .slice(..)
                .get_mapped_range()
                .expect("slot was signalled ready, so the map should exist");
            f(&view, self.stride);
            // wgpu 31 panics on unmap if the mapped range view is still alive, so drop it here
        }

        slot.buf.unmap();
        slot.pending = false;
        slot.ready.store(false, Ordering::Release);
    }
}
