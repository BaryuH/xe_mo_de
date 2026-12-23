use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Vườn cát Thiền (Karesansui)";
pub const PALETTE: [Color; 5] = [0x141414, 0x2E2E2E, 0x6E6E6E, 0xB8B8B8, 0xEAE6DF];

struct Stone {
    x: f32,
    y: f32,
    radius: f32,
    depth: f32,
    lean: f32,
    height: f32,
}

const STONES: [Stone; 3] = [
    Stone {
        x: -0.155,
        y: -0.048,
        radius: 0.122,
        depth: 0.112,
        lean: 0.27,
        height: 1.0,
    },
    Stone {
        x: 0.103,
        y: 0.087,
        radius: 0.094,
        depth: 0.071,
        lean: -0.32,
        height: 0.68,
    },
    Stone {
        x: 0.226,
        y: -0.073,
        radius: 0.053,
        depth: 0.048,
        lean: 0.11,
        height: 0.55,
    },
];

fn soft_min(a: f32, b: f32, width: f32) -> f32 {
    let overlap = (width - (a - b).abs()).max(0.0);
    a.min(b) - overlap * overlap * (0.25 / width)
}

// Merge the individual wells more broadly with distance. The outer level sets
// join the two banks of a straight rake pass, bending around the whole group.
fn potential(x: f32, y: f32) -> f32 {
    let [a, b, c] = STONES.each_ref().map(|s| {
        let dx = x - s.x;
        let dy = y - s.y;
        (dx * dx + dy * dy).sqrt() - 0.5 * (s.radius + s.depth)
    });
    let span = 0.065 + 0.235 * smooth(0.0, 0.29, a.min(b).min(c));
    let basin = soft_min(a, soft_min(b, c, span), span) - 0.145;
    let bank = (y * y + 0.00045).sqrt();
    soft_min(basin, bank, 0.19)
}

impl Stone {
    // Return the exposed stone value, or attenuate the light on the sand.
    fn sample(&self, x: f32, y: f32, light: &mut f32) -> Option<f32> {
        let u = (x - self.x) / self.radius;
        let v = (y - self.y) / self.depth;
        if !(-1.9..2.6).contains(&u) || !(-1.9..2.2).contains(&v) {
            return None;
        }
        let sx = u - 0.63 * self.height;
        let sy = v - 0.44 * self.height;
        let cast = 0.73 * sx * sx + sy * sy - 0.38 * sx * sy;
        *light *= 1.0 - 0.35 * smooth(1.78, 0.55, cast);

        let a = u + self.lean * v + 0.09 * v * v;
        let b = v - 0.13 * u * u + 0.07 * u;
        let r2 = a * a + b * b;
        if r2 > 2.8 {
            return None;
        }
        let grain = noise2(43.0 * x, 43.0 * y);
        let edge = 0.72 * r2 + 0.28 * (a * a * a * a + b * b * b * b) + 0.072 * grain;
        if edge > 1.0 {
            *light *= 1.0 - 0.49 * smooth(2.4, 1.0, edge);
            return None;
        }

        // The lowest supporting plane cuts a broad facet into the rounded cap.
        let mut roof = 0.80 - 0.12 * a - 0.10 * b;
        let mut face = 0.54;
        for (plane, value) in [
            (1.37 + 0.84 * a + 0.59 * b, 0.64),
            (1.25 - 0.28 * a + 0.85 * b, 0.46),
            (1.23 + 0.95 * a - 0.24 * b, 0.42),
            (1.19 - 0.93 * a + 0.16 * b, 0.22),
            (1.22 - 0.64 * a - 0.76 * b, 0.12),
            (1.15 + 0.31 * a - 0.89 * b, 0.26),
        ] {
            if plane < roof {
                roof = plane;
                face = value;
            }
        }
        let dome = 0.31 + 0.20 * (1.0 - edge).sqrt() - 0.24 * a - 0.27 * b;
        let mineral = 0.037 * grain + 0.048 * noise2(170.0 * x, 170.0 * y);
        let shade = lerp(face, dome, 0.44) - 0.085 * edge + mineral;
        Some(shade * (0.78 + 0.22 * self.height))
    }
}

#[derive(Default)]
struct Grain {
    base: f32,
    cosine: f32,
    sine: f32,
    wave: f32,
}

impl Grain {
    fn bake(x: f32, y: f32, unit: f32, frequency: f32, sky: f32) -> Self {
        let mut grain = Self::default();
        // Integrate the contour in quadrature over each half cell so thin
        // stone edges and oblique furrows stay smooth as the phase changes.
        for oy in [-0.25, 0.25] {
            for ox in [-0.25, 0.25] {
                let px = x + ox * unit;
                let py = y + (oy - 0.105 * ox) * unit * 1.14;
                let mut light = 1.0;
                if let Some(value) = STONES.iter().find_map(|s| s.sample(px, py, &mut light)) {
                    grain.base += 0.25 * value;
                    continue;
                }
                let phase = frequency * potential(px, py);
                let (sin, cos) = phase.sin_cos();
                let strength = 0.25 * light * (0.075 + 0.015 * smooth(0.64, 0.18, px.abs()));
                grain.base += 0.25 * sky * light;
                grain.cosine += strength * cos;
                grain.sine += strength * sin;
                grain.wave += 0.25 * (0.31 * phase + 1.8 * px - 0.9 * py);
            }
        }
        grain
    }

    fn tone(&self, time: f32) -> f32 {
        if self.cosine == 0.0 && self.sine == 0.0 {
            return self.base;
        }
        let offset = 0.98 * (self.wave - time).sin();
        let (sin, cos) = offset.sin_cos();
        let ridge = self.cosine * cos - self.sine * sin;
        self.base + ridge * (1.0 - 2.4 * ridge)
    }
}

pub struct Scene {
    sand: Vec<Grain>,
    time: f32,
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            sand: Vec::new(),
            time: 0.0,
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.sand.clear();
        self.sand.reserve(w * h * 2);
        let width = w as f32;
        let height = (h * 2) as f32;
        let size = height.min(width * 0.83).max(1.0);
        let unit = 1.0 / size;
        let pitch = (size * 0.058).max(3.3);
        let frequency = TAU * size / pitch;
        for row in 0..h * 2 {
            let sy = row as f32 + 0.5;
            for col in 0..w {
                let sx = col as f32 + 0.5;
                let x = (sx - width * 0.436) * unit;
                let y = ((sy - height * 0.516) * unit - 0.105 * x) * 1.14;
                let sky = 0.935 - 0.049 * sx / width - 0.061 * sy / height
                    + 0.017 * noise2(1.8 * x, 1.8 * y)
                    + 0.018 * noise2(0.77 * sx, 0.77 * sy);
                self.sand.push(Grain::bake(x, y, unit, frequency, sky));
            }
        }
    }

    fn update(&mut self, dt: f32) {
        self.time = (self.time + dt * (TAU / 32.0)) % TAU;
    }

    fn render(&self, c: &mut Canvas) {
        for y in 0..c.h {
            let row = 2 * y * c.w;
            for x in 0..c.w {
                let top = c.p(self.sand[row + x].tone(self.time));
                let bottom = c.p(self.sand[row + x + c.w].tone(self.time));
                c.block(x as i32, y as i32, top, bottom);
            }
        }
    }
}
