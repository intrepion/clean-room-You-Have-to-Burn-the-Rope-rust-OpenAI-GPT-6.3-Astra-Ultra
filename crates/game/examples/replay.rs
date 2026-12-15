//! The companion to web/compare.mjs. Guard equivalence separately from timing.
use bellwake_game::{Game, REPLAY_TICKS, replay_input};
use std::{hint::black_box, time::Instant};

fn main() {
    let samples = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "31".to_string())
        .parse::<usize>()
        .expect("positive sample count");
    let inputs = (0..REPLAY_TICKS).map(replay_input).collect::<Vec<_>>();
    let mut game = Game::new();
    let mut hash = 2166136261u32;
    let mut finish = 0;
    for &input in &inputs {
        game.advance(16_667, input);
        for byte in game.frame() {
            hash = (hash ^ u32::from(*byte)).wrapping_mul(16777619);
        }
        if game.won() {
            finish = game.ticks();
        }
    }
    assert_eq!(finish, 167);
    assert_eq!(game.ticks(), 0);
    let mut times = Vec::with_capacity(samples);
    for i in 0..samples + 5 {
        let start = Instant::now();
        for &input in &inputs {
            game.advance(16_667, input);
            black_box(game.frame());
        }
        let us = start.elapsed().as_secs_f64() * 1e6 / inputs.len() as f64;
        if i >= 5 {
            times.push(us);
        }
    }
    times.sort_by(f64::total_cmp);
    let median = times[samples / 2];
    println!(
        r#"{{"inputs":{inputs:?},"finishTicks":{finish},"medianUs":{median},"pixelHash":{hash}}}"#
    );
}
