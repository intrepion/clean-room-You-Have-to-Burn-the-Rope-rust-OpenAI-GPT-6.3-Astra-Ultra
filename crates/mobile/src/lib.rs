//! C ABI used directly by Swift and by the Android JNI adapter.
use bellwake_game::{Game, HEIGHT, WIDTH};

pub struct Session {
    game: Game,
    last_us: Option<u64>,
    held: u8,
}

#[unsafe(no_mangle)]
pub extern "C" fn bellwake_create() -> Box<Session> {
    Box::new(Session {
        game: Game::new(),
        last_us: None,
        held: 0,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn bellwake_buttons(session: &mut Session, held: u8) {
    session.held = held;
    // Deliver edges immediately so a tap between two display callbacks survives.
    session.game.advance(0, held);
}

#[unsafe(no_mangle)]
pub extern "C" fn bellwake_step(session: &mut Session, now_us: u64) {
    if let Some(previous) = session.last_us.replace(now_us) {
        let elapsed = now_us.saturating_sub(previous).min(u32::MAX as u64);
        session.game.advance(elapsed as u32, session.held);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bellwake_pause(session: &mut Session) {
    session.last_us = None;
    session.held = 0;
    session.game.pause();
}

#[unsafe(no_mangle)]
pub extern "C" fn bellwake_pixels(session: &mut Session) -> &[u8; WIDTH * HEIGHT * 4] {
    session
        .game
        .frame()
        .try_into()
        .expect("unexpected native frame size")
}

#[unsafe(no_mangle)]
pub extern "C" fn bellwake_ticks(session: &Session) -> u32 {
    session.game.ticks()
}

#[unsafe(no_mangle)]
pub extern "C" fn bellwake_destroy(session: Box<Session>) {
    drop(session);
}
