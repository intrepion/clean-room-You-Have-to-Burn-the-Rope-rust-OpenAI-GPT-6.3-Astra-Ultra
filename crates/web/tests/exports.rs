// Exercise the Wasm exports through the same ABI on a coverage-enabled host.
// The browser suite separately loads the real wasm32 binary.
use bellwake_web::{advance, frame, height, pause, ticks, width, won};

#[test]
fn browser_exports_survive_focus_loss_finish_and_restart() {
    assert_eq!((width(), height()), (480, 270));
    let pixels = frame();
    assert!(!pixels.is_null());
    advance(0, bellwake_game::JUMP);
    pause();
    advance(50_000, 0);
    assert_eq!(ticks(), 0);
    assert!(!won());

    for tick in 0..bellwake_game::REPLAY_TICKS - 1 {
        advance(16_667, bellwake_game::replay_input(tick));
    }
    assert!(won());
    assert_eq!(ticks(), 167);
    advance(0, bellwake_game::RESTART);
    assert!(!won());
    assert_eq!(ticks(), 0);
    assert_eq!(frame(), pixels);
}
