//! Check each actual executable before timing it, without opening a window.
use crate::{
    Client,
    ui::{Adapter, Ui},
};
use bellwake_game::REPLAY_TICKS;
use std::time::Instant;

/// Exercise a registered panel adapter over the full benchmark replay, without a window.
pub fn verify(ui: Ui, adapters: &[Adapter]) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = Client::parse(&["--bench", &REPLAY_TICKS.to_string()], ui)?;
    let mut renderer = ui.renderer(adapters)?;
    let mut cached = None;
    let mut previous_pixels = Vec::new();
    let mut updates = 0;
    let mut frames = 0;
    let mut finish = 0;
    // Match the rolling FNV-1a hash in the native/WebAssembly comparison.
    let mut hash = 2166136261u32;
    while client.begin_frame(Instant::now()).is_none() {
        if client.measuring() {
            frames += 1;
            if client.game.won() {
                finish = client.game.ticks();
            }
            for byte in client.game.frame() {
                hash = (hash ^ u32::from(*byte)).wrapping_mul(16777619);
            }
        }
        if let (Some(renderer), Some(panel)) = (&mut renderer, client.panel())
            && cached != Some(panel)
        {
            let (width, height) = panel.size();
            let pixels = renderer.paint(panel)?;
            if pixels.len() != width * height * 4
                || pixels.as_chunks::<4>().0.iter().any(|p| p[3] != 255)
            {
                return Err("expected an opaque RGBA panel of the requested size".into());
            }
            if pixels == previous_pixels {
                return Err("the visible panel did not change with its state".into());
            }
            previous_pixels.clear();
            previous_pixels.extend_from_slice(pixels);
            cached = Some(panel);
            updates += usize::from(client.measuring());
        }
    }
    println!(
        "verify ui={} frames={frames} finish_ticks={finish} reset_ticks={} pixel_hash={hash} ui_updates={updates}",
        format!("{ui:?}").to_lowercase(),
        client.game.ticks()
    );
    Ok(())
}
