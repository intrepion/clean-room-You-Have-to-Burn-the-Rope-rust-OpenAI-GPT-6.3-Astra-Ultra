use bellwake_desktop::{
    Client,
    ui::{Choice, Panel, Ui, Viewport},
};
use std::time::{Duration, Instant};
use winit::{
    event::ElementState,
    keyboard::{Key, NamedKey},
};

fn press(client: &mut Client, key: NamedKey) {
    client.keyboard_input(Key::Named(key), ElementState::Pressed, false);
}

const ENABLED: &[&str] = &[
    "raw",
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
    Client::from_args(&[]).unwrap()
}

#[test]
fn every_enabled_ui_draws_a_live_timer_and_both_pause_menu_choices() {
    for &name in ENABLED {
        let ui = Ui::parse(name).unwrap();
        let mut renderer = ui.renderer(bellwake_desktop::ADAPTERS).unwrap().unwrap();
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
        let highlighted = draw(Panel::Hud {
            tenths: 1,
            hovered: true,
        });
        check_button_edges(name, &highlighted, None);
        let resume = draw(menu);
        let restart = draw(Panel::Menu {
            tenths: 1,
            selected: Choice::Restart,
        });
        check_button_edges(name, &resume, Some(Choice::Resume));
        check_button_edges(name, &restart, Some(Choice::Restart));
        assert!(idle == draw(hud), "{name} HUD did not recover after menu");
    }
}

// Compare painted edges with actual pointer behavior. Each toolkit
// expresses its layout differently, but the hit targets are shared.
fn check_button_edges(name: &str, pixels: &[u8], button: Option<Choice>) {
    let (stride, origin, x, y) = match button {
        None => (224, (16, 16), 124..220, 4..40),
        Some(Choice::Resume) => (320, (320, 162), 32..288, 88..132),
        Some(Choice::Restart) => (320, (320, 162), 32..288, 144..188),
    };
    for (px, py) in [
        (x.start, y.start),
        (x.end - 1, y.end - 1),
        (x.start - 1, y.start),
        (x.end, y.start),
        (x.start, y.start - 1),
        (x.start, y.end),
    ] {
        let i = (py * stride + px) * 4;
        let painted = pixels[i] > 230 && pixels[i + 1] > 180 && pixels[i + 2] < 130;
        let mut client = Client::new(None);
        client.ui = Ui::parse(name).unwrap();
        if button.is_some() {
            press(&mut client, NamedKey::ArrowRight);
            client.advance(100_000);
            press(&mut client, NamedKey::Escape);
        }
        client.press_at(Some(((px + origin.0) as f32, (py + origin.1) as f32)));
        let activated = match button {
            None => !client.playing(),
            Some(Choice::Resume) => client.playing() && client.game.ticks() == 6,
            Some(Choice::Restart) => client.playing() && client.game.ticks() == 0,
        };
        assert_eq!(
            painted,
            x.contains(&px) && y.contains(&py),
            "{name} at {px},{py}"
        );
        assert_eq!(activated, painted, "{name} at {px},{py}");
    }
}

