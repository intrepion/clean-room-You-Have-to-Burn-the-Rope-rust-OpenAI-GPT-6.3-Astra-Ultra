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
fn a_connect_reply_updates_the_status_without_restarting_the_run() {
    use std::{
        io::{Read, Write},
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
    stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 16\r\n\r\n{\"apiVersion\":1}").unwrap();
    while !client.title().contains("Online") {
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "server status stayed offline"
        );
        thread::sleep(Duration::from_millis(5));
    }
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
    assert!(bare.ui.renderer().unwrap().is_none());
}

#[test]
fn invalid_ui_selections_are_rejected() {
    use bellwake_desktop::Client;
    assert!(Client::from_args(&["--ui", "unknown"]).is_err());
    assert!(Client::from_args(&["--ui", "raw", "--ui", "none"]).is_err());
    assert!(Client::from_args(&["--ui"]).is_err());
}
