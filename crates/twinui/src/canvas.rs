//! A GPU canvas the native UI embeds: the host gives Rust a native surface (an Android
//! `ANativeWindow`, an iOS `CAMetalLayer`), and every frame Rust draws a full-canvas fragment
//! shader into it with wgpu.
//!
//! All calls come from the platform's UI thread, one at a time; the mutex only makes the type
//! `Sync` for UniFFI.
//!
//! The wgpu instance, adapter and device are made once per process and shared by every
//! canvas; attaching makes only a surface and a pipeline.

use std::sync::{Arc, Mutex, PoisonError};

/// The uniform block the shader prelude declares as `twin`: resolution, time, padding, user.
const UNIFORM_BYTES: u64 = 32;

pub struct ShaderCanvas {
    label: &'static str,
    shader: &'static str,
    gpu: Mutex<Option<Gpu>>,
}

/// Everything tied to one attached native surface. Fields drop in order: the surface goes
/// before the native window it draws into.
struct Gpu {
    surface: wgpu::Surface<'static>,
    context: Arc<Context>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    started: Option<f64>,
    /// What the last frame drew with; None until the first frame, and after a resize.
    drawn: Option<[f32; 4]>,
    /// Set once a backend works; the surface is dropped first, then this.
    #[cfg(target_os = "android")]
    window: Option<crate::android::OwnedWindow>,
}

impl ShaderCanvas {
    /// `shader` is the full WGSL: the prelude and the screen's `fs_main`, checked by
    /// `screen!` at compile time.
    pub const fn new(label: &'static str, shader: &'static str) -> Self {
        Self { label, shader, gpu: Mutex::new(None) }
    }

