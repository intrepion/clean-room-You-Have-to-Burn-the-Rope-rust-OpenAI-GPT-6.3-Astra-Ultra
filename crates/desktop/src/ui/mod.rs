//! The UI only receives the visible panel state, never a game or framebuffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ui {
    #[default]
    Raw,
    None,
    #[cfg(feature = "gpui")]
    Gpui,
    #[cfg(feature = "egui")]
    Egui,
    #[cfg(feature = "slint")]
    Slint,
    #[cfg(feature = "iced")]
    Iced,
}

impl Ui {
    pub fn parse(name: &str) -> Result<Self, &'static str> {
        match name {
            "raw" => Ok(Self::Raw),
            "none" => Ok(Self::None),
            #[cfg(feature = "gpui")]
            "gpui" => Ok(Self::Gpui),
            #[cfg(feature = "egui")]
            "egui" => Ok(Self::Egui),
            #[cfg(feature = "slint")]
            "slint" => Ok(Self::Slint),
            #[cfg(feature = "iced")]
            "iced" => Ok(Self::Iced),
            _ if matches!(name, "gpui" | "egui" | "slint" | "iced") => Err(
                "Rebuild bellwake-desktop with --features <ui> or --all-features to enable this UI",
            ),
            _ => Err("Expected --ui raw|none|gpui|egui|slint|iced"),
        }
    }

    pub fn renderer(self) -> Result<Option<Box<dyn PanelRenderer>>, String> {
        match self {
            Self::Raw => Ok(Some(Box::new(raw::Renderer::default()))),
            Self::None => Ok(None),
            #[cfg(feature = "gpui")]
            Self::Gpui => Ok(Some(Box::new(gpui::Renderer::new()?))),
            #[cfg(feature = "egui")]
            Self::Egui => Ok(Some(Box::new(egui::Renderer::new()?))),
            #[cfg(feature = "slint")]
            Self::Slint => Ok(Some(Box::new(slint::Renderer::new()?))),
            #[cfg(feature = "iced")]
            Self::Iced => Ok(Some(Box::new(iced::Renderer::new()?))),
        }
    }
}

#[cfg(feature = "egui")]
mod egui;
#[cfg(feature = "gpui")]
mod gpui;
#[cfg(feature = "iced")]
mod iced;
mod raw;
#[cfg(feature = "slint")]
mod slint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Resume,
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Hud { tenths: u32, hovered: bool },
    Menu { tenths: u32, selected: Choice },
}

impl Panel {
    pub const HUD_SIZE: (usize, usize) = (224, 44);
    pub const MENU_SIZE: (usize, usize) = (320, 216);

    pub fn size(self) -> (usize, usize) {
        match self {
            Self::Hud { .. } => Self::HUD_SIZE,
            Self::Menu { .. } => Self::MENU_SIZE,
        }
    }

    pub fn time(self) -> String {
        let (Self::Hud { tenths, .. } | Self::Menu { tenths, .. }) = self;
        format!(
            "{:02}:{:02}.{}",
            tenths / 600,
            tenths / 10 % 60,
            tenths % 10
        )
    }
}

pub trait PanelRenderer {
    /// Paint a single opaque RGBA8 panel into reusable storage.
    fn paint(&mut self, panel: Panel) -> Result<&[u8], String>;
}

const WIDTH: f32 = (bellwake_game::WIDTH * 2) as f32;
const HEIGHT: f32 = (bellwake_game::HEIGHT * 2) as f32;

/// The same physical rectangle drives wgpu and pointer hit testing.
#[derive(Clone, Copy)]
pub struct Viewport {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

impl Viewport {
    pub fn fit(w: u32, h: u32) -> Self {
        let (w, h) = (w as f32, h as f32);
        let scale = (w / WIDTH).min(h / HEIGHT);
        let width = (WIDTH * scale).round().max(1.);
        let height = (HEIGHT * scale).round().max(1.);
        Self {
            x: ((w - width) / 2.).floor(),
            y: ((h - height) / 2.).floor(),
            width,
            height,
        }
    }

    pub fn point(self, x: f32, y: f32) -> Option<(f32, f32)> {
        let x = (x - self.x) * WIDTH / self.width;
        let y = (y - self.y) * HEIGHT / self.height;
        ((0.0..WIDTH).contains(&x) && (0.0..HEIGHT).contains(&y)).then_some((x, y))
    }

    pub fn panel(self, panel: Panel) -> Self {
        let (x, y) = panel.origin();
        let (width, height) = panel.size();
        Self {
            x: self.x + x * self.width / WIDTH,
            y: self.y + y * self.height / HEIGHT,
            width: width as f32 * self.width / WIDTH,
            height: height as f32 * self.height / HEIGHT,
        }
    }
}

impl Panel {
    fn origin(self) -> (f32, f32) {
        match self {
            Self::Hud { .. } => (16., 16.),
            Self::Menu { .. } => (320., 162.),
        }
    }

    pub(crate) fn hit(self, (x, y): (f32, f32)) -> Option<Action> {
        let (left, top) = self.origin();
        let (x, y) = (x - left, y - top);
        let (width, height) = self.size();
        if !(0.0..width as f32).contains(&x) || !(0.0..height as f32).contains(&y) {
            return None;
        }
        match self {
            Self::Hud { .. } if (124.0..220.).contains(&x) && (4.0..40.).contains(&y) => {
                Some(Action::Pause)
            }
            Self::Menu { .. } if (32.0..288.).contains(&x) => {
                if (88.0..132.).contains(&y) {
                    Some(Action::Select(Choice::Resume))
                } else if (144.0..188.).contains(&y) {
                    Some(Action::Select(Choice::Restart))
                } else {
                    Some(Action::Background)
                }
            }
            _ => Some(Action::Background),
        }
    }
}

pub(crate) enum Action {
    Background,
    Pause,
    Select(Choice),
}
