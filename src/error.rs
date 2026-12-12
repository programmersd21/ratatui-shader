use thiserror::Error;

// keeping all setup errors in one enum so i dont have to unwrap everywhere
#[derive(Debug, Error)]
pub enum ShaderError {
    // usually means headless server or ssh without mesa, not much i can do here
    #[error("couldnt find a gpu adapter, are you running this on a toaster?")]
    NoAdapter,

    // wgpu found a card but requesting the device failed for whatever driver reason
    #[error("gpu device request failed: {0}")]
    Device(#[from] wgpu::RequestDeviceError),

    // just passing naga's error string through so i can see which line of wgsl i messed up
    #[error("wgsl failed to compile:\n{0}")]
    Wgsl(String),

    // terminals sometimes send 0x0 areas on startup or weird splits, easier to catch it here
    #[error("cant render into a {0}x{1} area")]
    Dimensions(u32, u32),
}
