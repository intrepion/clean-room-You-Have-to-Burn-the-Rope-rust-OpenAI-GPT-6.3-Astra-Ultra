use bellwake_game::{Game, JUMP, LEFT, RESTART, RIGHT};

#[test]
fn a_run_starts_on_the_first_move() {
    let mut game = Game::new();
    let start = game.position();
    game.advance(100_000, 0);
    assert_eq!(game.ticks(), 0);
    game.advance(100_000, RIGHT);
    assert_eq!(game.ticks(), 6);
    assert!(game.position().0 > start.0);
}

fn step(game: &mut Game, count: u32, input: u8) {
    for _ in 0..count {
        game.advance(16_667, input);
    }
}

#[test]
fn a_fall_respawns_the_keeper_without_resetting_the_clock() {
    let mut game = Game::new();
    let start = game.position();
    step(&mut game, 32, RIGHT);
    step(&mut game, 40, 0);
    assert_eq!(game.position(), start);
    assert_eq!(game.ticks(), 72);
}

#[test]
fn running_under_an_island_cannot_pull_the_keeper_up_onto_it() {
    let mut game = Game::new();
    step(&mut game, 45, RIGHT);
    assert_eq!(game.position(), (151, 290));
    step(&mut game, 1, RIGHT);
    assert_eq!(game.position(), (50, 215));
    assert_eq!(game.ticks(), 46);
}

#[test]
fn jumping_after_stepping_off_a_ledge_has_a_brief_grace_period() {
    // The Keeper steps off the first ledge on tick 22.
    for (press, rises) in [(25, true), (26, false)] {
        let mut game = Game::new();
        step(&mut game, press - 1, RIGHT);
        let height = game.position().1;
        step(&mut game, 1, JUMP);
        assert_eq!(game.position().1 < height, rises, "jump on tick {press}");
    }
}

#[test]
fn a_quick_jump_between_ticks_is_preserved_but_focus_loss_clears_it() {
    let mut game = Game::new();
    game.advance(0, JUMP);
    game.advance(0, 0);
    game.pause();
    step(&mut game, 1, 0);
    assert_eq!(game.ticks(), 0);
    game.advance(0, JUMP);
    step(&mut game, 2, LEFT);
    let (x, y) = game.position();
    assert!(x < 50 && y < 210);
    step(&mut game, 50, JUMP);
    assert_eq!(game.position().1, 215, "holding jump never auto repeats");
}

#[test]
fn the_bell_stops_the_clock_until_restart() {
    let mut game = Game::new();
    step(&mut game, 12, RIGHT);
    for y in [188, 161, 134, 107] {
        step(&mut game, 1, RIGHT | JUMP);
        step(&mut game, 35, RIGHT);
        assert_eq!(game.position().1, y);
    }
    step(&mut game, 8, RIGHT);
    assert!(!game.won());
    step(&mut game, 5, JUMP);
    assert!(game.won());
    let time = game.ticks();
    step(&mut game, 60, LEFT);
    assert_eq!(game.ticks(), time);
    game.advance(0, RESTART);
    assert_eq!(
        (game.position(), game.ticks(), game.won()),
        ((50, 215), 0, false)
    );
}

#[test]
fn walking_past_the_bell_keeps_the_keeper_on_the_last_island() {
    let mut game = Game::new();
    for tick in 0..156 {
        game.advance(16_667, bellwake_game::replay_input(tick));
    }
    game.advance(1_000_000, RIGHT);
    assert_eq!(game.position(), (474, 107));
    assert!(!game.won());
}

#[test]
fn each_frame_is_an_opaque_rgba_scene_that_tracks_the_keeper() {
    let mut game = Game::new();
    let frame = game.frame().to_owned();
    assert_eq!(frame.len(), 480 * 270 * 4);
    assert!(frame.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    step(&mut game, 10, RIGHT);
    let keeper = (210 * 480 + 50) * 4;
    assert_ne!(frame[keeper..keeper + 4], game.frame()[keeper..keeper + 4]);
}

#[test]
fn releasing_the_direction_stops_the_walking_pose_immediately() {
    let mut game = Game::new();
    step(&mut game, 4, RIGHT);
    let walking = game.frame().to_owned();
    game.advance(0, 0);
    assert!(game.frame() != walking);
}

#[test]
fn the_benchmark_replay_finishes_then_restarts_every_four_seconds() {
    let mut game = Game::new();
    for tick in 0..480 {
        step(&mut game, 1, bellwake_game::replay_input(tick));
        match tick % 240 {
            169 => assert!(game.won()),
            239 => assert_eq!(game.ticks(), 0),
            _ => {}
        }
    }
}

#[test]
fn the_sky_moves_before_play_and_the_whale_wakes_after_the_finish() {
    let mut game = Game::new();
    fn sky(game: &mut Game) -> Vec<u8> {
        game.frame()[480 * 4 * 30..480 * 4 * 125].to_owned()
    }
    let initial = sky(&mut game);
    step(&mut game, 45, 0);
    assert!(sky(&mut game) != initial);
    assert_eq!(game.ticks(), 0);
    for tick in 0..170 {
        step(&mut game, 1, bellwake_game::replay_input(tick));
    }
    let end = sky(&mut game);
    step(&mut game, 60, 0);
    assert!(sky(&mut game) != end);
}

#[test]
fn a_jump_pressed_just_before_landing_is_buffered_for_six_ticks() {
    // The first landing occurs on tick 47. Tick 48 is the first chance
    // to jump again, so an input on 43 still counts and one on 42 expired.
    for (press, expected_y) in [(42, 188), (43, 183)] {
        let mut game = Game::new();
        step(&mut game, 12, RIGHT);
        step(&mut game, 1, RIGHT | JUMP);
        step(&mut game, press - 14, RIGHT);
        step(&mut game, 1, RIGHT | JUMP);
        step(&mut game, 48 - press, RIGHT);
        assert_eq!(game.position().1, expected_y, "jump on tick {press}");
    }
}

#[test]
fn the_keeper_lands_after_ringing_the_bell_and_the_finish_time_stays_fixed() {
    let mut game = Game::new();
    for tick in 0..225 {
        step(&mut game, 1, bellwake_game::replay_input(tick));
    }
    assert_eq!((game.position().1, game.ticks()), (107, 167));
}

#[test]
fn restart_reuses_the_pixel_buffer_for_native_and_web_clients() {
    let mut game = Game::new();
    let pixels = game.frame().as_ptr();
    game.advance(0, RESTART);
    assert_eq!(game.frame().as_ptr(), pixels);
}

#[test]
fn holding_restart_does_not_reset_the_next_run_each_frame() {
    let mut game = Game::new();
    game.advance(100_000, LEFT);
    game.advance(100_000, RIGHT | RESTART);
    assert_eq!(game.ticks(), 0);
    game.advance(100_000, RIGHT | RESTART);
    assert_eq!(game.ticks(), 6);
    assert!(game.position().0 > 50);
}

#[test]
fn the_finish_displays_a_result_over_the_lower_clouds_on_every_client() {
    let mut game = Game::new();
    let lower_center = |game: &mut Game| {
        game.frame()
            .as_chunks::<{ 480 * 4 }>()
            .0
            .iter()
            .skip(207)
            .take(30)
            .flat_map(|row| &row[185 * 4..295 * 4])
            .copied()
            .collect::<Vec<_>>()
    };
    let before = lower_center(&mut game);
    for tick in 0..215 {
        step(&mut game, 1, bellwake_game::replay_input(tick));
    }
    assert!(lower_center(&mut game) != before);
    game.advance(0, RESTART);
    assert!(lower_center(&mut game) == before);
}
