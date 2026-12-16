use bellwake_desktop_core::ui::{Adapter, Choice, Panel, PanelRenderer, Ui as Mode};
use iced_renderer::{
    Renderer as IcedRenderer,
    core::{
        Alignment, Color, Element, Font, Length::Fill, Pixels, Rectangle, Size, Theme,
        font::Weight, mouse::Cursor, text::Shaping,
    },
    graphics::Viewport,
};
use iced_runtime::{UserInterface, user_interface::Cache};
use iced_widget::{Button, button, column, row, space, text};
use tiny_skia::{Mask, PixmapMut};

const INK: Color = Color::from_rgb8(0x20, 0x1c, 0x3b);
const CREAM: Color = Color::from_rgb8(0xff, 0xf2, 0xd6);
const LAVENDER: Color = Color::from_rgb8(0x43, 0x38, 0x65);
const GOLD: Color = Color::from_rgb8(0xff, 0xcf, 0x67);

fn action(label: &'static str, selected: bool) -> Button<'static, ()> {
    button(
        text(label)
            .shaping(Shaping::Advanced)
            .width(Fill)
            .height(Fill)
            .center(),
    )
    .padding(0)
    .style(move |_, _| button::Style {
        background: Some(if selected { GOLD } else { LAVENDER }.into()),
        text_color: if selected { INK } else { CREAM },
        ..Default::default()
    })
}

fn view(panel: Panel) -> Element<'static, (), Theme, IcedRenderer> {
    let timer = text(panel.time())
        .shaping(Shaping::Advanced)
        .color(CREAM)
        .center();
    match panel {
        Panel::Hud { hovered, .. } => row![
            timer.width(124).height(44),
            action("Pause", hovered).width(96).height(36),
        ]
        .align_y(Alignment::Center)
        .into(),
        Panel::Menu { selected, .. } => column![
            text("Paused")
                .shaping(Shaping::Advanced)
                .size(24)
                .color(GOLD)
                .width(Fill)
                .height(32)
                .center(),
            timer.size(16).width(Fill).height(32),
            space().height(12),
            action("Resume", selected == Choice::Resume)
                .width(Fill)
                .height(44),
            space().height(12),
            action("Restart", selected == Choice::Restart)
                .width(Fill)
                .height(44),
        ]
        .padding([12, 32])
        .into(),
    }
}

pub const ADAPTER: Adapter = Adapter {
    ui: Mode::Iced,
    create: || Ok(Box::new(Renderer::new()?)),
};

struct Renderer {
    renderer: IcedRenderer,
    cache: Cache,
    mask: Option<Mask>,
    pixels: Vec<u8>,
}

impl Renderer {
    fn new() -> Result<Self, String> {
        let font = Font {
            weight: Weight::Bold,
            ..Font::DEFAULT
        };
        Ok(Self {
            renderer: IcedRenderer::new(font, Pixels(18.0)),
            cache: Cache::new(),
            mask: None,
            pixels: Vec::new(),
        })
    }
}

impl PanelRenderer for Renderer {
    fn paint(&mut self, panel: Panel) -> Result<&[u8], String> {
        let (width, height) = panel.size();
        self.pixels.resize(width * height * 4, 0);
        let size = Size::new(width as u32, height as u32);
        let mask = match &mut self.mask {
            Some(mask) if mask.width() == size.width && mask.height() == size.height => mask,
            _ => self
                .mask
                .insert(Mask::new(size.width, size.height).ok_or("Invalid Iced mask size")?),
        };
        let viewport = Viewport::with_physical_size(size, 1.0);
        let mut ui = UserInterface::build(
            view(panel),
            viewport.logical_size(),
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        ui.draw(
            &mut self.renderer,
            &Theme::Dark,
            &Default::default(),
            Cursor::Unavailable,
        );
        self.cache = ui.into_cache();
        self.renderer.draw(
            &mut PixmapMut::from_bytes(&mut self.pixels, size.width, size.height)
                .ok_or("Invalid Iced panel size")?,
            mask,
            &viewport,
            &[Rectangle::with_size(viewport.logical_size())],
            INK,
        );

        // Iced's software compositor writes BGRA for its native window buffer.
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Ok(&self.pixels)
    }
}
