//! Hand-painted pixels for the cached wgpu overlay. The only font input is
//! the same 8×8 bitmap data used by the GPUI adapter.
use bellwake_desktop_core::ui::{Adapter, Choice, Panel, PanelRenderer, Ui as Mode};
use font8x8::{BASIC_FONTS, UnicodeFonts};

type Color = [u8; 4];
const INK: Color = [0x20, 0x1c, 0x3b, 255];
const CREAM: Color = [0xff, 0xf2, 0xd6, 255];
const GOLD: Color = [0xff, 0xcf, 0x67, 255];
const LAVENDER: Color = [0x43, 0x38, 0x65, 255];

pub const ADAPTER: Adapter = Adapter {
    ui: Mode::Raw,
    create: || Ok(Box::new(Renderer::default())),
};

#[derive(Default)]
struct Renderer {
    pixels: Vec<Color>,
    stride: usize,
}

impl PanelRenderer for Renderer {
    fn paint(&mut self, panel: Panel) -> Result<&[u8], String> {
        let (width, height) = panel.size();
        self.stride = width;
        self.pixels.resize(width * height, INK);
        self.pixels.fill(INK);
        let time = panel.time();
        match panel {
            Panel::Hud { hovered, .. } => {
                self.label((0, 0, 124, 44), &time, 2, CREAM);
                self.button((124, 4, 96, 36), "Pause", hovered);
            }
            Panel::Menu { selected, .. } => {
                self.label((0, 8, width, 40), "Paused", 3, GOLD);
                self.label((0, 44, width, 32), &time, 2, CREAM);
                self.button((32, 88, 256, 44), "Resume", selected == Choice::Resume);
                self.button((32, 144, 256, 44), "Restart", selected == Choice::Restart);
            }
        }
        Ok(self.pixels.as_flattened())
    }
}

type Rect = (usize, usize, usize, usize);

impl Renderer {
    fn fill(&mut self, (x, y, w, h): Rect, color: Color) {
        for row in y..y + h {
            let start = row * self.stride + x;
            self.pixels[start..start + w].fill(color);
        }
    }

    fn button(&mut self, rect: Rect, text: &str, selected: bool) {
        self.fill(rect, if selected { GOLD } else { LAVENDER });
        self.label(rect, text, 2, if selected { INK } else { CREAM });
    }

    fn label(&mut self, (x, y, w, h): Rect, text: &str, scale: usize, color: Color) {
        // All labels are ASCII. Narrow the cells for multi-digit minute counts.
        let advance = (6 * scale).min(w / text.len());
        let left = x + (w - text.len() * advance) / 2;
        let top = y + (h - 8 * scale) / 2;
        for (i, ch) in text.chars().enumerate() {
            let edge = |col: usize| left + i * advance + (col * advance + 4) / 8;
            let glyph = BASIC_FONTS.get(ch).unwrap_or_default();
            for (row, bits) in glyph.into_iter().enumerate() {
                for col in 0..8 {
                    if bits & (1 << col) != 0 {
                        let x = edge(col);
                        self.fill((x, top + row * scale, edge(col + 1) - x, scale), color);
                    }
                }
            }
        }
    }
}
