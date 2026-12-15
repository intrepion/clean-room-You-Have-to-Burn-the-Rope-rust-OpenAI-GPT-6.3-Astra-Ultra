mod finish;
mod ruins;
use super::{HEIGHT, WIDTH};

pub struct Canvas {
    pixels: Vec<[u8; 4]>,
    offset: (i32, i32),
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            pixels: vec![[46, 44, 102, 255]; WIDTH * HEIGHT],
            offset: (0, 0),
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let (x, y) = (x + self.offset.0, y + self.offset.1);
        let left = x.max(0) as usize;
        let right = (x + w).min(WIDTH as i32);
        if right <= left as i32 {
            return;
        }
        let [_, r, g, b] = color.to_be_bytes();
        for row in y.max(0)..(y + h).min(HEIGHT as i32) {
            let i = row as usize * WIDTH;
            self.pixels[i + left..i + right as usize].fill([r, g, b, 255]);
        }
    }

    fn star(&mut self, x: i32, y: i32, r: i32, c: u32) {
        self.rect(x - r, y, r * 2 + 1, 1, c);
        self.rect(x, y - r - 1, 1, r * 2 + 3, c);
        if r > 2 {
            self.rect(x - 1, y - 1, 3, 3, c);
        }
    }
}

pub struct Scene {
    image: Canvas,
    sky: Canvas,
}

pub struct Pose {
    pub keeper: (i32, i32),
    pub left: bool,
    pub airborne: bool,
    pub walking: bool,
    pub tick: u32,
    pub wake: u32,
}

impl Scene {
    pub fn new() -> Self {
        let mut sky = Canvas::new();
        sky.sunset();
        sky.ruins();
        Self {
            sky,
            image: Canvas::new(),
        }
    }

    pub fn draw(&mut self, pose: Pose) -> &[u8] {
        let img = &mut self.image;
        img.pixels.copy_from_slice(&self.sky.pixels);
        for i in 0..14 {
            let t = (pose.tick / 10 + i * 5) % 14;
            if t < 5 {
                img.star(
                    (i as i32 * 107 + 15) % 480,
                    (i as i32 * 39) % 110 + 8,
                    3 - (t as i32 - 2).abs(),
                    0xffefae,
                );
            }
        }
        img.whale(pose.tick, pose.wake);
        img.bell(pose.tick, pose.wake);
        img.keeper(&pose);
        if pose.wake > 0 {
            img.finish(pose.wake);
        }
        img.pixels.as_flattened()
    }
}
mod sky;

struct Rng(u32);

impl Rng {
    fn next(&mut self, max: i32) -> i32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.0 >> 8) as i32) % max
    }
}

impl Canvas {
    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for dy in -h..=h {
            let dx = (w as f32 * (1.0 - (dy * dy) as f32 / (h * h) as f32).sqrt()).round() as i32;
            self.rect(x - dx, y + dy, dx * 2 + 1, 1, c);
        }
    }
    fn line(&mut self, (x, y): (i32, i32), (end_x, end_y): (i32, i32), c: u32) {
        let (dx, dy) = (end_x - x, end_y - y);
        let steps = dx.abs().max(dy.abs()).max(1);
        for i in 0..=steps {
            self.rect(x + dx * i / steps, y + dy * i / steps, 1, 1, c);
        }
    }
}

mod whale;

impl Canvas {
    /// Small hand-drawn shapes, scan converted without a heap allocation.
    fn polygon(&mut self, points: &[(i32, i32)], c: u32) {
        let mut intersections = [0; 24];
        let low = points.iter().map(|p| p.1).min().unwrap();
        let high = points.iter().map(|p| p.1).max().unwrap();
        for y in low..high {
            let mut count = 0;
            let mut a = points[points.len() - 1];
            for &b in points {
                if (a.1 <= y) != (b.1 <= y) {
                    intersections[count] = a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1);
                    count += 1;
                }
                a = b;
            }
            intersections[..count].sort_unstable();
            for pair in intersections[..count].as_chunks::<2>().0 {
                self.rect(pair[0], y, pair[1] - pair[0] + 1, 1, c);
            }
        }
    }
}
