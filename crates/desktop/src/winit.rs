use bellwake_desktop::Client;
use bellwake_game::{HEIGHT, WIDTH};
use std::{error::Error, sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{MouseButton, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct App {
    client: Client,
    screen: Option<Screen>,
    cursor_x: f32,
    failure: Option<Box<dyn Error>>,
}

fn main() -> Result<()> {
    let mut app = App {
        client: Client::launch()?,
        screen: None,
        cursor_x: 0.5,
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    app.failure.map_or(Ok(()), Err)
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.screen.is_some() {
            return;
        }
        match pollster::block_on(Screen::new(events)) {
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
            WindowEvent::KeyboardInput { event, .. } if self.client.active() => {
                let key = match event.logical_key.as_ref() {
                    Key::Named(NamedKey::ArrowLeft) => "left",
                    Key::Named(NamedKey::ArrowRight) => "right",
                    Key::Named(NamedKey::ArrowUp) => "up",
                    Key::Named(NamedKey::Space) => "space",
                    Key::Character(ch) => ch,
                    _ => return,
                };
                self.client.controls.key(key, event.state.is_pressed());
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_x = position.x as f32 / screen.config.width.max(1) as f32;
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                if state.is_pressed() {
                    self.client.press(self.cursor_x);
                } else {
                    self.client.release();
                }
            }
            WindowEvent::Touch(touch) => match touch.phase {
                TouchPhase::Started => self
                    .client
                    .press(touch.location.x as f32 / screen.config.width.max(1) as f32),
                TouchPhase::Ended | TouchPhase::Cancelled => self.client.release(),
                TouchPhase::Moved => {}
            },
            WindowEvent::Resized(size) => screen.resize(size),
            WindowEvent::Occluded(false) => screen.window.request_redraw(),
            WindowEvent::RedrawRequested => match screen.draw(&mut self.client) {
                Ok(Some(report)) => {
                    println!("wgpu {report}");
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
    window: Arc<Window>,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    texture: wgpu::Texture,
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
}

impl Screen {
    async fn new(events: &ActiveEventLoop) -> Result<Self> {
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

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Bellwake frame"),
            size: wgpu::Extent3d {
                width: WIDTH as u32,
                height: HEIGHT as u32,
                depth_or_array_layers: 1,
            },
            format: if config.format.has_srgb_suffix() {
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
        Ok(Self {
            window,
            instance,
            surface,
            config,
            device,
            queue,
            texture,
            pipeline,
            bindings,
        })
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
            return Ok(Some(report));
        }
        if let Some(title) = client.updated_title(now) {
            self.window.set_title(&title);
        }
        self.queue.write_texture(
            self.texture.as_image_copy(),
            client.game.frame(),
            wgpu::TexelCopyBufferLayout {
                bytes_per_row: Some((WIDTH * 4) as u32),
                ..Default::default()
            },
            self.texture.size(),
        );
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
            let (w, h) = (self.config.width as f32, self.config.height as f32);
            let scale = (w / WIDTH as f32).min(h / HEIGHT as f32);
            let width = (WIDTH as f32 * scale).round().max(1.);
            let height = (HEIGHT as f32 * scale).round().max(1.);
            pass.set_viewport(
                ((w - width) / 2.).floor(),
                ((h - height) / 2.).floor(),
                width,
                height,
                0.,
                1.,
            );
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
        if reconfigure {
            self.resize(self.window.inner_size());
        } else if client.active() {
            self.window.request_redraw();
        }
        Ok(None)
    }
}