    /// Takes ownership of an `ANativeWindow*` reference, even when attaching fails.
    pub fn attach_android(&self, window: u64, width: u32, height: u32) -> bool {
        #[cfg(target_os = "android")]
        {
            crate::android::init_logging();
            // SAFETY: the caller hands over a reference from ANativeWindow_fromSurface.
            let Some(window) = (unsafe { crate::android::OwnedWindow::adopt(window) }) else {
                return false;
            };
            let handle = raw_window_handle::AndroidNdkWindowHandle::new(window.as_ptr());
            let target = || wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(raw_window_handle::RawDisplayHandle::Android(
                    raw_window_handle::AndroidDisplayHandle::new(),
                )),
                raw_window_handle: raw_window_handle::RawWindowHandle::AndroidNdk(handle),
            };
            // Vulkan first; GLES where there's no usable Vulkan driver (older devices, some
            // emulators).
            let gpu = Context::surface(&[wgpu::Backends::VULKAN, wgpu::Backends::GL], target)
                .and_then(|(surface, context)| Gpu::new(self, surface, context, width, height))
                .map(|mut gpu| {
                    gpu.window = Some(window);
                    gpu
                });
            self.install(gpu)
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = (window, width, height);
            log::error!("{}: attach_android called off Android", self.label);
            false
        }
    }

    /// Draws into a `CAMetalLayer*` the caller keeps alive until [`detach`](Self::detach).
    pub fn attach_apple(&self, layer: u64, width: u32, height: u32) -> bool {
        #[cfg(target_vendor = "apple")]
        {
            let target = || wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer as *mut std::ffi::c_void);
            let gpu = Context::surface(&[wgpu::Backends::METAL], target)
                .and_then(|(surface, context)| Gpu::new(self, surface, context, width, height));
            self.install(gpu)
        }
        #[cfg(not(target_vendor = "apple"))]
        {
            let _ = (layer, width, height);
            log::error!("{}: attach_apple called off Apple platforms", self.label);
            false
        }
    }

    #[allow(dead_code)]
    fn install(&self, gpu: Result<Gpu, String>) -> bool {
        match gpu {
            Ok(gpu) => {
                log::info!("{}: attached ({}x{}, {:?})", self.label, gpu.config.width, gpu.config.height, gpu.config.format);
                *self.lock() = Some(gpu);
                true
            }
            Err(error) => {
                log::error!("{}: can't attach: {error}", self.label);
                false
            }
        }
    }

    pub fn resize(&self, width: u32, height: u32) {
        if let Some(gpu) = self.lock().as_mut() {
            gpu.config.width = width.max(1);
            gpu.config.height = height.max(1);
            gpu.surface.configure(&gpu.context.device, &gpu.config);
            gpu.drawn = None;
        }
    }

    /// Draws one frame. `time` is the host's frame clock in seconds; the shader sees the
    /// seconds since attaching, so f32 keeps its precision.
    /// Without `animate`, only when there's something new to show: the first frame, a new
    /// size, other uniforms. Returns whether the host should keep asking for frames.
    pub fn render(&self, time: f64, user: [f32; 4], animate: bool) -> bool {
        let mut lock = self.lock();
        let Some(gpu) = lock.as_mut() else { return false };
        if (animate || gpu.drawn != Some(user)) && gpu.render(time, user) {
            gpu.drawn = Some(user);
        }
        // A frame that couldn't be drawn (the surface was reconfigured) is retried next frame.
        animate || gpu.drawn != Some(user)
    }

    pub fn detach(&self) {
        if self.lock().take().is_some() {
            log::info!("{}: detached", self.label);
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Gpu>> {
        self.gpu.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The GPU every canvas in the process draws with.
struct Context {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

static CONTEXT: Mutex<Option<Arc<Context>>> = Mutex::new(None);

impl Context {
    /// A surface for `target`, and the shared context that can draw on it: the existing one
    /// when it supports the surface, otherwise a new one from the first of `backends` that
    /// works.
    #[allow(dead_code)]
    fn surface(
        backends: &[wgpu::Backends],
        target: impl Fn() -> wgpu::SurfaceTargetUnsafe,
    ) -> Result<(wgpu::Surface<'static>, Arc<Context>), String> {
        let mut shared = CONTEXT.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(context) = shared.as_ref() {
            // SAFETY: the host keeps the native surface alive until detach, which drops this.
            let surface = unsafe { context.instance.create_surface_unsafe(target()) }.map_err(|e| e.to_string())?;
            if context.adapter.is_surface_supported(&surface) {
                return Ok((surface, Arc::clone(context)));
            }
        }
        let mut errors = Vec::new();
        for &backend in backends {
            match Context::new(backend, target()) {
                Ok((surface, context)) => {
                    let context = Arc::new(context);
                    *shared = Some(Arc::clone(&context));
                    return Ok((surface, context));
                }
                Err(error) => {
                    log::warn!("twinui: {backend:?} unavailable: {error}");
                    errors.push(format!("{backend:?}: {error}"));
                }
            }
        }
        Err(errors.join("; "))
    }

    fn new(backends: wgpu::Backends, target: wgpu::SurfaceTargetUnsafe) -> Result<(wgpu::Surface<'static>, Context), String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        // SAFETY: the host keeps the native surface alive until detach, which drops this.
        let surface = unsafe { instance.create_surface_unsafe(target) }.map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        log::info!("twinui: adapter {:?}", adapter.get_info());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("twinui"),
            // What GLES 3.0 devices can do, so the fallback works too.
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        Ok((surface, Context { instance, adapter, device, queue }))
    }
}

impl Gpu {
    #[allow(dead_code)]
    fn new(
        canvas: &ShaderCanvas,
        surface: wgpu::Surface<'static>,
        context: Arc<Context>,
        width: u32,
        height: u32,
    ) -> Result<Gpu, String> {
        let Context { adapter, device, .. } = &*context;
        let caps = surface.get_capabilities(adapter);
        // Not sRGB: the shader's colors go to the screen as written.
        let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).or(caps.formats.first().copied()).ok_or("the surface supports no formats")?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes.first().copied().unwrap_or(wgpu::CompositeAlphaMode::Auto),
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(device, &config);

        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(canvas.label),
            source: wgpu::ShaderSource::Wgsl(canvas.shader.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(canvas.label),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES),
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(canvas.label),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(canvas.label),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(canvas.label),
            size: UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(canvas.label),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
        });

        Ok(Gpu {
            surface,
            context,
            config,
            pipeline,
            uniforms,
            bind_group,
            started: None,
            drawn: None,
            #[cfg(target_os = "android")]
            window: None,
        })
    }

    /// Whether a frame was presented (not when the surface had to be reconfigured first).
    fn render(&mut self, time: f64, user: [f32; 4]) -> bool {
        let started = *self.started.get_or_insert(time);
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.context.device, &self.config);
                return false;
            }
            _ => return false,
        };
        let values = [
            self.config.width as f32,
            self.config.height as f32,
            (time - started) as f32,
            0.0,
            user[0],
            user[1],
            user[2],
            user[3],
        ];
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.context.queue.write_buffer(&self.uniforms, 0, &bytes);

        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self.context.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.context.queue.submit([encoder.finish()]);
        self.context.queue.present(frame);
        true
    }
}
