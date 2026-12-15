//! The static layers are painted once and copied as contiguous RGBA rows.
use super::{Canvas, Rng};

fn mix(a: u32, b: u32, t: i32, den: i32) -> u32 {
    let channel = |shift: u32| {
        let from = ((a >> shift) & 255) as i32;
        let to = ((b >> shift) & 255) as i32;
        ((from + (to - from) * t / den) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

impl Canvas {
    pub(super) fn sunset(&mut self) {
        let mut rng = Rng(977);
        let bands = [
            (0, 0x393076),
            (40, 0x7954ab),
            (80, 0xe783ac),
            (112, 0xffab8e),
            (143, 0xffd194),
            (191, 0xffb398),
            (270, 0xe282ab),
        ];
        for pair in bands.windows(2) {
            let [(top, a), (bottom, b)] = [pair[0], pair[1]];
            for y in top..bottom {
                let c = mix(a, b, (y - top) / 2 * 2, bottom - top);
                self.rect(0, y, 480, 1, c);
                // The halo falls off in stepped bands around the setting sun.
                for radius in (43..=91).rev().step_by(4) {
                    let d: i32 = y - 105;
                    if d.abs() >= radius {
                        continue;
                    }
                    let r = (((radius * radius - d * d) as f32).sqrt()) as i32;
                    self.rect(290 - r, y, r * 2 + 1, 1, mix(c, 0xffdb85, 91 - radius, 108));
                }
            }
        }
        self.oval(290, 105, 40, 40, 0xffdd93);
        self.oval(290, 105, 38, 38, 0xfff6be);
        self.oval(290, 106, 35, 35, 0xfffbd6);
        for _ in 0..140 {
            let (x, y) = (rng.next(480), rng.next(94));
            if x > 246 && x < 334 && y > 60 {
                continue;
            }
            self.rect(
                x,
                y,
                1,
                1,
                [0xffeccc, 0xd39bd3, 0xe4b6ef][rng.next(3) as usize],
            );
        }
        for (x, y, r) in [
            (20, 57, 2),
            (74, 20, 1),
            (154, 30, 2),
            (231, 9, 1),
            (264, 44, 2),
            (333, 16, 1),
            (363, 54, 2),
            (464, 18, 2),
        ] {
            self.star(x, y, r, 0xffe4ae);
        }
        for (x, y, w) in [
            (4, 88, 53),
            (345, 71, 43),
            (244, 123, 54),
            (329, 107, 38),
            (158, 135, 60),
            (46, 124, 38),
            (396, 81, 36),
        ] {
            self.oval(x, y, w, 2, 0xffbf9e);
            self.oval(x + w / 5, y + 3, w / 2, 1, 0xffceaa);
            self.rect(x - w - 8, y + 4, 12, 1, 0xffdfa3);
            self.rect(x + w - 13, y - 4, 24, 1, 0xffcf9a);
        }
        // Ancient towers stand in the haze beyond the first bank of clouds.
        for (x, y, w) in [
            (0, 129, 19),
            (27, 154, 8),
            (167, 151, 9),
            (190, 127, 11),
            (205, 120, 5),
            (312, 152, 10),
            (345, 126, 13),
            (366, 137, 6),
            (455, 109, 16),
        ] {
            self.tower(x, y, w, 0xe78594, 0xffb495);
        }
        self.bank(161, 20, [0xffe4ac, 0xffce9e, 0xffad96, 0xf0939a], &mut rng);
        for (x, y, w) in [
            (0, 145, 26),
            (30, 172, 12),
            (96, 177, 8),
            (180, 183, 12),
            (251, 169, 16),
            (272, 184, 9),
            (352, 156, 26),
            (386, 148, 14),
            (403, 130, 26),
            (451, 138, 26),
        ] {
            self.tower(x, y, w, 0xb36593, 0xe08391);
        }
        self.bank(210, 26, [0xffc39f, 0xffaa98, 0xee8ea0, 0xcf74a1], &mut rng);
        for (x, y, w) in [
            (83, 202, 16),
            (105, 220, 8),
            (195, 202, 14),
            (213, 191, 8),
            (310, 193, 22),
            (336, 212, 9),
            (407, 164, 22),
            (452, 132, 36),
        ] {
            self.tower(x, y, w, 0x86518c, 0xae6494);
        }
        self.bank(261, 35, [0xea91ac, 0xc276a5, 0x95589a, 0x734d91], &mut rng);
        for (x, y) in [
            (230, 108),
            (240, 104),
            (253, 111),
            (274, 94),
            (282, 91),
            (353, 87),
            (362, 91),
            (47, 146),
        ] {
            self.line((x - 3, y - 1), (x, y + 1), 0x985687);
            self.line((x, y + 1), (x + 3, y - 1), 0x985687);
        }
    }

    fn tower(&mut self, x: i32, y: i32, w: i32, c: u32, light: u32) {
        let edge = if x < 290 { x + w - 3 } else { x };
        self.rect(x, y, w, 148, c);
        self.rect(edge, y, 3, 134, light);
        self.rect(x - 2, y, w + 4, 3, c);
        self.rect(x + 1, y - 4, w / 3, 4, c);
        self.rect(x + w / 2, y - 8, w / 4, 8, c);
        self.rect(x + w / 2 + 1, y - 11, 1, 5, c);
        if w > 9 {
            self.rect(x - 1, y + 14, w + 2, 2, c);
            for i in 0..4 {
                self.rect(x + w / 2 - 1, y + 6 + 16 * i, 2, 5, light);
            }
        }
    }

    fn bank(&mut self, horizon: i32, size: i32, palette: [u32; 4], rng: &mut Rng) {
        let mut x: i32 = -18;
        while x < 510 {
            let y = horizon + rng.next(size / 2) - (x - 240i32).abs() / 16;
            let w = size + rng.next(size);
            let h = size / 2 + rng.next(size);
            for (i, col) in palette.into_iter().enumerate() {
                let top = y + [0, 2, h / 3, h * 2 / 3][i];
                self.oval(x, top, w, h, col);
                self.oval(x - w + 1, top + 5, w / 2, h / 2, col);
                self.oval(x + w - 4, top + 7, w / 2, h * 2 / 3, col);
                self.rect(x - w, top + 8, 2 * w, h, col);
            }
            x += w + rng.next(12);
        }
        for _ in 0..22 {
            let (x, y) = (rng.next(480), horizon + rng.next(size));
            self.rect(x, y, rng.next(22) + 3, 1, palette[2]);
        }
    }
}
