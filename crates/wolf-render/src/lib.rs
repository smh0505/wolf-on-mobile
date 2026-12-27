//! `wgpu` renderer: tilemaps, character sprites, pictures, windows and screen effects.
//!
//! Platform-agnostic: hosts hand in a window as anything that converts to
//! [`wgpu::SurfaceTarget`] plus a display handle; this crate never names winit or Android types.

use std::fmt;

/// Color the screen is cleared to before anything is drawn. Shared by every host so desktop and
/// Android show the same picture (milestone M0 exit check).
pub const CLEAR_COLOR: wgpu::Color = wgpu::Color {
    r: 0.05,
    g: 0.20,
    b: 0.35,
    a: 1.0,
};

/// Errors from setting up or using the GPU.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    /// The OS window could not be turned into a GPU surface.
    #[error("failed to create surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    /// No GPU adapter can present to the surface.
    #[error("no compatible GPU adapter: {0}")]
    RequestAdapter(#[from] wgpu::RequestAdapterError),
    /// The adapter refused to create a device.
    #[error("failed to create GPU device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    /// The adapter cannot present to the surface at all.
    #[error("surface is not supported by the GPU adapter")]
    UnsupportedSurface,
}

/// Owns the GPU device and, while the host has a window, its presentation surface.
///
/// The device outlives the surface: Android destroys the native window whenever the app goes to
/// the background, so hosts call [`Renderer::detach_surface`] and later
/// [`Renderer::attach_surface`] without recreating GPU resources.
pub struct Renderer {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: Option<AttachedSurface>,
}

struct AttachedSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

impl fmt::Debug for Renderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Renderer")
            .field("adapter", &self.adapter.get_info().name)
            .field("backend", &self.adapter.get_info().backend)
            .field(
                "surface",
                &self
                    .surface
                    .as_ref()
                    .map(|s| (s.config.width, s.config.height)),
            )
            .finish()
    }
}

impl Renderer {
    /// Creates the GPU device for `target` and attaches it as the first surface.
    ///
    /// `display` is the platform display handle (winit's `OwnedDisplayHandle` on desktop). Blocks
    /// until the adapter and device are ready.
    pub fn new(
        display: Box<dyn wgpu::wgt::WgpuHasDisplayHandle>,
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_with_display_handle_from_env(display),
        );
        let surface = instance.create_surface(target)?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            // Limit bucketing is an anti-fingerprinting measure for browsers; irrelevant here.
            apply_limit_buckets: false,
        }))?;
        let info = adapter.get_info();
        log::info!("GPU adapter: {} ({:?})", info.name, info.backend);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("wolf"),
                // Downlevel limits so GLES-only Android devices work.
                required_limits:
                    wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            }))?;

        let mut renderer = Self {
            instance,
            adapter,
            device,
            queue,
            surface: None,
        };
        renderer.configure(surface, width, height)?;
        Ok(renderer)
    }

    /// Attaches a new window surface, e.g. after Android recreated the native window.
    pub fn attach_surface(
        &mut self,
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<(), RenderError> {
        let surface = self.instance.create_surface(target)?;
        self.configure(surface, width, height)
    }

    /// Drops the surface. Must be called before the platform destroys the window.
    pub fn detach_surface(&mut self) {
        self.surface = None;
    }

    /// Whether a surface is attached and frames can be presented.
    pub fn has_surface(&self) -> bool {
        self.surface.is_some()
    }

    /// Resizes the surface to the window's new size in physical pixels.
    pub fn resize(&mut self, width: u32, height: u32) {
        if let Some(attached) = &mut self.surface {
            if width == 0 || height == 0 {
                return; // minimized; keep the old configuration until a real size arrives
            }
            attached.config.width = width;
            attached.config.height = height;
            attached.surface.configure(&self.device, &attached.config);
        }
    }

    /// Draws one frame. For now this only clears the screen to [`CLEAR_COLOR`].
    ///
    /// Frames that cannot be acquired (window occluded, surface outdated) are skipped; an
    /// outdated surface is reconfigured for the next frame.
    pub fn render(&mut self) {
        let Some(attached) = &self.surface else {
            return;
        };
        let frame = match attached.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                attached.surface.configure(&self.device, &attached.config);
                frame
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                attached.surface.configure(&self.device, &attached.config);
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => return,
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }

    fn configure(
        &mut self,
        surface: wgpu::Surface<'static>,
        width: u32,
        height: u32,
    ) -> Result<(), RenderError> {
        let mut config = surface
            .get_default_config(&self.adapter, width.max(1), height.max(1))
            .ok_or(RenderError::UnsupportedSurface)?;
        // We only render into the swapchain. This equals wgpu's current default; it is set
        // explicitly so a changed default cannot add usages (e.g. storage) that sRGB swapchain
        // formats do not support.
        config.usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        // Fifo (vsync) is the only mode every platform must support.
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&self.device, &config);
        log::info!(
            "surface configured: {}x{} {:?}",
            config.width,
            config.height,
            config.format
        );
        self.surface = Some(AttachedSurface { surface, config });
        Ok(())
    }
}
