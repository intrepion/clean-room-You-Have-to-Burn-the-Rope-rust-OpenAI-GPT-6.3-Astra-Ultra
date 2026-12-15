use super::{Canvas, Pose, Rng};
use crate::{BELL_X, ISLANDS};

const INK: u32 = 0x201c42;
const ROCK: u32 = 0x39305e;
const FACE: u32 = 0x625079;
const MOSS: u32 = 0x146069;
const LEAF: u32 = 0x32aa89;
const SUN: u32 = 0xffdd80;

impl Canvas {
    pub(super) fn ruins(&mut self) {
        let mut rng = Rng(221);
        for (x, y, h) in [
            (4, 215, 53),
            (24, 215, 28),
            (168, 188, 11),
            (294, 134, 15),
            (469, 107, 32),
        ] {
            self.rect(x, y - h, 11, h, INK);
            self.rect(x + 2, y - h, 7, h - 2, FACE);
            self.rect(x + 7, y - h, 3, h - 2, 0x98718a);
            self.rect(x - 2, y - h, 15, 5, INK);
            self.rect(x - 1, y - h, 13, 3, 0x967590);
            self.rect(x - 2, y - h, 15, 1, SUN);
            for i in 0..h / 10 {
                self.rect(x, y - 8 - i * 10, 10, 1, ROCK);
            }
            self.vine(x, y - h, h / 2, &mut rng);
        }
        // Broken stone lintel, copper braces and the bell's axle.
        for x in [389, 447] {
            self.rect(x, 34, 10, 74, INK);
            self.rect(x + 1, 34, 8, 74, ROCK);
            self.rect(x + 2, 34, 4, 74, FACE);
            self.rect(x + 2, 40, 1, 61, 0xb17885);
            for y in [40, 85, 96] {
                self.rect(x - 2, y, 14, 6, INK);
                self.rect(x - 1, y + 1, 12, 3, 0x97607b);
                self.rect(x - 1, y, 12, 1, 0xffbe72);
                self.rect(x + 2, y + 1, 5, 1, 0xe98c61);
            }
            self.rect(x - 4, 100, 18, 9, INK);
            self.rect(x - 3, 101, 16, 5, FACE);
        }
        self.polygon(&[(399, 38), (413, 38), (399, 55)], INK);
        self.polygon(&[(446, 38), (432, 38), (446, 55)], INK);
        self.rect(382, 29, 81, 10, INK);
        self.rect(384, 30, 77, 5, FACE);
        self.rect(386, 31, 73, 1, 0xcf8691);
        self.rect(389, 25, 67, 5, INK);
        self.rect(391, 25, 63, 4, ROCK);
        self.rect(391, 25, 63, 1, SUN);
        self.rect(380, 26, 6, 8, INK);
        self.rect(459, 26, 6, 8, INK);
        for x in [384, 388, 391, 454, 459] {
            self.vine(x, 28, rng.next(17) + 10, &mut rng)
        }
        self.rect(420, 37, 5, 10, INK);
        self.rect(421, 36, 3, 10, 0xdc8341);
        self.polygon(&[(422, 19), (431, 28), (422, 37), (413, 28)], INK);
        self.polygon(&[(422, 21), (429, 28), (422, 35), (415, 28)], 0xf48d48);
        self.polygon(&[(422, 24), (426, 28), (422, 32), (418, 28)], 0xfff3a6);

        for (a, b, y) in ISLANDS {
            let depth = if a == 0 {
                9
            } else if b == 479 {
                14
            } else {
                4
            };
            for row in 0..depth {
                let l = a + row * 4;
                let r = b - row * 4;
                let top = y + row * 9 + 4;
                let mut x = l;
                while x < r {
                    let w = (rng.next(12) + 9).min(r - x);
                    let base = rng.next(9) + 10;
                    self.rect(x, top, w + 1, base, INK);
                    let color = [ROCK, 0x413265, 0x52416b][rng.next(3) as usize];
                    self.rect(x + 1, top + 1, w - 2, base - 4, color);
                    self.rect(x + 2, top + 1, w - 3, 1, FACE);
                    self.rect(x + 1, top + 1, 1, base - 6, 0x826483);
                    self.rect(x + 2, top + base - 5, w - 3, 2, ROCK);
                    if w > 10 {
                        self.rect(x + 3, top + 3, 3, 1, FACE);
                        self.rect(x + w - 4, top + 6, 2, 2, ROCK);
                    }
                    x += w;
                }
            }
            self.rect(a, y, b - a + 1, 8, INK);
            self.rect(a - 1, y, b - a + 3, 5, MOSS);
            self.rect(a - 1, y, b - a + 3, 3, LEAF);
            self.rect(a, y, b - a + 1, 1, 0xffefa6);
            for x in a..b {
                if rng.next(4) == 0 {
                    let h = rng.next(5) + 1;
                    self.rect(x, y - h, 1, h, LEAF);
                    self.rect(x, y - h, 1, 1, 0xcff383);
                    self.rect(x, y + 2, 2, rng.next(5) + 1, MOSS);
                }
                if rng.next(17) == 0 {
                    let h = 5 + rng.next(6);
                    self.rect(x, y - h, 1, h, MOSS);
                    self.rect(x - 1, y - h, 3, 2, 0xe85771);
                    self.rect(x, y - h - 1, 2, 2, 0xffdf82);
                }
            }
            for i in 0..(b - a) / 9 {
                let x = a + 1 + i * 9 + rng.next(7);
                let h = if i % 4 == 0 {
                    34 + rng.next(19)
                } else {
                    5 + rng.next(19)
                };
                self.vine(x, y + 3, h, &mut rng);
            }
        }
    }

