use crate::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const NAME: &str = "Sứa phát quang biển sâu";
pub const PALETTE: [Color; 5] = [0x03071E, 0x0A1128, 0x0077B6, 0x48CAE4, 0xC77DFF];

pub struct Scene {
    time: f64,
    height: f32,
    water: Vec<Cell>,
    plankton: Vec<Particle>,
}

// The bell closes before peak speed. Integrate a short jet and a longer
// coasting tail, subtracting the mean ascent of the tracking camera.
fn stroke(phase: f32) -> (f32, f32) {
    let p = phase.rem_euclid(1.0);
    let closed = smooth(0.0, 0.18, p) * (1.0 - smooth(0.21, 0.84, p));
    let rise = 0.76 * smooth(0.0, 0.4, p) + 0.24 * smooth(0.06, 0.86, p) - p;
    (closed, rise - 0.24)
}

struct Jelly {
    x: f32,
    y: f32,
    r: f32,
    tilt: f32,
    phase: f32,
    current: f32,
    body: Color,
    fringe: Color,
    light: f32,
}

impl Jelly {
    fn draw(&self, c: &mut Canvas) {
        let r = self.r;
        let (closed, rise) = stroke(self.phase);
        let x = self.x;
        let y = self.y - r * rise;
        let w = r * (1.0 - 0.24 * closed);
        let h = r * (0.77 + 0.22 * closed);
        let power = self.light * (0.88 + 0.12 * closed);
        let crown = mix(self.body, 0xffffff, 0.46);
        c.glow(x, y - 0.25 * r, 2.45 * r, self.body, 0.13 * power);
        c.glow(x, y - 0.18 * r, 1.09 * r, self.fringe, 0.21 * power);

        // A thin wash inside the dome preserves the light and specks behind it.
        for j in ((y - h - 0.2 * r) * 0.5) as usize..(((y + 0.35 * r) * 0.5) as usize + 1).min(c.h)
        {
            for i in (x - w) as usize..((x + w) as usize + 1).min(c.w) {
                let dx = i as f32 + 0.5 - x;
                let u = dx / w;
                let v = (2.0 * j as f32 + 1.0 - y - self.tilt * dx) / h;
                let d = u * u + v * v;
                let coverage = sat(0.5 + (1.0 - d) * w * 0.45) * sat(0.5 + (0.14 - v) * h * 0.5);
                let cell = &mut c.cells[j * c.w + i];
                cell.bg = mix(cell.bg, self.body, coverage * (0.13 + 0.17 * d) * power);
            }
        }

        let steps = (w * 8.0).ceil() as usize;
        for i in 0..=steps {
            let a = FRAC_PI_2 * (2.0 * i as f32 / steps as f32 - 1.0);
            let (u, v) = a.sin_cos();
            let dx = w * u;
            c.dot(
                x + dx,
                y + self.tilt * dx - 0.14 * r * v,
                scale(self.fringe, 0.47 * power),
            );
        }
        self.tentacles(c, power);

        // Refracted meridians run from the apex to the scalloped skirt.
        let ribs = (r * 0.23).min(3.0) as i32;
        for side in -ribs..=ribs {
            if side == 0 {
                continue;
            }
            let spread = side as f32 / (ribs as f32 + 0.4);
            let n = (h * 1.35) as usize;
            for k in 1..n {
                let t = k as f32 / n as f32;
                let dx = w * spread * (FRAC_PI_2 * t).sin();
                let dye = mix(self.body, self.fringe, t);
                c.dot(
                    x + dx,
                    y + self.tilt * dx - h * (1.0 - t * t),
                    scale(dye, power * (0.67 - 0.26 * t)),
                );
            }
        }
        for i in 0..=steps {
            let a = FRAC_PI_2 * (2.0 * i as f32 / steps as f32 - 1.0);
            let (u, v) = a.sin_cos();
            let dx = w * u;
            let base = y + self.tilt * dx;
            let edge = mix(self.body, crown, v * (0.8 - 0.44 * u));
            c.dot(x + dx, base - h * v, scale(edge, power));
            let scallop = (a * 14.0).cos();
            let lip = base + r * v * (0.145 + 0.038 * scallop);
            let edge = mix(self.fringe, crown, 0.38 + 0.34 * scallop);
            c.dot(x + dx, lip, scale(edge, power));
        }
    }

