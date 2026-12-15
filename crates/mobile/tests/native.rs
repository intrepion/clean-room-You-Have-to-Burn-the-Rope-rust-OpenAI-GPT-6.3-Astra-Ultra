use bellwake_mobile::*;

#[test]
fn new_native_run_has_an_idle_clock() {
    let game = bellwake_create();
    assert_eq!(bellwake_ticks(&game), 0);
    bellwake_destroy(game);
}

#[test]
fn display_timestamps_advance_clock_only_by_their_difference() {
    let mut game = bellwake_create();
    bellwake_buttons(&mut game, 2);
    bellwake_step(&mut game, 5_000_000);
    bellwake_step(&mut game, 5_050_000);
    assert_eq!(bellwake_ticks(&game), 3);
}

#[test]
fn focus_loss_drops_pending_input_and_background_time() {
    let mut game = bellwake_create();
    bellwake_step(&mut game, 0);
    bellwake_buttons(&mut game, 6);
    bellwake_pause(&mut game);
    bellwake_step(&mut game, 10_000_000);
    bellwake_step(&mut game, 10_050_000);
    assert_eq!(bellwake_ticks(&game), 0);

    // A complete tap between display frames still starts a run.
    bellwake_buttons(&mut game, 4);
    bellwake_buttons(&mut game, 0);
    bellwake_step(&mut game, 10_100_000);
    bellwake_pause(&mut game);
    bellwake_step(&mut game, 20_000_000);
    assert_eq!(bellwake_ticks(&game), 3);

    bellwake_buttons(&mut game, 8);
    assert_eq!(bellwake_ticks(&game), 0);
}

#[test]
fn the_native_surface_exposes_one_opaque_rgba_scene() {
    let mut game = bellwake_create();
    let scene: &[u8; 480 * 270 * 4] = bellwake_pixels(&mut game);
    let (pixels, _) = scene.as_chunks::<4>();
    assert!(pixels.iter().all(|color| color[3] == 255));
    assert!(pixels.iter().any(|color| color != &pixels[0]));
}
