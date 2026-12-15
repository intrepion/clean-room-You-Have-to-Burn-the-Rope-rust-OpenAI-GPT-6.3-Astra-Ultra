//! Bellwake desktop controls, timing and optional UI.
pub mod ui;
#[cfg(feature = "wgpu")]
mod winit;
use ui::{Action, Choice, Panel, Ui};
#[cfg(feature = "wgpu")]
pub use winit::run;

use bellwake_game::{Game, JUMP, LEFT, RESTART, RIGHT};
use cpu_time::ProcessTime;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
const KEYS: [(&str, u8); 8] = [
    ("a", LEFT),
    ("left", LEFT),
    ("d", RIGHT),
    ("right", RIGHT),
    ("w", JUMP),
    ("up", JUMP),
    ("space", JUMP),
    ("r", RESTART),
];

#[derive(Default)]
pub struct Controls {
    held: [bool; KEYS.len()],
    taps: u8,
    pointer: u8,
}

impl Controls {
    pub fn key(&mut self, key: &str, down: bool) {
        if let Some(i) = KEYS
            .iter()
            .position(|(name, _)| name.eq_ignore_ascii_case(key))
        {
            if down && !self.held[i] {
                // Preserve short jump/restart presses between redraws.
                self.taps |= KEYS[i].1 & (JUMP | RESTART);
            }
            self.held[i] = down;
        }
    }

    pub fn sample(&mut self) -> u8 {
        let mut bits = self.pointer | std::mem::take(&mut self.taps);
        for ((_, action), held) in KEYS.into_iter().zip(self.held) {
            if held {
                bits |= action;
            }
        }
        bits
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

pub struct Client {
    pub ui: Ui,
    pub game: Game,
    pub controls: Controls,
    online: Arc<AtomicBool>,
    previous: Option<Instant>,
    submicro: Duration,
    active: bool,
    menu: Option<Choice>,
    hovered: bool,
    title_at: Option<Instant>,
    benchmark: Option<Benchmark>,
}

struct Benchmark {
    warmup: usize,
    frames: usize,
    cpu: Option<ProcessTime>,
    intervals: Vec<Duration>,
}

impl Client {
    pub fn launch(default_ui: Ui) -> Result<Self, &'static str> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        Self::parse(
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
            default_ui,
        )
    }

