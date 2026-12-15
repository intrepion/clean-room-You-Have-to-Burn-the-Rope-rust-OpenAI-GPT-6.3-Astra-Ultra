//! The game uses quarter pixels and a fixed 60 Hz clock on every host.
mod art;
pub const WIDTH: usize = 480;
pub const RESTART: u8 = 8;
const BELL_X: i32 = 422;
pub const LEFT: u8 = 1;
pub const JUMP: u8 = 4;
pub const RIGHT: u8 = 2;
pub const HEIGHT: usize = 270;
// Inclusive left and right edge, then surface height, in pixels.
const ISLANDS: [(i32, i32, i32); 5] = [
    (0, 98, 215),
    (126, 182, 188),
    (209, 257, 161),
    (287, 339, 134),
    (377, 479, 107),
];
const START: (i32, i32) = (50 * 4, 215 * 4);

pub struct Game {
    pos: (i32, i32),
    canvas: art::Scene,
    animation: u32,
    celebration: u32,
    facing_left: bool,
    clock: u32,
    finished: bool,
    vy: i32,
    held: u8,
    pending: u8,
    grace: u8,
    remainder: u64,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        Self {
            canvas: art::Scene::new(),
            animation: 0,
            celebration: 0,
            facing_left: false,
            pos: START,
            finished: false,
            clock: 0,
            vy: 0,
            remainder: 0,
            held: 0,
            pending: 0,
            grace: 4,
        }
    }

    pub fn frame(&mut self) -> &[u8] {
        self.canvas.draw(art::Pose {
            keeper: self.position(),
            left: self.facing_left,
            airborne: self.vy != 0,
            walking: !self.finished && self.held & (LEFT | RIGHT) != 0,
            tick: self.animation,
            wake: self.celebration,
        })
    }

    pub fn position(&self) -> (i32, i32) {
        (self.pos.0 / 4, self.pos.1 / 4)
    }

    pub fn won(&self) -> bool {
        self.finished
    }

    pub fn ticks(&self) -> u32 {
        self.clock
    }

    /// Call on focus loss, then exclude suspended time from the next delta.
    pub fn pause(&mut self) {
        self.held = 0;
        self.pending = 0;
    }

    pub fn advance(&mut self, elapsed_us: u32, input: u8) {
        if input & !self.held & RESTART != 0 {
            self.clock = 0;
            self.finished = false;
            self.celebration = 0;
            self.animation = 0;
            self.facing_left = false;
            self.pos = START;
            self.grace = 4;
            self.vy = 0;
            self.pending = 0;
            self.remainder = 0;
            self.held = input;
            return;
        }
        if input & !self.held & JUMP != 0 {
            self.pending = 6;
        }
        self.held = input;
        self.remainder += u64::from(elapsed_us) * 60;
        while self.remainder >= 1_000_000 {
            self.remainder -= 1_000_000;
            self.animation = self.animation.wrapping_add(1);
            if self.finished {
                self.celebration = self.celebration.saturating_add(1);
                let floor = ISLANDS[4].2 * 4;
                self.vy += 1;
                self.pos.1 = (self.pos.1 + self.vy).min(floor);
                if self.pos.1 == floor {
                    self.vy = 0;
                }
                continue;
            }
            let direction = i32::from(input & RIGHT != 0) - i32::from(input & LEFT != 0);
            if direction != 0 {
                self.facing_left = direction < 0;
            }
            let jump = self.pending > 0;
            self.pending = self.pending.saturating_sub(1);
            if self.clock > 0 || direction != 0 || jump {
                self.clock = self.clock.saturating_add(1);
            }
            self.pos.0 = (self.pos.0 + 9 * direction).clamp(5 * 4, (WIDTH as i32 - 6) * 4);
            if jump && self.grace > 0 {
                self.vy = -21;
                self.pending = 0;
                self.grace = 0;
            }
            self.grace = self.grace.saturating_sub(1);
            let (x, _) = self.position();
            self.vy += 1;
            let next = self.pos.1 + self.vy;
            for (left, right, y) in ISLANDS {
                if (left..=right).contains(&x) && self.pos.1 <= y * 4 && next >= y * 4 {
                    self.vy = 0;
                    self.pos.1 = y * 4;
                    self.grace = 4;
                    break;
                }
            }
            self.pos.1 += self.vy;
            if (x - BELL_X).abs() <= 15 && self.pos.1 <= (77 + 18) * 4 {
                self.finished = true;
                self.vy = 0;
                self.celebration = 1;
            }
            if self.pos.1 > (HEIGHT as i32 + 20) * 4 {
                self.pos = START;
                self.grace = 4;
                self.vy = 0;
            }
        }
    }
}

/// Repeatable four-second workload shared by the renderer benchmarks.
pub fn replay_input(tick: u32) -> u8 {
    match tick % 240 {
        12 | 48 | 84 | 120 => RIGHT | JUMP,
        0..164 => RIGHT,
        164 => JUMP,
        239 => RESTART,
        _ => 0,
    }
}