    fn vine(&mut self, x: i32, y: i32, h: i32, rng: &mut Rng) {
        self.rect(x, y, 2, h, 0x163551);
        self.rect(x, y, 1, h, MOSS);
        for i in (0..h).step_by(4) {
            let x = x + if rng.next(2) == 0 { -2 } else { 1 };
            self.rect(x, y + i, 3, 3, MOSS);
            self.rect(x, y + i, 2, 2, if i > h / 2 { 0x13817b } else { LEAF });
        }
    }

    pub(super) fn bell(&mut self, tick: u32, wake: u32) {
        let swing = [0, 1, 2, 3, 2, 1, 0, -1, -2, -3, -2, -1][(wake / 2 % 12) as usize];
        let sway = if wake < 100 { swing } else { 0 };
        self.offset = (BELL_X + sway, 0);
        if wake > 0 && wake < 96 {
            for r in [16, 32] {
                let radius = r + (wake % 32) as i32;
                for i in 0..128 {
                    let a = i as f32 * std::f32::consts::TAU / 128.0;
                    self.rect(
                        (a.cos() * radius as f32) as i32,
                        59 + (a.sin() * radius as f32) as i32,
                        2,
                        2,
                        0xfff7b1,
                    );
                }
            }
        }
        self.oval(sway, 73, 4, 5, INK);
        self.oval(sway, 73, 3, 4, 0xe88430);
        self.rect(sway - 2, 74, 2, 2, SUN);
        self.oval(0, 50, 10, 8, INK);
        self.oval(0, 51, 9, 7, 0xffbd3d);
        for y in 49..=69 {
            let w = match y {
                49..54 => 10,
                54..61 => 11,
                61..64 => 12,
                64..66 => 14,
                _ => 16,
            };
            self.rect(-w, y, 2 * w + 1, 1, INK);
            self.rect(-w + 2, y, 2 * w - 3, 1, 0xcf5b26);
            self.rect(-w + 2, y, w + 2, 1, 0xff9730);
            self.rect(-w + 3, y, w - 2, 1, 0xffcb44);
            self.rect(-w + 4, y, 3, 1, 0xfff19b);
            self.rect(w - 4, y, 2, 1, 0xf78c35);
        }
        for (y, w) in [(48, 9), (52, 10), (65, 15), (70, 16)] {
            self.rect(-w, y, 2 * w + 1, 2, 0x8a3b32);
            self.rect(-w, y, 2 * w, 1, SUN);
            self.rect(-w + 2, y, w - 4, 1, 0xffffd6);
        }
        self.rect(-16, 72, 33, 1, INK);
        self.star(-5, 58, 2, 0xffffd6);
        for (x, y, phase) in [(-18, 52, 0), (17, 59, 12), (-13, 82, 24), (11, 44, 33)] {
            let t = ((tick / 3 + phase) % 44) as i32;
            if t < 24 {
                self.star(x, y, (12 - (t - 12).abs()) / 5, 0xfffba6);
            }
        }
        self.offset = (0, 0);
    }

    pub(super) fn keeper(&mut self, pose: &Pose) {
        let (x, y) = pose.keeper;
        let f = if pose.left { -1 } else { 1 };
        self.offset = (x, y);
        let stride = if pose.airborne {
            2
        } else if pose.walking {
            ((pose.tick / 4) % 3) as i32
        } else {
            0
        };
        for leg in [-1, 1] {
            self.rect(leg * (3 + stride) - 2, -5, 5, 5, INK);
            self.rect(leg * (3 + stride) - 1, -4, 3, 2, 0xba6855);
        }
        let flap = if pose.tick % 28 < 14 { 0 } else { 2 };
        self.polygon(
            &[
                (-4 * f, -12),
                (-12 * f, -12 + flap),
                (-19 * f, -14 + flap),
                (-17 * f, -11 + flap),
                (-20 * f, -9 + flap),
                (-12 * f, -8 + flap),
                (-4 * f, -9),
            ],
            INK,
        );
        self.line((-4 * f, -11), (-16 * f, -11 + flap), 0xff5a42);
        self.line((-5 * f, -10), (-17 * f, -10 + flap), 0xe44235);
        self.rect(-6, -11, 13, 8, INK);
        self.rect(-4, -10, 9, 6, 0xff9e33);
        self.rect(-2, -9, 3, 5, 0xffed96);
        self.rect(-6, -12, 13, 4, 0xba353e);
        self.rect(-6, -12, 13, 2, 0xff6848);
        self.rect(-7, -21, 15, 10, INK);
        self.rect(-5, -23, 11, 13, INK);
        self.rect(-3, -24, 7, 1, INK);
        self.rect(-6, -20, 13, 8, 0xff9b35);
        self.rect(-4, -22, 9, 9, 0xffd34e);
        self.rect(-3, -23, 7, 2, 0xffeb86);
        self.rect(-6, -19, 13, 2, 0xffeb86);
        self.rect(2 * f - 5, -18, 11, 6, INK);
        self.rect(2 * f - 3, -17, 2, 3, 0xfff4b2);
        self.rect(2 * f + 2, -17, 2, 3, 0xfff4b2);
        self.rect(-3, -22, 3, 1, 0xffffdf);
        self.offset = (0, 0);
    }
}
