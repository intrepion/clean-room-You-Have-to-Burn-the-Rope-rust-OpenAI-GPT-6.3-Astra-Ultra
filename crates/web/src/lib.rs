//! One game per WebAssembly instance. No JS glue or allocator calls across the ABI.
use bellwake_game::Game;
use std::cell::RefCell;

thread_local! {
    static GAME: RefCell<Game> = RefCell::new(Game::new());
}

#[unsafe(no_mangle)]
pub extern "C" fn advance(micros: u32, input: u8) {
    GAME.with_borrow_mut(|game| game.advance(micros, input));
}

/// Borrow the pixels until the next call. Refresh the JS view if memory grows.
#[unsafe(no_mangle)]
pub extern "C" fn frame() -> *const u8 {
    GAME.with_borrow_mut(|game| game.frame().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn ticks() -> u32 {
    GAME.with_borrow(Game::ticks)
}

#[unsafe(no_mangle)]
pub extern "C" fn won() -> bool {
    GAME.with_borrow(Game::won)
}

#[unsafe(no_mangle)]
pub extern "C" fn pause() {
    GAME.with_borrow_mut(Game::pause);
}

#[unsafe(no_mangle)]
pub extern "C" fn width() -> usize {
    bellwake_game::WIDTH
}

#[unsafe(no_mangle)]
pub extern "C" fn height() -> usize {
    bellwake_game::HEIGHT
}
