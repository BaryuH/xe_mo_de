use crate::*;

pub const NAME: &str = "Bản đồ địa hình sống";
pub const PALETTE: [Color; 5] = [0x0B1011, 0x164A4B, 0x2C7A7B, 0x81E6D9, 0xF6F3EA];
const LABELS: [&str; 13] = [
    "100", "150", "200", "250", "300", "350", "400", "450", "500", "550", "600", "650", "700",
];

struct Elevation {
    row: usize,
    seed_x: f32,
    level: usize,
    last: Option<f32>,
}

pub struct Scene {
    z: f32,
    w: usize,
    h: usize,
    nx: usize,
    ny: usize,
    field: Vec<f32>,
    labels: Vec<Elevation>,
}
impl Scene {
    fn contour(k: usize) -> f32 {
        (k as f32 - 6.) * 0.119
    }
    fn sample(&mut self) {
        // One sample per cell. The contour intersections retain subpixel precision.
        let spacing = (self.h as f32 * 1.32).max(27.);
        let drift = 0.092 * (self.z * 2.1).sin();
        for j in 0..self.ny {
            let y = 2. * j as f32 / spacing;
            for i in 0..self.nx {
                let x = i as f32 / spacing + drift;
                // Warp the two octaves together so saddles migrate without the
                // fine detail boiling independently of their parent ridges.
                let bend = noise3(
                    (x - drift * 0.72) * 0.68 + 3.1,
                    y * 0.68 - 1.2,
                    self.z * 0.51,
                );
                let a = x + 0.134 * bend;
                let b = y + 0.109 * bend;
                self.field[j * self.nx + i] = 0.78 * noise3(a + 8.1, b - 4.7, self.z + 0.15)
                    + 0.21 * noise3(a * 2.04 + 3.5, b * 2.04 + 2.82, self.z + 1.82)
                    + 0.046 * noise3(a * 4.3 - 0.12, b * 4.3, self.z + 7.);
            }
        }
        // Stick lettering to a particular isoline until it leaves the local
        // neighbourhood. Never choose a fresh random label on a new frame.
        for tag in &mut self.labels {
            let row = &self.field[tag.row * self.nx..(tag.row + 1) * self.nx];
            let seek = tag.last.unwrap_or(tag.seed_x);
            let mut distance = self.w as f32 * 0.18;
            let mut pick = None;
            for (i, pair) in row.windows(2).enumerate() {
                if i < 3 || i + 4 >= self.w {
                    continue;
                }
                for level in [3, 6, 9] {
                    if tag.last.is_some() && tag.level != level {
                        continue;
                    }
                    let v = Self::contour(level);
                    if (pair[0] >= v) == (pair[1] >= v) {
                        continue;
                    }
                    let x = i as f32 + (v - pair[0]) / (pair[1] - pair[0]);
                    let d = (x - seek).abs();
                    if d < distance {
                        distance = d;
                        pick = Some(x);
                        tag.level = level;
                    }
                }
            }
            tag.last = pick;
        }
    }
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            z: 0.,
            w,
            h,
            nx: 0,
            ny: 0,
            field: vec![],
            labels: vec![],
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, h: usize) {
        self.w = w;
        self.h = h;
        self.nx = w + 1;
        self.ny = h + 1;
        self.field.resize(self.nx * self.ny, 0.);
        self.labels.clear();
        if w >= 32 && h >= 12 {
            let count = if w < 65 {
                1
            } else if w < 110 {
                2
            } else {
                3
            };
            for &(u, v) in &[(0.34, 0.39), (0.69, 0.72), (0.78, 0.18)][..count] {
                self.labels.push(Elevation {
                    row: (h as f32 * v) as usize,
                    seed_x: w as f32 * u,
                    level: 6,
                    last: None,
                });
            }
        }
        self.sample();
    }
    fn update(&mut self, dt: f32) {
        self.z += dt * 0.032;
        self.sample()
    }
    fn render(&self, c: &mut Canvas) {
        // Raking light from the north-west gently models the terrain between lines.
        for j in 0..self.h {
            for i in 0..self.w {
                let k = j * self.nx + i;
                let a = self.field[k];
                let slope =
                    (self.field[k + 1] - a + 0.5 * (self.field[k + self.nx] - a)) * self.h as f32;
                let light = 0.093 + a * 0.124 + 0.011 * slope;
                c.bg(i as i32, j as i32, c.p((light * 128.).round() / 128.));
            }
        }
        let minor = (0..LABELS.len()).filter(|k| k % 3 != 0 && (self.h >= 22 || k % 2 == 0));
        for level in minor.chain((0..LABELS.len()).step_by(3)) {
            let z = Self::contour(level);
            let major = level % 3 == 0;
            let tone = if major {
                0.67 + z * 0.202
            } else {
                0.35 + z * 0.126
            };
            let color = c.p(tone);
            marching_squares(&self.field, self.nx, z, |x0, y0, x1, y1| {
                c.line(x0, 2. * y0, x1, 2. * y1, color);
            });
        }
        for tag in &self.labels {
            if let Some(x) = tag.last {
                let x = x.round() as i32;
                let row = tag.row as i32;
                for i in -2..=2 {
                    c.bg(x + i, row, c.p(0.07))
                }
                c.text(x - 1, row, LABELS[tag.level], c.p(0.81));
            }
        }
    }
}
