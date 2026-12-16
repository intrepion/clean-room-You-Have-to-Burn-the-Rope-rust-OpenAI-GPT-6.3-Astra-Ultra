use bellwake_desktop::Controls;

#[test]
fn either_held_movement_binding_stays_active_when_the_other_is_released() {
    let mut keys = Controls::default();
    keys.key("left", true);
    keys.key("a", true);
    keys.key("left", false);
    assert_eq!(keys.sample(), 1);
    keys.key("a", false);
    assert_eq!(keys.sample(), 0);
}

#[test]
fn a_short_jump_reaches_the_next_frame_and_focus_loss_clears_keys() {
    let mut keys = Controls::default();
    keys.key("D", true);
    keys.key("space", true);
    keys.key("space", false);
    assert_eq!(keys.sample(), 6);
    assert_eq!(keys.sample(), 2);
    keys.key("r", true);
    keys.clear();
    assert_eq!(keys.sample(), 0);
}

#[test]
fn an_unreachable_server_leaves_local_play_enabled() {
    let mut client = bellwake_desktop::Client::new(Some("http://127.0.0.1:0"));
    client.controls.key("right", true);
    client.advance(16_667);
    assert!(client.title().contains("Offline"));
    assert_eq!(client.game.ticks(), 1);
}

#[test]
fn only_supported_connect_replies_mark_the_running_client_online() {
    for (status, body, expected) in [
        ("200 OK", r#"{"apiVersion":1}"#, true),
        ("200 OK", r#"{"apiVersion":2}"#, false),
        ("200 OK", "{", false),
        ("302 Found", r#"{"apiVersion":1}"#, false),
    ] {
        check_discovery(status, body, expected);
    }
}

fn check_discovery(status: &str, body: &str, expected: bool) {
    use std::{
        io::{ErrorKind, Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut client =
        bellwake_desktop::Client::new(Some(&format!("http://{}/", listener.local_addr().unwrap())));
    client.controls.key("right", true);
    client.advance(100_000);
    assert_eq!(client.game.ticks(), 6);
    let start = Instant::now();
    let mut stream = loop {
        if let Ok((stream, _)) = listener.accept() {
            break stream;
        }
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "no discovery request"
        );
        thread::sleep(Duration::from_millis(5));
    };
    // On Windows the stream inherits the listener's nonblocking mode.
    // Only accept needs polling. Let reads wait up to the timeout below.
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    let mut request = String::new();
    while !request.ends_with("\r\n\r\n{}") {
        let mut buffer = [0; 512];
        let count = stream.read(&mut buffer).unwrap();
        assert!(count > 0);
        request.push_str(std::str::from_utf8(&buffer[..count]).unwrap());
    }
    assert!(request.starts_with("POST /bellwake.v1.GameService/GetCapabilities "));
    assert!(
        request
            .to_ascii_lowercase()
            .contains("connect-protocol-version: 1\r\n")
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).unwrap();
    // Rejecting a redirect can close the socket with unread body bytes.
    // In that case the server may see a reset instead of EOF.
    match stream.read(&mut [0]) {
        Ok(0) => {}
        Err(e) if status == "302 Found" && e.kind() == ErrorKind::ConnectionReset => {}
        other => panic!("unexpected connection close for {status}: {other:?}"),
    }
    let deadline = Instant::now()
        + if expected {
            Duration::from_secs(2)
        } else {
            Duration::from_millis(50)
        };
    while !client.title().contains("Online") && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        client.title().contains("Online"),
        expected,
        "{status}, {body}"
    );
    assert_eq!(client.game.ticks(), 6);
}

#[test]
fn benchmark_plays_one_reproducible_run_then_reports_exactly_the_measured_intervals() {
    use std::time::{Duration, Instant};
    let mut client = bellwake_desktop::Client::from_args(&["--bench", "180"]).unwrap();
    let start = Instant::now();
    for frame in 0..210 {
        assert!(
            client
                .begin_frame(start + Duration::from_millis(frame * 10))
                .is_none()
        );
    }
    assert!(client.game.won());
    let report = client
        .begin_frame(start + Duration::from_millis(2100))
        .unwrap();
    assert!(report.contains("frames=180 "));
    assert!(report.contains("p50_ms=10.000 "));
    assert!(report.contains("p95_ms=10.000 "));
    assert!(report.contains("cpu_ms_per_frame="));
}

#[test]
fn losing_focus_pauses_the_run_until_the_first_new_frame() {
    use std::time::{Duration, Instant};
    let mut client = bellwake_desktop::Client::new(None);
    let start = Instant::now();
    client.controls.key("right", true);
    client.begin_frame(start);
    client.begin_frame(start + Duration::from_millis(100));
    let before = client.game.position();
    client.focus(false);
    client.begin_frame(start + Duration::from_secs(5));
    client.focus(true);
    client.begin_frame(start + Duration::from_secs(10));
    assert_eq!(client.game.ticks(), 6);
    client.begin_frame(start + Duration::from_millis(10_100));
    assert_eq!(client.game.position(), before);
}

#[test]
fn active_frame_delays_count_in_full_even_at_low_or_fractional_frame_rates() {
    use std::time::{Duration, Instant};
    let mut client = bellwake_desktop::Client::new(None);
    let start = Instant::now();
    client.controls.key("right", true);
    client.begin_frame(start);
    client.begin_frame(start + Duration::from_millis(250));
    assert_eq!(client.game.ticks(), 15);
    client.controls.key("right", false);
    for frame in 1..=60 {
        client.begin_frame(
            start + Duration::from_millis(250) + Duration::from_secs_f64(frame as f64 / 60.),
        );
    }
    assert_eq!(client.game.ticks(), 75);
}

#[test]
fn the_pointer_can_clear_all_four_gaps_and_restart_without_a_keyboard() {
    let mut client = bellwake_desktop::Client::new(None);
    for _ in 0..4 {
        client.press(0.8);
        for _ in 0..40 {
            client.advance(16_667);
        }
        client.release();
        client.advance(16_667);
    }
    client.press(0.5);
    client.advance(100_000);
    client.release();
    assert!(client.game.won());
    client.press(0.5);
    client.advance(16_667);
    assert_eq!(client.game.ticks(), 0);
}

#[test]
fn raw_is_the_default_for_play_and_benchmarks() {
    use bellwake_desktop::{
        Client,
        ui::{Panel, Ui},
    };
    assert_eq!(Ui::default(), Ui::Raw);
    for client in [
        Client::new(None),
        Client::from_args(&[]).unwrap(),
        Client::from_args(&["--ui", "raw"]).unwrap(),
        Client::from_args(&["--bench", "240"]).unwrap(),
        Client::from_args(&["--bench", "240", "--ui", "raw"]).unwrap(),
    ] {
        assert_eq!(client.ui, Ui::Raw);
        assert_eq!(
            client.panel(),
            Some(Panel::Hud {
                tenths: 0,
                hovered: false,
            })
        );
    }
}

#[test]
fn explicit_none_disables_the_overlay() {
    use bellwake_desktop::{Client, ui::Ui};
    let bare = Client::from_args(&["--ui", "none"]).unwrap();
    assert_eq!(bare.ui, Ui::None);
    assert_eq!(bare.panel(), None);
    assert!(
        bare.ui
            .renderer(bellwake_desktop::ADAPTERS)
            .unwrap()
            .is_none()
    );
}

#[test]
fn invalid_ui_selections_are_rejected() {
    use bellwake_desktop::Client;
    assert!(Client::from_args(&["--ui", "unknown"]).is_err());
    assert!(Client::from_args(&["--ui", "raw", "--ui", "none"]).is_err());
    assert!(Client::from_args(&["--ui"]).is_err());
}

#[test]
fn headless_check_exercises_the_default_overlay_and_a_complete_replay() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_bellwake"))
        .arg("--verify-replay")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let summary = String::from_utf8(output.stdout).unwrap();
    assert!(summary.contains("ui=raw frames=240 finish_ticks=167 reset_ticks=0"));
    assert!(summary.contains("ui_updates=30"));
    assert!(summary.contains("pixel_hash="));
}

#[test]
fn held_jump_is_not_retriggered_by_repeat_or_an_unbound_key() {
    let mut keys = Controls::default();
    keys.key("W", true);
    assert_eq!(keys.sample(), 4);
    keys.key("W", true);
    keys.key("W", false);
    keys.key("unbound", true);
    assert_eq!(keys.sample(), 0);
}

#[test]
fn invalid_benchmark_requests_never_open_a_window() {
    for args in [
        &["--bench", "0"][..],
        &["--bench", "-1"],
        &["--bench", "1000001"],
        &["--bench", "240", "--bench", "480"],
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_bellwake"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Usage: bellwake"));
    }
}

#[test]
fn timed_replay_ignores_live_input_focus_and_pause_actions() {
    use bellwake_desktop::{
        Client,
        ui::{Panel, Ui},
    };
    let mut client = Client::from_args(&["--bench", "240"]).unwrap();
    client.hover(Some((180., 20.)));
    client.press(0.2);
    client.focus(false);
    assert!(client.playing());
    assert_eq!(client.controls.sample(), 0);
    assert_eq!(
        client.panel(),
        Some(Panel::Hud {
            tenths: 0,
            hovered: false
        })
    );
    assert!(Ui::Raw.renderer(&[]).is_err());
}