#[test]
fn pausing_clears_held_keys_and_excludes_both_menu_and_unfocused_time() {
    let mut client = interactive();
    let start = Instant::now();
    press(&mut client, NamedKey::ArrowRight);
    client.begin_frame(start);
    client.begin_frame(start + Duration::from_millis(100));
    let position = client.game.position();
    press(&mut client, NamedKey::Escape);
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
    press(&mut client, NamedKey::Enter);
    client.begin_frame(start + Duration::from_secs(20));
    assert_eq!(client.game.ticks(), 6);
    client.begin_frame(start + Duration::from_millis(20100));
    assert_eq!(client.game.position(), position);
    assert_eq!(client.game.ticks(), 12);
    client.keyboard_input(Key::Character("p"), ElementState::Pressed, false);
    press(&mut client, NamedKey::ArrowDown);
    press(&mut client, NamedKey::Space);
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
fn none_leaves_the_pause_button_area_available_for_gameplay() {
    let mut client = Client::from_args(&["--ui", "none"]).unwrap();
    let start = client.game.position();
    press(&mut client, NamedKey::Escape);
    client.press_at(Some((188., 38.)));
    client.advance(16_667);
    assert!(client.playing());
    assert!(client.game.position().1 < start.1);
    assert_eq!(client.panel(), None);
}

#[test]
fn ui_benchmarks_exercise_both_choices_without_changing_the_game_replay() {
    let start = Instant::now();
    for &name in ENABLED {
        let mut baseline = Client::from_args(&["--bench", "240", "--ui", "none"]).unwrap();
        let mut client = Client::from_args(&["--bench", "240", "--ui", name]).unwrap();
        let mut menu = vec![];
        for frame in 0..270 {
            let now = start + Duration::from_millis(frame * 16);
            client.keyboard_input(Key::Character("p"), ElementState::Pressed, false);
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

#[test]
fn title_and_timer_agree_on_the_tenth_when_the_bell_rings() {
    let mut client = Client::from_args(&["--bench", "180"]).unwrap();
    let start = Instant::now();
    for frame in 0..210 {
        client.begin_frame(start + Duration::from_millis(frame * 16));
    }
    assert!(client.game.won());
    assert_eq!(client.game.ticks(), 167);
    assert_eq!(client.panel().unwrap().time(), "00:02.7");
    assert!(client.title().contains("2.7s"));
}

#[test]
fn restoring_focus_with_space_held_cannot_confirm_restart() {
    let mut client = interactive();
    press(&mut client, NamedKey::ArrowRight);
    client.advance(100_000);
    press(&mut client, NamedKey::Escape);
    press(&mut client, NamedKey::ArrowDown);
    client.focus(false);
    client.focus(true);
    client.keyboard_input(Key::Named(NamedKey::Space), ElementState::Pressed, true);
    assert_eq!(
        client.panel(),
        Some(Panel::Menu {
            tenths: 1,
            selected: Choice::Restart
        })
    );
    press(&mut client, NamedKey::Space);
    assert_eq!(client.game.ticks(), 0);
}

#[test]
fn inactive_or_paused_controls_cannot_steer_or_change_the_menu() {
    let mut client = interactive();
    client.press(0.2);
    client.focus(true); // A repeated focus event must preserve the active press.
    client.advance(16_667);
    assert!(client.game.position().0 < 50);
    client.release();
    press(&mut client, NamedKey::Escape);
    client.press(0.8);
    client.advance(100_000);
    assert_eq!(client.game.ticks(), 1);
    assert!(client.title().contains("Paused"));

    client.hover(Some((400., 320.)));
    let panel = Some(Panel::Menu {
        tenths: 0,
        selected: Choice::Restart,
    });
    assert_eq!(client.panel(), panel);
    client.focus(false);
    client.hover(Some((400., 260.)));
    client.press_at(Some((400., 320.)));
    press(&mut client, NamedKey::Enter);
    assert_eq!(client.panel(), panel);

    client.focus(true);
    press(&mut client, NamedKey::ArrowUp);
    press(&mut client, NamedKey::ArrowLeft);
    client.keyboard_input(Key::Named(NamedKey::Tab), ElementState::Released, false);
    assert!(matches!(
        client.panel(),
        Some(Panel::Menu {
            selected: Choice::Resume,
            ..
        })
    ));
    press(&mut client, NamedKey::Escape);
    client.keyboard_input(Key::Named(NamedKey::Escape), ElementState::Released, false);
    assert!(client.playing());
    assert_eq!(client.controls.sample(), 0);
    press(&mut client, NamedKey::Escape);
    client.keyboard_input(Key::Character("R"), ElementState::Pressed, false);
    assert_eq!(client.game.ticks(), 0);
}

#[test]
fn the_viewport_rejects_points_in_horizontal_bars() {
    let viewport = Viewport::fit(960, 700);
    assert_eq!(viewport.point(100., 79.), None);
    assert_eq!(viewport.point(100., 80.), Some((100., 0.)));
    assert_eq!(viewport.point(100., 620.), None);
}

#[cfg(feature = "gpui")]
#[test]
fn gpui_reproduces_the_raw_bitmap_panels() {
    let mut raw = Ui::Raw
        .renderer(bellwake_desktop::ADAPTERS)
        .unwrap()
        .unwrap();
    let mut gpui = Ui::Gpui
        .renderer(bellwake_desktop::ADAPTERS)
        .unwrap()
        .unwrap();
    for panel in [
        Panel::Hud {
            tenths: 0,
            hovered: false,
        },
        Panel::Hud {
            tenths: 1234,
            hovered: true,
        },
        Panel::Menu {
            tenths: 27,
            selected: Choice::Resume,
        },
        Panel::Menu {
            tenths: 27,
            selected: Choice::Restart,
        },
    ] {
        let reference = raw.paint(panel).unwrap();
        let actual = gpui.paint(panel).unwrap();
        assert!(reference == actual, "{panel:?} bitmap rendering diverged");
    }
}

#[test]
fn a_press_below_the_timer_still_jumps() {
    let mut client = interactive();
    let before = client.game.position();
    client.press_at(Some((150., 60.)));
    client.advance(16_667);
    assert!(client.game.position().1 < before.1);
}
