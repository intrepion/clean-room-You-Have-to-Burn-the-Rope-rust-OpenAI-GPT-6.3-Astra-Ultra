use bellwake_desktop_core::ui::{Adapter, Choice, Panel, PanelRenderer, Ui as Mode};
use dream_soft_render::{
    SoftwareRenderer,
    egui_adapter::{
        RenderFrame,
        egui::{self, Button, Color32, Rect, RichText, Stroke, Ui, pos2, vec2},
    },
};

const INK: Color32 = Color32::from_rgb(0x20, 0x1c, 0x3b);
const CREAM: Color32 = Color32::from_rgb(0xff, 0xf2, 0xd6);
const GOLD: Color32 = Color32::from_rgb(0xff, 0xcf, 0x67);
const LAVENDER: Color32 = Color32::from_rgb(0x43, 0x38, 0x65);

pub const ADAPTER: Adapter = Adapter {
    ui: Mode::Egui,
    create: || Ok(Box::new(Renderer::new()?)),
};

struct Renderer {
    context: egui::Context,
    rasterizer: SoftwareRenderer,
}

impl Renderer {
    fn new() -> Result<Self, String> {
        Ok(Self {
            context: egui::Context::default(),
            rasterizer: SoftwareRenderer::default(),
        })
    }
}

fn action(ui: &mut Ui, bounds: Rect, label: &str, selected: bool) {
    let text = RichText::new(label)
        .size(18.)
        .color(if selected { INK } else { CREAM });
    ui.place(
        bounds,
        Button::new(text)
            .fill(if selected { GOLD } else { LAVENDER })
            .stroke(Stroke::NONE)
            .corner_radius(0),
    );
}

impl PanelRenderer for Renderer {
    fn paint(&mut self, panel: Panel) -> Result<&[u8], String> {
        let (width, height) = panel.size();
        self.rasterizer
            .render_egui(width, height, &RenderFrame::new(&self.context), |ui| {
                ui.painter().rect_filled(ui.max_rect(), 0, INK);
                let timer = RichText::new(panel.time()).color(CREAM).strong();
                match panel {
                    Panel::Hud { hovered, .. } => {
                        ui.place(
                            Rect::from_min_size(pos2(0., 0.), vec2(124., 44.)),
                            egui::Label::new(timer.size(18.)),
                        );
                        action(
                            ui,
                            Rect::from_min_size(pos2(124., 4.), vec2(96., 36.)),
                            "Pause",
                            hovered,
                        );
                    }
                    Panel::Menu { selected, .. } => {
                        let line = |y| Rect::from_center_size(pos2(160., y), vec2(320., 32.));
                        ui.place(
                            line(28.),
                            egui::Label::new(RichText::new("Paused").color(GOLD).size(24.)),
                        );
                        ui.place(line(60.), egui::Label::new(timer.size(16.)));
                        let row = |y| Rect::from_min_size(pos2(32., y), vec2(256., 44.));
                        action(ui, row(88.), "Resume", selected == Choice::Resume);
                        action(ui, row(144.), "Restart", selected == Choice::Restart);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(&self.rasterizer.surface().pixels)
    }
}
