//! Bellwake uses quarter pixels and a fixed 60 Hz simulation on every host.
mod art;

pub const WIDTH: usize = 480;
pub const HEIGHT: usize = 270;
pub const LEFT: u8 = 1;
pub const RIGHT: u8 = 2;
pub const JUMP: u8 = 4;
pub const RESTART: u8 = 8;

const BELL_X: i32 = 422;
const START: (i32, i32) = (50 * 4, 215 * 4);
const COYOTE_TICKS: u8 = 4;
const JUMP_BUFFER_TICKS: u8 = 6;

// Inclusive left and right edge, then surface height, in pixels.
const ISLANDS: [(i32, i32, i32); 5] = [
    (0, 98, 215),
    (126, 182, 188),
    (209, 257, 161),
    (287, 339, 134),
    (377, 479, 107),
];

pub struct Game {
    canvas: art::Scene,
    run: Run,
}

#[derive(Default)]
struct Run {
    keeper: Keeper,
    animation: u32,
    celebration: u32,
    clock: u32,
    held: u8,
    buffered_jump: u8,
    remainder: u64,
}

struct Keeper {
    pos: (i32, i32),
    vy: i32,
    facing_left: bool,
    coyote_ticks: u8,
}

impl Default for Keeper {
    fn default() -> Self {
        Self {
            pos: START,
            vy: 0,
            facing_left: false,
            coyote_ticks: COYOTE_TICKS,
        }
    }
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
            run: Run::default(),
        }
    }

    /// Draw into a reusable, tightly packed WIDTH × HEIGHT RGBA8 buffer.
    pub fn frame(&mut self) -> &[u8] {
        self.canvas.draw(art::Pose {
            keeper: self.position(),
            left: self.run.keeper.facing_left,
            airborne: self.run.keeper.vy != 0,
            walking: !self.won() && self.run.held & (LEFT | RIGHT) != 0,
            tick: self.run.animation,
            wake: self.run.celebration,
        })
    }

    /// Center of the keeper's feet in whole pixels from the top left.
    pub fn position(&self) -> (i32, i32) {
        let (x, y) = self.run.keeper.pos;
        (x / 4, y / 4)
    }

    pub fn won(&self) -> bool {
        self.run.celebration != 0
    }

    /// Elapsed gameplay ticks, excluding time before input and after bell contact.
    pub fn ticks(&self) -> u32 {
        self.run.clock
    }

    /// Call on focus loss, then exclude suspended time from the next delta.
    pub fn pause(&mut self) {
        self.run.held = 0;
        self.run.buffered_jump = 0;
    }

    /// Supply active elapsed time and the full held button mask. A zero-length
    /// call records input edges between display callbacks.
    pub fn advance(&mut self, elapsed_us: u32, input: u8) {
        let pressed = input & !self.run.held;
        if pressed & RESTART != 0 {
            self.run = Run {
                held: input,
                ..Run::default()
            };
            return;
        }
        if pressed & JUMP != 0 {
            self.run.buffered_jump = JUMP_BUFFER_TICKS;
        }
        self.run.held = input;
        self.run.remainder += u64::from(elapsed_us) * 60;
        while self.run.remainder >= 1_000_000 {
            self.run.remainder -= 1_000_000;
            self.run.step();
        }
    }
}

impl Run {
    fn step(&mut self) {
        self.animation = self.animation.wrapping_add(1);
        if self.celebration != 0 {
            self.celebration = self.celebration.saturating_add(1);
            self.keeper.fall();
            return;
        }
        let direction = i32::from(self.held & RIGHT != 0) - i32::from(self.held & LEFT != 0);
        if self.clock > 0 || direction != 0 || self.buffered_jump > 0 {
            self.clock = self.clock.saturating_add(1);
        }
        if self.buffered_jump > 0 && self.keeper.coyote_ticks > 0 {
            self.keeper.vy = -21;
            self.keeper.coyote_ticks = 0;
            self.buffered_jump = 0;
        }
        self.buffered_jump = self.buffered_jump.saturating_sub(1);
        if direction != 0 {
            self.keeper.facing_left = direction < 0;
        }
        self.keeper.pos.0 =
            (self.keeper.pos.0 + 9 * direction).clamp(5 * 4, (WIDTH as i32 - 6) * 4);
        self.keeper.fall();
        let (x, y) = self.keeper.pos;
        if (x / 4 - BELL_X).abs() <= 15 && y <= (77 + 18) * 4 {
            self.keeper.vy = 0;
            self.celebration = 1;
        } else if y > (HEIGHT as i32 + 20) * 4 {
            self.keeper = Keeper::default();
        }
    }
}

impl Keeper {
    fn fall(&mut self) {
        self.coyote_ticks = self.coyote_ticks.saturating_sub(1);
        self.vy += 1;
        let next = self.pos.1 + self.vy;
        for (left, right, y) in ISLANDS {
            if (left..=right).contains(&(self.pos.0 / 4)) && self.pos.1 <= y * 4 && next >= y * 4 {
                self.vy = 0;
                self.pos.1 = y * 4;
                self.coyote_ticks = COYOTE_TICKS;
                return;
            }
        }
        self.pos.1 = next;
    }
}

/// One complete benchmark run, including its final restart.
pub const REPLAY_TICKS: u32 = 240;

/// Repeatable four-second workload shared by the renderer benchmarks.
pub fn replay_input(tick: u32) -> u8 {
    const LAST: u32 = REPLAY_TICKS - 1;
    match tick % REPLAY_TICKS {
        12 | 48 | 84 | 120 => RIGHT | JUMP,
        0..164 => RIGHT,
        164 => JUMP,
        LAST => RESTART,
        _ => 0,
    }
}
