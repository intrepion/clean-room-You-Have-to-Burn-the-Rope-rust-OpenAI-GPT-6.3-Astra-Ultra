use bellwake_desktop_core::ui::{Adapter, Choice, Panel, PanelRenderer, Ui as Mode};
use slint::{
    ComponentHandle, PhysicalSize, SharedPixelBuffer,
    platform::{
        self, Platform, WindowAdapter,
        software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType},
    },
};
use std::{cell::Cell, rc::Rc};

slint::slint! {
    #[edition = "1.19"]
    component Caption inherits Text {
        horizontal-alignment: center;
        vertical-alignment: center;
        font-size: 18px;
        font-weight: 700;
        color: #fff2d6;
    }

    component Action inherits Rectangle {
        in property <string> label;
        in property <bool> highlighted;
        background: highlighted ? #ffcf67 : #433865;
        Caption {
            width: 100%; height: 100%;
            text: root.label;
            color: root.highlighted ? #201c3b : #fff2d6;
        }
    }

    export component Overlay inherits Window {
        in property <string> elapsed;
        in property <bool> paused;
        in property <bool> highlight-primary;
        background: #201c3b;

        Caption {
            x: 0px; y: root.paused ? 44px : 0px;
            width: root.paused ? 320px : 124px;
            height: root.paused ? 32px : 44px;
            font-size: root.paused ? 16px : 18px;
            text: root.elapsed;
        }
        if !root.paused: Action {
            x: 124px; y: 4px; width: 96px; height: 36px;
            label: "Pause";
            highlighted: root.highlight-primary;
        }
        if root.paused: Caption {
            x: 0px; y: 8px; width: 320px; height: 40px;
            font-size: 24px;
            color: #ffcf67;
            text: "Paused";
        }
        if root.paused: Action {
            x: 32px; y: 88px; width: 256px; height: 44px;
            label: "Resume";
            highlighted: root.highlight-primary;
        }
        if root.paused: Action {
            x: 32px; y: 144px; width: 256px; height: 44px;
            label: "Restart";
            highlighted: !root.highlight-primary;
        }
    }
}

// Slint installs one platform per thread. Each Overlay gets its own software
// canvas on show(), leaving winit in charge of the only native window.
struct Offscreen;

thread_local! {
    static PLATFORM: Result<(), String> =
        platform::set_platform(Box::new(Offscreen)).map_err(|e| e.to_string());
    static NEW_CANVAS: Cell<Option<Rc<MinimalSoftwareWindow>>> = const { Cell::new(None) };
}

impl Platform for Offscreen {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        NEW_CANVAS.set(Some(window.clone()));
        Ok(window)
    }
}

pub const ADAPTER: Adapter = Adapter {
    ui: Mode::Slint,
    create: || Ok(Box::new(Renderer::new()?)),
};

struct Renderer {
    window: Rc<MinimalSoftwareWindow>,
    overlay: Overlay,
    pixels: SharedPixelBuffer<PremultipliedRgbaColor>,
}

impl Renderer {
    fn new() -> Result<Self, String> {
        PLATFORM.with(Clone::clone)?;
        let overlay = Overlay::new().map_err(|e| e.to_string())?;
        overlay.show().map_err(|e| e.to_string())?;
        let window = NEW_CANVAS
            .take()
            .ok_or("Slint did not create a panel canvas")?;
        Ok(Self {
            window,
            overlay,
            pixels: SharedPixelBuffer::new(0, 0),
        })
    }
}

impl PanelRenderer for Renderer {
    fn paint(&mut self, panel: Panel) -> Result<&[u8], String> {
        let (width, height) = panel.size();
        let size = PhysicalSize::new(width as u32, height as u32);
        if size.width != self.pixels.width() || size.height != self.pixels.height() {
            self.window.set_size(size);
            self.pixels = SharedPixelBuffer::new(size.width, size.height);
        }

        self.overlay.set_elapsed(panel.time().into());
        self.overlay.set_paused(matches!(panel, Panel::Menu { .. }));
        self.overlay.set_highlight_primary(match panel {
            Panel::Hud { hovered, .. } => hovered,
            Panel::Menu { selected, .. } => selected == Choice::Resume,
        });
        self.window.draw_if_needed(|renderer| {
            renderer.render(self.pixels.make_mut_slice(), width);
        });
        Ok(self.pixels.as_bytes())
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self.overlay.hide();
    }
}
