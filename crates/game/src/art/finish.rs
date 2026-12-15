use super::Canvas;

impl Canvas {
    pub(super) fn finish(&mut self, age: u32) {
        // A small cloth banner rises from the cloud bank after the keeper lands.
        self.offset = (0, (24 - age.min(24) as i32).pow(2) / 6);
        for f in [-1, 1] {
            let x = 240 + f * 85;
            self.polygon(
                &[
                    (x, 211),
                    (x + f * 21, 211),
                    (x + f * 14, 222),
                    (x + f * 21, 235),
                    (x - f * 7, 235),
                    (x - f * 7, 214),
                ],
                0x292047,
            );
            self.polygon(
                &[
                    (x, 213),
                    (x + f * 16, 213),
                    (x + f * 10, 222),
                    (x + f * 16, 232),
                    (x - f * 5, 232),
                    (x - f * 5, 216),
                ],
                0x5c4381,
            );
        }
        self.rect(151, 201, 178, 31, 0x211b43);
        self.rect(153, 203, 174, 27, 0xffbd65);
        self.rect(154, 204, 172, 25, 0x382761);
        self.star(164, 216, 3, 0xffda7a);
        self.star(315, 216, 3, 0xffda7a);
        let glyphs = [
            [17, 17, 17, 21, 21, 27, 17], // W
            [31, 4, 4, 4, 4, 4, 31],      // I
            [30, 17, 17, 17, 17, 17, 30], // D
            [31, 16, 16, 30, 16, 16, 31], // E
            [14, 17, 17, 31, 17, 17, 17], // A
            [17, 18, 20, 24, 20, 18, 17], // K
            [4, 4, 4, 4, 4, 0, 4],        // !
        ];
        let mut x = 176;
        for letter in [0, 1, 2, 3, 7, 4, 0, 4, 5, 3, 6] {
            if letter == 7 {
                x += 10;
                continue;
            }
            for (y, &bits) in glyphs[letter].iter().enumerate() {
                for i in 0..5 {
                    if bits & (16 >> i) != 0 {
                        self.rect(
                            x + i * 2,
                            209 + y as i32 * 2,
                            2,
                            2,
                            if y > 4 { 0xffdb80 } else { 0xfff4ca },
                        );
                    }
                }
            }
            x += 12;
        }
        self.offset = (0, 0);
    }
}
