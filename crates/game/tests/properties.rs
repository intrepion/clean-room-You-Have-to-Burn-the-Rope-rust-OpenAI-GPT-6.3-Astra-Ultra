use bellwake_game::{Game, JUMP, LEFT, RESTART};
use proptest::{prelude::*, test_runner::RngSeed};

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 48,
        rng_seed: RngSeed::Fixed(0xbe11_0060),
        // The fixed seed reproduces failures, including their shrunk inputs.
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn changing_display_cadence_preserves_gameplay_and_pixels(
        events in prop::collection::vec((any::<u8>(), 0..=300_000u32, 0..=300_000u32, any::<bool>()), 1..64),
    ) {
        let mut coarse = Game::new();
        let mut split = Game::new();
        for (buttons, first_us, second_us, pause) in events {
            for game in [&mut coarse, &mut split] {
                if pause {
                    game.pause();
                }
                // Deliver button edges at the same instant, including restart
                // which discards the elapsed time of its own callback.
                game.advance(0, buttons);
            }
            coarse.advance(first_us + second_us, buttons);
            split.advance(first_us, buttons);
            split.advance(second_us, buttons);
            prop_assert_eq!(coarse.position(), split.position());
            prop_assert_eq!(coarse.ticks(), split.ticks());
            prop_assert_eq!(coarse.won(), split.won());
        }
        prop_assert!(coarse.frame() == split.frame());
    }

    #[test]
    fn restarting_always_grants_a_fresh_sixty_tick_second(
        previous_us in 0..=1_000_000u32,
        jump_held_us in 0..=999_999u32,
    ) {
        let mut game = Game::new();
        game.advance(previous_us, LEFT);
        game.advance(0, RESTART);
        game.advance(jump_held_us, JUMP);
        game.advance(999_999 - jump_held_us, 0);
        prop_assert_eq!(game.ticks(), 59);
        game.advance(1, 0);
        prop_assert_eq!(game.ticks(), 60);
        prop_assert_eq!(game.position(), (50, 215));
    }
}
