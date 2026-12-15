use bellwake_desktop::Client;
use bellwake_game::{HEIGHT, WIDTH};
use gpui::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent,
    RenderImage, Window, WindowBounds, WindowOptions, div, img, prelude::*, px, rgb, size,
};
use image::{Frame, RgbaImage};
use std::{sync::Arc, time::Instant};

struct Play {
    client: Client,
    focus: FocusHandle,
    previous: Option<Arc<RenderImage>>,
}

impl Render for Play {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        if let Some(report) = self.client.begin_frame(now) {
            println!("gpui {report}");
            cx.quit();
            return div();
        }
        if let Some(title) = self.client.updated_title(now) {
            window.set_window_title(&title);
        }
        if self.client.active() {
            window.request_animation_frame();
        }

        // GPUI's RenderImage uses BGRA, even though image::Frame calls it RGBA.
        let mut pixels = self.client.game.frame().to_vec();
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let frame = RgbaImage::from_raw(WIDTH as u32, HEIGHT as u32, pixels)
            .expect("the game provides one RGBA pixel per texel");
        let image = Arc::new(RenderImage::new([Frame::new(frame)]));
        if let Some(prior) = self.previous.replace(image.clone()) {
            window
                .drop_image(prior)
                .expect("could not retire prior frame");
        }

        div()
            .size_full()
            .bg(rgb(0))
            .track_focus(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, _| {
                    this.client
                        .press(event.position.x / window.viewport_size().width);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.client.release()),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.client.release()),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, _| {
                if this.client.active() {
                    this.client.controls.key(&event.keystroke.key, true);
                }
            }))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _, _| {
                this.client.controls.key(&event.keystroke.key, false);
            }))
            .child(img(image).size_full())
    }
}

fn main() -> Result<(), &'static str> {
    let client = Client::launch()?;
    // GPUI can start headless, where animation callbacks never present a frame.
    #[cfg(target_os = "linux")]
    if gpui::guess_compositor() == "headless" || std::env::var_os("GPUI_HEADLESS").is_some() {
        return Err("Bellwake needs a Wayland or X11 display");
    }
    gpui_platform::application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let dimensions = size(px((WIDTH * 2) as f32), px((HEIGHT * 2) as f32));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None, dimensions, cx,
            ))),
            ..Default::default()
        };
        cx.open_window(options, move |window, cx| {
            cx.new(move |cx: &mut Context<Play>| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                cx.observe_window_activation(window, |this, window, cx| {
                    this.client.focus(window.is_window_active());
                    cx.notify();
                })
                .detach();
                Play {
                    client,
                    focus,
                    previous: None,
                }
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
    Ok(())
}
