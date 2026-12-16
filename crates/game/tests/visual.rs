//! Pixel baselines from the original Bellwake scene. Set BELLWAKE_FRAME_DIR
//! to an output directory to inspect the actual frames before changing a hash.
use bellwake_game::{Game, HEIGHT, LEFT, REPLAY_TICKS, WIDTH, replay_input};
use std::{env, fs, path::PathBuf};

fn check_frame(game: &mut Game, scene: &str, expected: u64) {
    let pixels = game.frame();
    if let Some(dir) = env::var_os("BELLWAKE_FRAME_DIR").map(PathBuf::from) {
        fs::create_dir_all(&dir).unwrap();
        let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
        for pixel in pixels.as_chunks::<4>().0 {
            ppm.extend_from_slice(&pixel[..3]);
        }
        fs::write(dir.join(format!("{scene}.ppm")), ppm).unwrap();
    }
    // FNV-1a over every RGBA byte, including alpha.
    let actual = pixels.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    });
    assert!(
        actual == expected,
        "{scene} frame changed, expected {expected:016x}, got {actual:016x}. \
         Set BELLWAKE_FRAME_DIR to inspect the rendered image."
    );
}

#[test]
fn the_keepers_journey_matches_the_reviewed_frames() {
    let mut game = Game::default();
    let mut tick = 0;
    for (end, scene, hash) in [
        (0, "sleeping", 0xbc26bb5bf8cd07d7),
        (4, "walking", 0x9840d02e968bfb37),
        (31, "jumping", 0x37e7666e916ab264),
        (167, "bell-contact", 0x8398683ecb5a2123),
        (180, "rising-banner", 0xb40bc43ead225a35),
        (212, "celebrating", 0x15fb030ebedaffc1),
        (268, "awake", 0xd1c858c0f148959d),
    ] {
        while tick < end {
            // Let the bell come to rest instead of restarting the replay.
            let input = if tick < REPLAY_TICKS - 1 {
                replay_input(tick)
            } else {
                0
            };
            game.advance(16_667, input);
            tick += 1;
        }
        check_frame(&mut game, scene, hash);
    }
}

#[test]
fn the_keeper_faces_left_at_the_edge_of_the_scene() {
    let mut game = Game::new();
    game.advance(666_667, LEFT);
    check_frame(&mut game, "left-edge", 0xd5e1db4d214b9618);
}