    pub fn from_args(args: &[&str]) -> Result<Self, &'static str> {
        Self::parse(args, Ui::None)
    }

    fn parse(args: &[&str], default_ui: Ui) -> Result<Self, &'static str> {
        let mut ui = None;
        let mut benchmark = None;
        for pair in args.chunks(2) {
            match pair {
                ["--ui", name] if ui.is_none() => ui = Some(Ui::parse(name)?),
                ["--bench", n]
                    if benchmark.is_none()
                        && let Ok(frames @ 1..=1_000_000) = n.parse::<usize>() =>
                {
                    benchmark = Some(Benchmark {
                        warmup: 30,
                        frames,
                        cpu: None,
                        intervals: Vec::with_capacity(frames),
                    });
                }
                _ => {
                    return Err(
                        "Usage: bellwake [--ui none|gpui|egui|slint|iced] [--bench FRAMES (1 through 1000000)]",
                    );
                }
            }
        }
        let server = if benchmark.is_none() {
            std::env::var("BELLWAKE_SERVER").ok()
        } else {
            None
        };
        let mut client = Self::new(server.as_deref());
        client.ui = ui.unwrap_or(default_ui);
        client.benchmark = benchmark;
        Ok(client)
    }

    pub fn new(server: Option<&str>) -> Self {
        let online = Arc::new(AtomicBool::new(false));
        if let Some(base) = server.filter(|s| !s.is_empty()) {
            let url = format!(
                "{}/bellwake.v1.GameService/GetCapabilities",
                base.trim_end_matches('/')
            );
            let status = online.clone();
            std::thread::spawn(move || {
                let response = ureq::post(&url)
                    .config()
                    .timeout_global(Some(Duration::from_secs(3)))
                    .max_redirects(0)
                    .build()
                    .header("Connect-Protocol-Version", "1")
                    .header("Content-Type", "application/json")
                    .send("{}");
                if let Ok(mut response) = response
                    && response.status().is_success()
                    && let Ok(body) = response
                        .body_mut()
                        .with_config()
                        .limit(4096)
                        .read_json::<serde_json::Value>()
                    && body["apiVersion"] == 1
                {
                    status.store(true, Ordering::Relaxed);
                }
            });
        }
        Self {
            ui: Ui::None,
            game: Game::new(),
            controls: Controls::default(),
            online,
            previous: None,
            submicro: Duration::ZERO,
            benchmark: None,
            active: true,
            menu: None,
            hovered: false,
            title_at: None,
        }
    }

    pub fn focus(&mut self, active: bool) {
        if self.benchmark.is_none() && self.active != active {
            self.active = active;
            self.reset_input();
        }
    }

    fn reset_input(&mut self) {
        self.previous = None;
        self.title_at = None;
        self.hovered = false;
        self.controls.clear();
        self.game.pause();
    }

    pub fn playing(&self) -> bool {
        self.active && self.menu.is_none()
    }

    pub fn panel(&self) -> Option<Panel> {
        if self.ui == Ui::None {
            return None;
        }
        let tenths = self.game.ticks() / 6;
        // Exercise the menu after the bell on each replay. The benchmark
        // keeps advancing exactly the same simulation underneath every UI.
        let selection =
            self.benchmark
                .as_ref()
                .map_or(self.menu, |bench| match bench.intervals.len() % 240 {
                    180..=209 => Some(Choice::Resume),
                    210..=238 => Some(Choice::Restart),
                    _ => None,
                });
        Some(match selection {
            Some(selected) => Panel::Menu { tenths, selected },
            None => Panel::Hud {
                tenths,
                hovered: self.hovered,
            },
        })
    }

    fn pause(&mut self) {
        self.menu = Some(Choice::Resume);
        self.reset_input();
    }

    fn activate(&mut self, choice: Choice) {
        self.menu = None;
        self.reset_input();
        if choice == Choice::Restart {
            self.game.advance(0, RESTART);
            self.game.pause();
            self.submicro = Duration::ZERO;
        }
    }

    /// Key transitions only. The window filters keyboard auto-repeat.
    pub fn key(&mut self, key: &str, down: bool) {
        if !self.active || self.benchmark.is_some() {
            return;
        }
        if let Some(selected) = self.menu {
            if down {
                match key {
                    "escape" | "p" | "P" => self.activate(Choice::Resume),
                    "r" | "R" => self.activate(Choice::Restart),
                    "enter" | "space" => self.activate(selected),
                    "down" | "up" | "tab" => {
                        self.menu = Some(match selected {
                            Choice::Resume => Choice::Restart,
                            Choice::Restart => Choice::Resume,
                        })
                    }
                    _ => {}
                }
            }
        } else if self.ui != Ui::None && down && matches!(key, "escape" | "p" | "P") {
            self.pause();
        } else {
            self.controls.key(key, down);
        }
    }

    pub fn hover(&mut self, point: Option<(f32, f32)>) {
        if !self.active || self.benchmark.is_some() {
            return;
        }
        let hit = self
            .panel()
            .and_then(|panel| point.and_then(|p| panel.hit(p)));
        self.hovered = matches!(hit, Some(Action::Pause));
        if let Some(Action::Select(choice)) = hit {
            self.menu = Some(choice);
        }
    }

    pub fn press_at(&mut self, point: Option<(f32, f32)>) {
        let Some(point) = point else { return };
        if !self.active || self.benchmark.is_some() {
            return;
        }
        match self.panel().and_then(|panel| panel.hit(point)) {
            Some(Action::Background) => {}
            Some(Action::Pause) => self.pause(),
            Some(Action::Select(choice)) => self.activate(choice),
            None => self.press(point.0 / (bellwake_game::WIDTH * 2) as f32),
        }
    }

    /// Single-touch alternative to steering with two held keys. The outer
    /// thirds jump and steer while held. The center jumps vertically.
    pub fn press(&mut self, fraction: f32) {
        if !self.playing() || self.benchmark.is_some() {
            return;
        }
        if self.game.won() {
            self.controls.taps |= RESTART;
            return;
        }
        self.controls.pointer = if fraction < 1.0 / 3.0 {
            LEFT
        } else if fraction > 2.0 / 3.0 {
            RIGHT
        } else {
            0
        };
        self.controls.taps |= JUMP;
    }

    pub fn release(&mut self) {
        self.controls.pointer = 0;
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn advance(&mut self, elapsed_us: u32) {
        if self.playing() {
            self.game.advance(elapsed_us, self.controls.sample());
        }
    }

    /// A completed benchmark returns its report instead of preparing another frame.
    pub fn begin_frame(&mut self, now: Instant) -> Option<String> {
        if !self.playing() {
            return None;
        }
        let delta = self
            .previous
            .replace(now)
            .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        let Some(bench) = &mut self.benchmark else {
            // Keep fractional microseconds across display callbacks.
            let elapsed = self.submicro + delta;
            let micros = elapsed.as_micros().min(u32::MAX as u128) as u32;
            self.submicro = Duration::from_nanos(u64::from(elapsed.subsec_nanos() % 1000));
            self.advance(micros);
            return None;
        };
        bench.frame(delta, &mut self.game)
    }

    pub fn title(&self) -> String {
        let status = if self.online.load(Ordering::Relaxed) {
            "Online"
        } else {
            "Offline"
        };
        let state = if self.playing() { status } else { "Paused" };
        format!(
            "Bellwake  |  {state}  |  {:.1}s  |  A/D move   Space jump   R restart",
            self.game.ticks() as f64 / 60.0
        )
    }

    pub fn updated_title(&mut self, now: Instant) -> Option<String> {
        if self.title_at.is_some_and(|deadline| deadline > now) {
            return None;
        }
        self.title_at = Some(now + Duration::from_millis(100));
        Some(self.title())
    }
}

impl Benchmark {
    fn frame(&mut self, delta: Duration, game: &mut Game) -> Option<String> {
        if self.warmup > 0 {
            self.warmup -= 1;
            return None;
        }
        if let Some(cpu) = self.cpu {
            self.intervals.push(delta);
            if self.intervals.len() == self.frames {
                let cpu_ms = cpu.elapsed().as_secs_f64() * 1000.0 / self.frames as f64;
                self.intervals.sort_unstable();
                let percentile = |p: usize| {
                    self.intervals[(self.frames * p).div_ceil(100) - 1].as_secs_f64() * 1000.0
                };
                return Some(format!(
                    "frames={} p50_ms={:.3} p95_ms={:.3} cpu_ms_per_frame={:.3}",
                    self.frames,
                    percentile(50),
                    percentile(95),
                    cpu_ms
                ));
            }
        } else {
            self.cpu = Some(ProcessTime::now());
        }
        let input = bellwake_game::replay_input(self.intervals.len() as u32);
        game.advance(16_667, input);
        None
    }
}
