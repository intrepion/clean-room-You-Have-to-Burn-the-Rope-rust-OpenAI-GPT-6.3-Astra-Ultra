use bellwake_desktop_core::ui::{Adapter, Choice, Panel, PanelRenderer, Ui as Mode};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use gpui::{
    Bounds, Div, HeadlessAppContext, NoopTextSystem, Quad, Rgba, Window, WindowHandle, canvas, div,
    fill, point, prelude::*, px, rgb, size,
};
use std::sync::Arc;

const INK: u32 = 0x201c3b;
const CREAM: u32 = 0xfff2d6;
const GOLD: u32 = 0xffcf67;
const LAVENDER: u32 = 0x433865;

pub const ADAPTER: Adapter = Adapter {
    ui: Mode::Gpui,
    create: || Ok(Box::new(Renderer::new()?)),
};

struct Renderer {
    app: HeadlessAppContext,
    window: WindowHandle<Overlay>,
    pixels: Vec<u8>,
}

impl Renderer {
    fn new() -> Result<Self, String> {
        // GPUI's headless platform lays out the panel without a native window,
        // second graphics device or event loop. The menu is the larger panel.
        let initial = Panel::Menu {
            tenths: 0,
            selected: Choice::Resume,
        };
        let (width, height) = initial.size();
        let mut app = HeadlessAppContext::new(Arc::new(NoopTextSystem));
        let window = app
            .open_window(size(px(width as f32), px(height as f32)), |_, cx| {
                cx.new(|_| Overlay(initial))
            })
            .map_err(|err| err.to_string())?;
        app.simulate_window_scale_factor_change(window.into(), 1.0);
        Ok(Self {
            app,
            window,
            pixels: Vec::with_capacity(width * height * 4),
        })
    }
}

impl PanelRenderer for Renderer {
    fn paint(&mut self, panel: Panel) -> Result<&[u8], String> {
        self.window
            .update(&mut self.app, |view, _, cx| {
                view.0 = panel;
                cx.notify();
            })
            .map_err(|err| err.to_string())?;
        let quads = self
            .app
            .update_window(self.window.into(), |_, window, cx| {
                window.draw(cx).clear(cx);
                window.painted_quads()
            })
            .map_err(|err| err.to_string())?;
        let (width, height) = panel.size();
        self.pixels.resize(width * height * 4, 0);
        let pixels = self.pixels.as_chunks_mut::<4>().0;
        for quad in quads {
            paint_quad(pixels, width, height, quad);
        }
        Ok(&self.pixels)
    }
}

// All elements below paint opaque, square-cornered fills, including the
// bitmap glyphs. Resolve just those primitives without GPU readback.
fn paint_quad(pixels: &mut [[u8; 4]], width: usize, height: usize, quad: Quad) {
    let color = Rgba::from(quad.background.as_solid().expect("solid panel color"));
    let rgba = [color.r, color.g, color.b, color.a].map(|v| (v * 255.).round() as u8);
    let bounds = quad.bounds.intersect(&quad.content_mask.bounds);
    let left = (bounds.left().0 as usize).min(width);
    let right = (bounds.right().0 as usize).min(width);
    let bottom = (bounds.bottom().0 as usize).min(height);
    for y in bounds.top().0 as usize..bottom {
        pixels[y * width + left..y * width + right].fill(rgba);
    }
}

struct Overlay(Panel);

impl Render for Overlay {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (width, height) = self.0.size();
        let panel = div()
            .flex()
            .items_center()
            .w(px(width as f32))
            .h(px(height as f32))
            .bg(rgb(INK));
        let time = self.0.time();
        match self.0 {
            Panel::Hud { hovered, .. } => panel
                .child(label(time, 16., CREAM).w(px(124.)).h_full())
                .child(button("Pause", hovered).w(px(96.)).h(px(36.))),
            Panel::Menu { selected, .. } => panel
                .flex_col()
                .pt(px(8.))
                .child(label("Paused", 24., GOLD).w_full().h(px(40.)))
                .child(label(time, 16., CREAM).w_full().h(px(24.)))
                .child(button("Resume", selected == Choice::Resume).mt(px(16.)))
                .child(button("Restart", selected == Choice::Restart).mt(px(12.))),
        }
    }
}

fn button(title: &'static str, highlighted: bool) -> Div {
    let (text, background) = if highlighted {
        (INK, GOLD)
    } else {
        (CREAM, LAVENDER)
    };
    div()
        .w(px(256.))
        .h(px(44.))
        .bg(rgb(background))
        .child(label(title, 16., text).size_full())
}

fn label(text: impl AsRef<str> + 'static, em: f32, color: u32) -> impl IntoElement + Styled {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let text = text.as_ref();
            let count = text.chars().count() as f32;
            let advance = (em * 0.75)
                .round()
                .min((f32::from(bounds.size.width) / count).floor());
            let left = f32::from(bounds.center().x) - advance * count / 2.;
            let top = f32::from(bounds.center().y) - em / 2.;
            let y = |row: usize| px((top + em * row as f32 / 8.).round());
            for (i, ch) in text.chars().enumerate() {
                let x = |col: u32| px((left + advance * (i as f32 + col as f32 / 8.)).round());
                let glyph = BASIC_FONTS.get(ch).unwrap_or_default();
                for (row, bits) in glyph.into_iter().enumerate() {
                    // One quad per horizontal run of lit pixels.
                    let mut bits = u32::from(bits);
                    while bits != 0 {
                        let start = bits.trailing_zeros();
                        let end = start + (bits >> start).trailing_ones();
                        bits &= u32::MAX << end;
                        let rect = Bounds::from_corners(
                            point(x(start), y(row)),
                            point(x(end), y(row + 1)),
                        );
                        window.paint_quad(fill(rect, rgb(color)));
                    }
                }
            }
        },
    )
}
