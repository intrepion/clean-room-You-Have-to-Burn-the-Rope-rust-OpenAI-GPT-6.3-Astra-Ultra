use super::{Canvas, Rng};

const INK: u32 = 0x201d4b;
const DEEP: u32 = 0x263075;
const SEA: u32 = 0x30549c;
const SKY: u32 = 0x427ac1;
const AQUA: u32 = 0x67c9dd;
const FOAM: u32 = 0xffedbd;

fn along(x: i32, path: &[(i32, i32)]) -> i32 {
    let segment = path.partition_point(|p| p.0 < x).clamp(1, path.len() - 1);
    let (x1, y1) = path[segment - 1];
    let (x2, y2) = path[segment];
    y1 + (y2 - y1) * (x - x1) / (x2 - x1)
}

impl Canvas {
    pub(super) fn whale(&mut self, tick: u32, wake: u32) {
        let bob =
            [0, 1, 2, 3, 3, 3, 2, 1, 0, -1, -2, -3, -3, -3, -2, -1][(tick / 10 % 16) as usize];
        let lift = (wake.min(95) as i32 * 17) / 95;
        self.offset = (-(lift / 2), bob - lift);

        // Far flipper, dorsal fin and the two lobes of the tail.
        self.polygon(
            &[(91, 94), (84, 118), (78, 127), (94, 123), (117, 104)],
            INK,
        );
        self.polygon(
            &[(93, 98), (85, 119), (81, 124), (91, 121), (112, 104)],
            SEA,
        );
        self.polygon(
            &[
                (119, 51),
                (139, 44),
                (149, 35),
                (156, 33),
                (155, 45),
                (165, 58),
            ],
            INK,
        );
        self.polygon(
            &[(130, 49), (146, 40), (154, 35), (153, 44), (160, 53)],
            SKY,
        );
        self.polygon(
            &[
                (203, 57),
                (194, 47),
                (189, 36),
                (179, 25),
                (196, 26),
                (208, 31),
                (215, 40),
                (221, 33),
                (231, 28),
                (250, 26),
                (238, 35),
                (231, 47),
                (217, 54),
                (212, 63),
            ],
            INK,
        );
        self.polygon(
            &[
                (204, 55),
                (196, 46),
                (191, 35),
                (183, 27),
                (196, 28),
                (208, 34),
                (215, 44),
                (222, 35),
                (233, 30),
                (245, 28),
                (236, 35),
                (229, 46),
                (217, 52),
                (211, 60),
            ],
            SKY,
        );
        self.polygon(
            &[
                (204, 54),
                (192, 32),
                (207, 41),
                (213, 47),
                (225, 38),
                (235, 35),
                (228, 45),
                (215, 52),
                (209, 59),
            ],
            SEA,
        );
        self.line((185, 27), (196, 28), FOAM);
        self.line((222, 35), (234, 29), FOAM);
        self.line((233, 29), (246, 27), FOAM);
        self.line((215, 47), (225, 38), AQUA);

        let back = [
            (41, 80),
            (42, 72),
            (45, 66),
            (52, 59),
            (63, 53),
            (80, 47),
            (98, 44),
            (117, 44),
            (135, 47),
            (151, 52),
            (171, 61),
            (184, 64),
            (194, 63),
            (201, 59),
            (207, 50),
            (213, 48),
        ];
        let belly = [
            (41, 83),
            (43, 91),
            (51, 99),
            (65, 106),
            (85, 111),
            (104, 113),
            (124, 111),
            (146, 104),
            (165, 94),
            (184, 85),
            (197, 80),
            (206, 73),
            (211, 64),
            (213, 53),
        ];
        let lip = [
            (41, 84),
            (53, 88),
            (68, 90),
            (90, 90),
            (113, 89),
            (137, 88),
            (159, 85),
            (178, 81),
            (197, 77),
            (207, 68),
            (213, 52),
        ];
        for x in 41..=213 {
            let top = along(x, &back);
            let bottom = along(x, &belly);
            let jaw = along(x, &lip).clamp(top, bottom);
            let d = jaw - top;
            self.rect(x, top, 1, bottom - top + 1, INK);
            if x < 43 {
                continue;
            }
            self.rect(x, top + 2, 1, d - 2, DEEP);
            self.rect(x, top + 2, 1, d * 2 / 3, SEA);
            self.rect(x, top + 2, 1, d / 3, SKY);
            self.rect(x, top + 1, 1, 2, if x > 118 { FOAM } else { AQUA });
            if bottom - jaw > 3 {
                self.rect(x, jaw + 1, 1, bottom - jaw - 2, 0x8195c7);
                self.rect(x, jaw + 1, 1, (bottom - jaw) * 2 / 3, 0xb3e2e5);
                self.rect(x, jaw + 1, 1, (bottom - jaw) / 4, 0xffefce);
            }
        }
        for x in (52..157).step_by(8) {
            let end = x + ((170 - x) / 8);
            self.line(
                (x, along(x, &lip) + 2),
                (end, along(end, &belly) - 2),
                0x6580b5,
            );
        }
        self.line((43, 84), (53, 88), INK);
        self.line((53, 88), (68, 90), INK);
        self.line((68, 90), (87, 90), INK);
        self.line((87, 90), (90, 88), INK);
        // Scattered flecks and a miniature constellation.
        let mut rng = Rng(51);
        for _ in 0..85 {
            let x = 48 + rng.next(148);
            let top = along(x, &back) + 5;
            let h = (along(x, &lip) - top - 5).max(1);
            let y = top + rng.next(h);
            if (72..99).contains(&x) && y > 65 {
                continue;
            }
            self.rect(
                x,
                y,
                1 + rng.next(3),
                1 + rng.next(2),
                [SKY, 0x498bd2, 0x6cb6df][rng.next(3) as usize],
            );
        }
        for (x, y, r) in [
            (56, 71, 1),
            (73, 60, 1),
            (98, 54, 1),
            (110, 73, 2),
            (126, 64, 1),
            (138, 73, 1),
            (150, 65, 2),
            (169, 71, 1),
            (193, 70, 1),
        ] {
            self.star(x, y, r, FOAM);
        }
        self.line((110, 73), (126, 64), AQUA);
        self.line((126, 64), (138, 73), AQUA);
        self.line((138, 73), (150, 65), AQUA);
        // Near flipper.
        let sway = if wake > 0 { bob * 2 - 4 } else { bob / 2 };
        self.polygon(
            &[
                (116, 86),
                (133, 83),
                (148, 89),
                (165, 106 + sway),
                (181, 114 + sway),
                (166, 117 + sway),
                (151, 115 + sway),
                (136, 109),
                (125, 99),
            ],
            INK,
        );
        self.polygon(
            &[
                (117, 85),
                (132, 83),
                (147, 90),
                (164, 107 + sway),
                (176, 113 + sway),
                (165, 114 + sway),
                (148, 112 + sway),
                (136, 106),
                (125, 97),
            ],
            SEA,
        );
        self.polygon(
            &[
                (120, 85),
                (135, 85),
                (149, 94),
                (165, 109 + sway),
                (151, 105 + sway),
                (133, 91),
            ],
            SKY,
        );
        self.line((136, 86), (146, 90), AQUA);
        self.line((147, 91), (164, 107 + sway), AQUA);
        self.line((164, 107 + sway), (176, 113 + sway), FOAM);
        self.star(145, 100, 1, AQUA);
        self.rect(76, 82, 9, 2, 0xc980ac);
        if wake == 0 {
            self.rect(80, 75, 3, 3, INK);
            self.rect(83, 77, 8, 3, INK);
            self.rect(91, 75, 3, 3, INK);
            for (x, y, s) in [(34, 58, 1), (24, 45, 2), (40, 28, 2)] {
                self.rect(x, y, 5 * s, s, FOAM);
                self.rect(x, y + 5 * s, 5 * s, s, FOAM);
                for i in 1..5 {
                    self.rect(x + (5 - i) * s, y + i * s, s, s, FOAM);
                }
            }
        } else {
            self.oval(87, 75, 6, 7, INK);
            self.oval(88, 74, 4, 5, 0xffbc49);
            self.star(88, 74, 2, 0xffffdd);
            for i in 0..18 {
                let angle = (i as f32) * 2.4;
                let len = ((wake % 120) as f32 + i as f32 * 5.0) % 120.0;
                self.star(
                    110 + (angle.cos() * len) as i32,
                    48 - (angle.sin().abs() * len * 0.5) as i32,
                    1,
                    FOAM,
                );
            }
        }
        self.offset = (0, 0);
    }
}
