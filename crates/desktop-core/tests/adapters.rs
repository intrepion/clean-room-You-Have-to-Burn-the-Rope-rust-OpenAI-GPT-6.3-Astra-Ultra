use bellwake_desktop_core::{
    ui::{Adapter, Panel, PanelRenderer, Ui},
    verify_replay,
};

// A third-party adapter can return a buffer of any length or alpha. Reject
// invalid output at the replay boundary before attempting a GPU upload.
struct StaticPanel(Vec<u8>);

impl PanelRenderer for StaticPanel {
    fn paint(&mut self, _: Panel) -> Result<&[u8], String> {
        Ok(&self.0)
    }
}

const BYTES: usize = Panel::HUD_SIZE.0 * Panel::HUD_SIZE.1 * 4;

#[test]
fn the_replay_rejects_short_transparent_and_frozen_panels() {
    for (adapter, expected) in [
        (
            Adapter {
                ui: Ui::Raw,
                create: || Ok(Box::new(StaticPanel(vec![]))),
            },
            "opaque RGBA",
        ),
        (
            Adapter {
                ui: Ui::Raw,
                create: || Ok(Box::new(StaticPanel(vec![0; BYTES]))),
            },
            "opaque RGBA",
        ),
        (
            Adapter {
                ui: Ui::Raw,
                create: || Ok(Box::new(StaticPanel(vec![255; BYTES]))),
            },
            "did not change",
        ),
    ] {
        let err = verify_replay(Ui::Raw, &[adapter]).unwrap_err();
        assert!(err.to_string().contains(expected), "{err}");
    }
}

#[test]
fn a_bare_replay_needs_no_panel_renderer() {
    verify_replay(Ui::None, &[]).unwrap();
}
