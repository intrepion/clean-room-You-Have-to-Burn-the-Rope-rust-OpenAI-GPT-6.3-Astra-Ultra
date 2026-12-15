#![cfg(any(
    feature = "egui",
    feature = "iced",
    feature = "slint",
    feature = "gpui"
))]

use bellwake_desktop::{
    Client,
    ui::{Choice, Panel, Ui, Viewport},
};
use std::time::{Duration, Instant};

const ENABLED: &[&str] = &[
    #[cfg(feature = "egui")]
    "egui",
    #[cfg(feature = "gpui")]
    "gpui",
    #[cfg(feature = "iced")]
    "iced",
    #[cfg(feature = "slint")]
    "slint",
];

fn interactive() -> Client {
    Client::from_args(&["--ui", ENABLED[0]]).unwrap()
}

#[test]
fn every_enabled_ui_draws_a_live_timer_and_both_pause_menu_choices() {
    for &name in ENABLED {
        let ui = Ui::parse(name).unwrap();
        let mut renderer = ui.renderer().unwrap().unwrap();
        let hud = Panel::Hud {
            tenths: 0,
            hovered: false,
        };
        let menu = Panel::Menu {
            tenths: 1,
            selected: Choice::Resume,
        };
        let mut draw = |panel: Panel| {
            let pixels = renderer.paint(panel).unwrap();
            let (w, h) = panel.size();
            assert_eq!(pixels.len(), w * h * 4, "{name}");
            assert!(
                pixels.as_chunks::<4>().0.iter().all(|px| px[3] == 255),
                "{name} transparent panel"
            );
            pixels.to_vec()
        };
        let idle = draw(hud);
        let running = draw(Panel::Hud {
            tenths: 1,
            hovered: false,
        });
        assert!(idle != running, "{name} timer did not change");
        let resume = draw(menu);
        let restart = draw(Panel::Menu {
            tenths: 1,
            selected: Choice::Restart,
        });
        let gold = |pixels: &[u8], y: usize| {
            let index: usize = (y * 320 + 40) * 4;
            pixels[index] > 230 && pixels[index + 1] > 180 && pixels[index + 2] < 130
        };
        assert!(gold(&resume, 100) && !gold(&resume, 160), "{name} resume");
        assert!(
            !gold(&restart, 100) && gold(&restart, 160),
            "{name} restart"
        );
        assert!(idle == draw(hud), "{name} HUD did not recover after menu");
    }
}

#[test]
fn pausing_clears_held_keys_and_excludes_both_menu_and_unfocused_time() {
    let mut client = interactive();
    let start = Instant::now();
    client.key("right", true);
    client.begin_frame(start);
    client.begin_frame(start + Duration::from_millis(100));
    let position = client.game.position();
    client.key("escape", true);
    assert_eq!(
        client.panel(),
        Some(Panel::Menu {
            tenths: 1,
            selected: Choice::Resume
        })
    );
    client.focus(false);
    client.focus(true);
    client.begin_frame(start + Duration::from_secs(15));
    client.key("enter", true);
    client.begin_frame(start + Duration::from_secs(20));
    assert_eq!(client.game.ticks(), 6);
    client.begin_frame(start + Duration::from_millis(20100));
    assert_eq!(client.game.position(), position);
    assert_eq!(client.game.ticks(), 12);
    client.key("p", true);
    client.key("down", true);
    client.key("space", true);
    assert_eq!(client.game.ticks(), 0);
    assert_eq!(
        client.panel(),
        Some(Panel::Hud {
            tenths: 0,
            hovered: false
        })
    );
}

#[test]
fn pointer_maps_through_letterboxing_and_panel_clicks_never_jump() {
    let mut client = interactive();
    // Half scale with 100px of letterboxing on each side.
    let window = Viewport::fit(680, 270);
    client.press_at(window.point(50., 15.)); // letterbox
    client.press_at(window.point(135., 19.)); // timer
    client.advance(100_000);
    assert_eq!(client.game.ticks(), 0);
    let pause = window.point(191., 19.);
    client.hover(pause);
    assert_eq!(
        client.panel(),
        Some(Panel::Hud {
            tenths: 0,
            hovered: true
        })
    );
    client.press_at(pause);
    client.press_at(window.point(105., 170.));
    assert_eq!(
        client.panel(),
        Some(Panel::Menu {
            tenths: 0,
            selected: Choice::Resume
        })
    );
    client.press_at(window.point(340., 137.));
    client.advance(100_000);
    assert_eq!(client.game.ticks(), 0);
    client.press_at(window.point(500., 150.));
    client.advance(100_000);
    assert_eq!(client.game.ticks(), 6);
    client.press_at(pause);
    client.press_at(window.point(340., 165.));
    assert_eq!(client.game.ticks(), 0);
}

#[test]
fn ui_benchmarks_exercise_both_choices_without_changing_the_game_replay() {
    let start = Instant::now();
    for &name in ENABLED {
        let mut baseline = Client::from_args(&["--bench", "240"]).unwrap();
        let mut client = Client::from_args(&["--bench", "240", "--ui", name]).unwrap();
        let mut menu = vec![];
        for frame in 0..270 {
            let now = start + Duration::from_millis(frame * 16);
            client.key("p", true);
            client.press_at(Some((160., 30.)));
            assert!(client.begin_frame(now).is_none());
            assert!(baseline.begin_frame(now).is_none());
            assert_eq!(baseline.panel(), None);
            assert!(
                baseline.game.frame() == client.game.frame(),
                "game diverged at {frame} with {name}"
            );
            if let Some(Panel::Menu { selected, .. }) = client.panel() {
                menu.push(selected);
            }
        }
        menu.dedup();
        assert_eq!(menu, [Choice::Resume, Choice::Restart]);
        assert_eq!(client.game.ticks(), 0);
    }
}
