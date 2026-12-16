use crate::{
    Client,
    ui::{Adapter, Choice, Panel, PanelRenderer, Ui, Viewport},
};
use bellwake_game::{HEIGHT, WIDTH};
use std::{
    error::Error,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{ElementState, MouseButton, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct App {
    started: Instant,
    client: Client,
    renderer: Option<Box<dyn PanelRenderer>>,
    screen: Option<Screen>,
    cursor: Option<(f32, f32)>,
    failure: Option<Box<dyn Error>>,
}

pub fn run(default_ui: Ui, adapters: &[Adapter]) -> Result<()> {
    let started = Instant::now();
    if std::env::args().skip(1).eq(["--verify-replay"]) {
        return crate::verify_replay(default_ui, adapters);
    }
    let client = Client::launch(default_ui)?;
    let mut app = App {
        started,
        renderer: client.ui.renderer(adapters)?,
        client,
        screen: None,
        cursor: None,
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    app.failure.map_or(Ok(()), Err)
}

impl Client {
    /// The OS can synthesize presses for keys already down on focus gain.
    /// Those must never select an action in a restored pause menu.
    pub fn keyboard_input(&mut self, key: Key<&str>, state: ElementState, is_synthetic: bool) {
        use Key::{Character, Named};
        use NamedKey::*;
        if is_synthetic || !self.active() || self.benchmark.is_some() {
            return;
        }
        let down = state.is_pressed();
        if self.ui != Ui::None && down && matches!(key, Named(Escape) | Character("p" | "P")) {
            if self.menu.is_some() {
                self.activate(Choice::Resume);
            } else {
                self.pause();
            }
        } else if let Some(selected) = self.menu {
            if down {
                match key {
                    Character("r" | "R") => self.activate(Choice::Restart),
                    Named(Enter | Space) => self.activate(selected),
                    Named(ArrowDown | ArrowUp | Tab) => {
                        self.menu = Some(match selected {
                            Choice::Resume => Choice::Restart,
                            Choice::Restart => Choice::Resume,
                        })
                    }
                    _ => {}
                }
            }
        } else {
            let binding = match key {
                Named(ArrowLeft) => "left",
                Named(ArrowRight) => "right",
                Named(ArrowUp) => "up",
                Named(Space) => "space",
                Character(ch) => ch,
                _ => return,
            };
            self.controls.key(binding, down);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.screen.is_some() {
            return;
        }
        match pollster::block_on(Screen::new(events, self.renderer.take())) {
            Ok(screen) => {
                screen.window.request_redraw();
                self.screen = Some(screen);
            }
            Err(err) => {
                self.failure = Some(err);
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(screen) = &mut self.screen else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Focused(active) => {
                self.client.focus(active);
                screen.window.request_redraw();
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } if !event.repeat => {
                self.client
                    .keyboard_input(event.logical_key.as_ref(), event.state, is_synthetic);
                screen.window.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = Some((position.x as f32, position.y as f32));
                self.client
                    .hover(self.cursor.and_then(|(x, y)| screen.viewport().point(x, y)));
                screen.window.request_redraw();
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor = None;
                self.client.hover(None);
                screen.window.request_redraw();
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                if state.is_pressed() {
                    self.client
                        .press_at(self.cursor.and_then(|(x, y)| screen.viewport().point(x, y)));
                    screen.window.request_redraw();
                } else {
                    self.client.release();
                }
            }
            WindowEvent::Touch(touch) => match touch.phase {
                TouchPhase::Started => {
                    self.client.press_at(
                        screen
                            .viewport()
                            .point(touch.location.x as f32, touch.location.y as f32),
                    );
                    screen.window.request_redraw();
                }
                TouchPhase::Ended | TouchPhase::Cancelled => self.client.release(),
                TouchPhase::Moved => {}
            },
            WindowEvent::Resized(size) => screen.resize(size),
            WindowEvent::Occluded(false) => screen.window.request_redraw(),
            WindowEvent::RedrawRequested => match screen.draw(&mut self.client) {
                Ok(Some(report)) => {
                    let first = screen
                        .first_present
                        .expect("benchmark presents warmup frames");
                    let startup_ms = first.duration_since(self.started).as_secs_f64() * 1000.;
                    let peak = crate::metrics::peak_rss_kib()
                        .map_or_else(|| "unavailable".to_owned(), |kib| kib.to_string());
                    println!(
                        "wgpu ui={} {report} startup_ms={startup_ms:.3} peak_rss_kib={peak}",
                        format!("{:?}", self.client.ui).to_lowercase()
                    );
                    events.exit();
                }
                Ok(None) => {}
                Err(err) => {
                    self.failure = Some(err);
                    events.exit();
                }
            },
            _ => {}
        }
    }
}

struct Screen {
    first_present: Option<Instant>,
    gpu: wgpu::AdapterInfo,
    window: Arc<Window>,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    game: Layer,
    overlay: Option<Overlay>,
}

impl Screen {
    async fn new(
        events: &ActiveEventLoop,
        renderer: Option<Box<dyn PanelRenderer>>,
    ) -> Result<Self> {
        let attrs = Window::default_attributes()
            .with_title("Bellwake")
            .with_inner_size(LogicalSize::new((WIDTH * 2) as u32, (HEIGHT * 2) as u32));
        let window = Arc::new(events.create_window(attrs)?);
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(
                Box::new(events.owned_display_handle()),
            ));
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter.request_device(&Default::default()).await?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("The graphics adapter cannot present to this window")?;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::include_wgsl!("pixels.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Scale pixel art"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: None,
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: None,
                targets: &[Some(config.format.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let layer = |label, size| Layer::new(&device, &pipeline, config.format, label, size);
        let game = layer("Bellwake frame", (WIDTH, HEIGHT));
        let overlay = renderer.map(|renderer| Overlay {
            renderer,
            hud: layer("HUD", Panel::HUD_SIZE),
            menu: layer("Pause menu", Panel::MENU_SIZE),
            cached: None,
            updates: 0,
            painting: Duration::ZERO,
        });
        Ok(Self {
            first_present: None,
            gpu: adapter.get_info(),
            window,
            instance,
            surface,
            config,
            device,
            queue,
            pipeline,
            game,
            overlay,
        })
    }

    fn viewport(&self) -> Viewport {
        Viewport::fit(self.config.width, self.config.height)
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        self.config.width = size.width;
        self.config.height = size.height;
        if size.width > 0 && size.height > 0 {
            self.surface.configure(&self.device, &self.config);
            self.window.request_redraw();
        }
    }

    fn draw(&mut self, client: &mut Client) -> Result<Option<String>> {
        use wgpu::CurrentSurfaceTexture::*;
        if self.config.width == 0 || self.config.height == 0 {
            return Ok(None);
        }
        let (frame, reconfigure) = match self.surface.get_current_texture() {
            Success(frame) => (frame, false),
            Suboptimal(frame) => (frame, true),
            Timeout => {
                self.window.request_redraw();
                return Ok(None);
            }
            Occluded => return Ok(None),
            Outdated => {
                self.resize(self.window.inner_size());
                return Ok(None);
            }
            Lost => {
                self.surface = self.instance.create_surface(self.window.clone())?;
                self.resize(self.window.inner_size());
                return Ok(None);
            }
            Validation => return Err("wgpu rejected the surface".into()),
        };
        let now = Instant::now();
        if let Some(report) = client.begin_frame(now) {
            let (updates, elapsed) = self
                .overlay
                .as_ref()
                .map_or((0, Duration::ZERO), |ui| (ui.updates, ui.painting));
            let avg = elapsed.as_secs_f64() * 1e6 / updates.max(1) as f64;
            return Ok(Some(format!(
                "{report} ui_updates={updates} mean_ui_paint_us={avg:.2} surface={}x{} gpu={:?}-{:x}-{:x}",
                self.config.width,
                self.config.height,
                self.gpu.backend,
                self.gpu.vendor,
                self.gpu.device
            )));
        }
        if let Some(title) = client.updated_title(now) {
            self.window.set_title(&title);
        }
        self.game.upload(&self.queue, client.game.frame());
        let viewport = self.viewport();
        let overlay = if let (Some(ui), Some(panel)) = (&mut self.overlay, client.panel()) {
            Some((
                ui.prepare(&self.queue, panel, client.measuring())?,
                viewport.panel(panel),
            ))
        } else {
            None
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &frame.texture.create_view(&Default::default()),
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            self.game.draw(&mut pass, viewport);
            if let Some((layer, rect)) = overlay {
                layer.draw(&mut pass, rect);
            }
        }
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
        // The first successful presentation includes initialization and the first upload.
        self.first_present.get_or_insert_with(Instant::now);
        if reconfigure {
            self.resize(self.window.inner_size());
        } else if client.playing() {
            self.window.request_redraw();
        }
        Ok(None)
    }
}

struct Layer {
    texture: wgpu::Texture,
    bindings: wgpu::BindGroup,
}

impl Layer {
    fn new(
        device: &wgpu::Device,
        pipeline: &wgpu::RenderPipeline,
        format: wgpu::TextureFormat,
        label: &str,
        (width, height): (usize, usize),
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: width as u32,
                height: height as u32,
                depth_or_array_layers: 1,
            },
            format: if format.has_srgb_suffix() {
                wgpu::TextureFormat::Rgba8UnormSrgb
            } else {
                wgpu::TextureFormat::Rgba8Unorm
            },
            dimension: wgpu::TextureDimension::D2,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            mip_level_count: 1,
            sample_count: 1,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(
                    &texture.create_view(&Default::default()),
                ),
            }],
        });
        Self { texture, bindings }
    }

    fn upload(&self, queue: &wgpu::Queue, pixels: &[u8]) {
        queue.write_texture(
            self.texture.as_image_copy(),
            pixels,
            wgpu::TexelCopyBufferLayout {
                bytes_per_row: Some(self.texture.width() * 4),
                ..Default::default()
            },
            self.texture.size(),
        );
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>, rect: Viewport) {
        pass.set_viewport(rect.x, rect.y, rect.width, rect.height, 0., 1.);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.draw(0..3, 0..1);
    }
}

struct Overlay {
    renderer: Box<dyn PanelRenderer>,
    hud: Layer,
    menu: Layer,
    cached: Option<Panel>,
    updates: usize,
    painting: Duration,
}

impl Overlay {
    fn prepare(&mut self, queue: &wgpu::Queue, panel: Panel, measured: bool) -> Result<&Layer> {
        let layer = match panel {
            Panel::Hud { .. } => &self.hud,
            Panel::Menu { .. } => &self.menu,
        };
        if self.cached != Some(panel) {
            let start = measured.then(Instant::now);
            let pixels = self.renderer.paint(panel)?;
            if let Some(start) = start {
                self.painting += start.elapsed();
                self.updates += 1;
            }
            layer.upload(queue, pixels);
            self.cached = Some(panel);
        }
        Ok(layer)
    }
}
