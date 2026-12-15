//! Shared code for the winit and GPUI windows.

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
        let mut bits = std::mem::take(&mut self.taps);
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
    pub game: Game,
    pub controls: Controls,
    online: Arc<AtomicBool>,
    previous: Option<Instant>,
    active: bool,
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
    pub fn launch() -> Result<Self, &'static str> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        Self::from_args(&args.iter().map(String::as_str).collect::<Vec<_>>())
    }

    pub fn from_args(args: &[&str]) -> Result<Self, &'static str> {
        match args {
            [] => Ok(Self::new(std::env::var("BELLWAKE_SERVER").ok().as_deref())),
            ["--bench", n] if let Ok(frames @ 1..=1_000_000) = n.parse::<usize>() => {
                let mut client = Self::new(None);
                client.benchmark = Some(Benchmark {
                    warmup: 30,
                    frames,
                    cpu: None,
                    intervals: Vec::with_capacity(frames),
                });
                Ok(client)
            }
            _ => Err("Expected no arguments or --bench FRAMES (1 through 1000000)"),
        }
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
            game: Game::new(),
            controls: Controls::default(),
            online,
            previous: None,
            benchmark: None,
            active: true,
            title_at: None,
        }
    }

    pub fn focus(&mut self, active: bool) {
        if self.benchmark.is_none() && self.active != active {
            self.active = active;
            self.previous = None;
            self.title_at = None;
            self.controls.clear();
            self.game.pause();
        }
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn advance(&mut self, elapsed_us: u32) {
        self.game.advance(elapsed_us, self.controls.sample());
    }

    /// A completed benchmark returns its report instead of preparing another frame.
    pub fn begin_frame(&mut self, now: Instant) -> Option<String> {
        if !self.active {
            return None;
        }
        let delta = self
            .previous
            .replace(now)
            .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        let Some(bench) = &mut self.benchmark else {
            self.advance(delta.as_micros().min(100_000) as u32);
            return None;
        };
        if bench.warmup > 0 {
            bench.warmup -= 1;
            return None;
        }
        if let Some(cpu) = bench.cpu {
            bench.intervals.push(delta);
            if bench.intervals.len() == bench.frames {
                let cpu_ms = cpu.elapsed().as_secs_f64() * 1000.0 / bench.frames as f64;
                bench.intervals.sort_unstable();
                let percentile = |p: usize| {
                    bench.intervals[(bench.frames * p).div_ceil(100) - 1].as_secs_f64() * 1000.0
                };
                return Some(format!(
                    "frames={} p50_ms={:.3} p95_ms={:.3} cpu_ms_per_frame={:.3}",
                    bench.frames,
                    percentile(50),
                    percentile(95),
                    cpu_ms
                ));
            }
        } else {
            bench.cpu = Some(ProcessTime::now());
        }
        let input = bellwake_game::replay_input(bench.intervals.len() as u32);
        self.game.advance(16_667, input);
        None
    }

    pub fn title(&self) -> String {
        let status = if self.online.load(Ordering::Relaxed) {
            "Online"
        } else {
            "Offline"
        };
        let state = if self.active { status } else { "Paused" };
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