    fn tentacles(&self, c: &mut Canvas, power: f32) {
        let r = self.r;
        let pairs = (r * 0.32).clamp(2.0, 5.0) as i32;
        for k in 0..2 * pairs {
            let lane = (k as f32 + 0.5) / pairs as f32 - 1.0;
            let seed = k as f32 * 2.4 + self.current;
            let length = 2.91 - 1.04 * lane.abs() + 0.34 * (k as f32 * 4.1).cos();
            let count = (length * r * 2.1).ceil() as usize;
            let arm = lane.abs() < 0.31 && r > 6.0;
            let color = mix(self.body, self.fringe, 0.5 + 0.46 * (k as f32 * 2.4).sin());
            for i in 0..=count {
                let t = i as f32 / count as f32;
                let z = length * t;
                // Each point inherits the bell's width and lift at emission;
                // the slower broad current carries all the filaments together.
                let (closed, rise) = stroke(self.phase - 0.13 * z);
                let root = lane * (0.84 - 0.20 * closed);
                let wave = TAU * self.phase - 3.6 * z + seed;
                let drift = 0.28 * (self.current - 1.65 * z).sin() + 0.14 * wave.sin();
                let dx = root * (1.0 - 0.28 * t) + drift * sat(z * 1.4);
                let x = self.x + r * dx;
                let y = self.y + r * (z - rise + self.tilt * root + 0.06);
                if y >= 2.0 * c.h as f32 {
                    break;
                }
                let intensity = power * (0.81 - 0.61 * t) * (0.87 + 0.13 * (wave * 2.0).cos());
                if arm && t < 0.77 {
                    let curl = (2.6 * wave).sin() * r * 0.105 * (1.0 - t);
                    c.dot(x + curl, y, scale(self.fringe, 0.65 * intensity));
                }
                c.dot(x, y, scale(color, intensity));
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            time: 0.0,
            height: 0.0,
            water: Vec::new(),
            plankton: Vec::new(),
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.height = 2.0 * h as f32;
        self.water.clear();
        self.water.reserve(w * h);
        for j in 0..h {
            let depth = (j as f32 + 0.5) / h as f32;
            let water = mix(PALETTE[1], PALETTE[0], depth);
            for i in 0..w {
                let ray = i as f32 / w as f32 + 0.19 * depth;
                let shaft = 0.075
                    + 0.05 * noise2(7.0 * ray, depth * 0.35)
                    + 0.024 * noise2(25.0 * ray, 2.0);
                self.water.push(Cell::solid(mix(
                    water,
                    PALETTE[2],
                    shaft * (1.0 - depth).powi(2),
                )));
            }
        }
        let mut rng = Rng::new(0x51ab_3dfc);
        self.plankton.clear();
        for _ in 0..w * h / 34 {
            let z = rng.unit();
            self.plankton.push(Particle {
                x: rng.range(0.0, w as f32),
                y: rng.range(0.0, self.height),
                z,
                vy: 0.28 + 1.26 * z,
                phase: rng.phase(),
                ..Particle::default()
            });
        }
    }

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
        for p in &mut self.plankton {
            p.phase = (p.phase + dt * (0.46 + p.z)) % TAU;
            p.y = (p.y + dt * p.vy) % self.height;
        }
    }

    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        let w = c.w as f32;
        let h = self.height;
        c.cells.copy_from_slice(&self.water);
        for p in &self.plankton {
            let x = p.x + (0.7 + p.z) * p.phase.sin();
            let y = p.y;
            let light = (0.22 + 0.55 * p.z * p.z) * (0.74 + 0.26 * (2.0 * p.phase).cos());
            let color = mix(PALETTE[3], PALETTE[4], p.z * 0.58);
            if p.z > 0.91 {
                c.glow(x, y, 2.8, color, 0.14 * light);
            }
            c.dot(x, y, scale(color, light));
        }

        let radius = (0.166 * h).min(0.157 * w).max(0.5);
        let wide = w >= 1.55 * h && w >= 70.0;
        let mut swim =
            |x: f32, y: f32, size: f32, period: f64, offset: f32, hue: f32, light: f32| {
                let phase = (self.time / period).fract() as f32 + offset;
                let current = TAU * ((self.time / (period * 4.7)).fract() as f32 + offset);
                let tide = TAU * ((self.time / (period * 7.3)).fract() as f32 + offset);
                let r = size * radius;
                Jelly {
                    x: w * x + r * 0.36 * current.sin(),
                    y: h * y + r * 0.54 * tide.sin(),
                    r,
                    tilt: 0.13 * current.cos(),
                    phase,
                    current,
                    body: mix(PALETTE[3], PALETTE[4], hue),
                    fringe: mix(PALETTE[4], PALETTE[3], hue),
                    light,
                }
                .draw(c);
            };
        if wide {
            swim(0.105, 0.62, 0.47, 2.92, 0.58, 0.63, 0.58);
        }
        if w >= 32.0 && h >= 22.0 {
            swim(0.61, 0.17, 0.42, 2.67, 0.37, 0.12, 0.50);
        }
        swim(0.765, 0.50, 0.73, 3.42, 0.81, 0.96, 0.90);
        swim(
            if wide { 0.36 } else { 0.30 },
            0.339,
            1.0,
            3.91,
            0.035,
            0.0,
            1.0,
        );
    }
}
