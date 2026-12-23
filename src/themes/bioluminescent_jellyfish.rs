use crate::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const NAME: &str = "Sứa phát quang biển sâu";
pub const PALETTE: [Color; 5] = [0x030519, 0x081634, 0x0b638c, 0x58e6f1, 0xcd91ff];

pub struct Scene {
    time: f64,
    height: f32,
    water: Vec<Cell>,
    plankton: Vec<Particle>,
}

// The bell snaps shut, glides, then very slowly refills. Subtract the
// tracking camera's mean ascent so each stroke returns to the same depth.
fn stroke(phase: f32) -> (f32, f32) {
    let p = phase.rem_euclid(1.0);
    let closed = smooth(0.0, 0.19, p) * smooth(0.88, 0.24, p);
    let lift = 0.72 * smooth(0.025, 0.39, p) + 0.28 * smooth(0.07, 0.84, p);
    (closed, 1.16 * (lift - p - 0.22))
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
        let (closed, rise) = stroke(self.phase);
        let r = self.r;
        let x = self.x;
        let y = self.y - r * rise;
        let w = r * (1.0 - 0.216 * closed);
        let h = r * (0.735 + 0.228 * closed);
        let power = self.light * (0.89 + 0.11 * closed);
        let pearl = mix(self.body, 0xfff8fe, 0.76);
        let roll = TAU * self.phase;
        let rim = |angle: f32| {
            let lobes = if r > 6.0 { 12.0 } else { 8.0 };
            0.172 + 0.056 * (angle * lobes - roll).cos() + 0.024 * (4.0 * angle + roll).sin()
        };

        c.glow(x, y - 0.24 * r, 2.89 * r, self.body, 0.134 * power);
        c.glow(
            x + 0.21 * w,
            y + 0.21 * r,
            1.64 * r,
            self.fringe,
            0.185 * power,
        );
        c.glow(
            x - 0.26 * w,
            y - 0.56 * h,
            1.24 * r,
            self.body,
            0.215 * power,
        );

        // Optical thickness increases at the silhouette. Wash the background
        // rather than filling an opaque bell; plankton can show through it.
        let top = ((y - h - 0.23 * w - 1.0) * 0.5) as usize;
        let bottom = (((y + 0.43 * r) * 0.5) as usize + 1).min(c.h);
        for j in top..bottom {
            for i in (x - w - 0.5) as usize..((x + w + 0.5) as usize + 1).min(c.w) {
                let dx = i as f32 + 0.5 - x;
                let u = dx / w;
                let v = (y + self.tilt * dx - 2.0 * j as f32 - 1.0) / h;
                let d = u * u + v.max(0.0).powi(2);
                let coverage = sat(0.5 + (1.0 - d) * w * 0.45) * sat(0.5 + (0.17 + v) * h * 0.5);
                if coverage == 0.0 {
                    continue;
                }
                let shoulder = (-9.0 * (u + 0.34).powi(2) - 21.0 * (v - 0.71).powi(2)).exp();
                let skirt = (-26.0 * v.powi(2)).exp();
                let density = 0.13 + 0.34 * d + 0.36 * shoulder + 0.28 * skirt;
                let tint = mix(self.body, self.fringe, 0.62 * skirt + 0.24 * u);
                let cell = &mut c.cells[j * c.w + i];
                cell.bg = mix(
                    cell.bg,
                    mix(tint, pearl, 0.61 * shoulder),
                    power * coverage * density,
                );
            }
        }

        let steps = (w * 10.0).ceil().max(8.0) as usize;
        for i in 0..=steps {
            let a = FRAC_PI_2 * (2.0 * i as f32 / steps as f32 - 1.0);
            let (s, z) = a.sin_cos();
            let dx = w * s;
            let back = y + self.tilt * dx - 0.144 * r * z;
            c.dot(x + dx, back, scale(self.fringe, 0.56 * power));
        }
        self.tentacles(c, power);

        // The meridians share an apex but fan out as the bell inflates.
        let pairs = (r * 0.29).clamp(1.0, 3.0) as i32;
        let n = (3.2 * h).ceil() as usize;
        for side in -pairs..=pairs {
            if side == 0 {
                continue;
            }
            let a = FRAC_PI_2 * side as f32 / (pairs as f32 + 0.96);
            let (lane, z) = a.sin_cos();
            let hem = r * z * rim(a);
            for i in 1..n {
                let t = i as f32 / n as f32;
                let (spread, lift) = (FRAC_PI_2 * t).sin_cos();
                let dx = w * (lane * spread - 0.067 * (1.0 - spread));
                let sy = y + self.tilt * dx - h * lift + hem * t * t;
                let dye = mix(self.body, self.fringe, t * t);
                let shine = 0.78 + 0.13 * lift + 0.09 * (t * 8.5 - roll + a).cos();
                c.dot(
                    x + dx,
                    sy,
                    scale(mix(dye, pearl, 0.27 + 0.28 * lift), power * shine),
                );
            }
        }

        for i in 0..=steps {
            let a = FRAC_PI_2 * (2.0 * i as f32 / steps as f32 - 1.0);
            let (s, z) = a.sin_cos();
            let dx = w * s;
            let base = y + self.tilt * dx;
            let lip = rim(a);
            let sy = base + r * z * lip;
            let edge = mix(self.fringe, pearl, 0.16 + 0.76 * smooth(0.11, 0.24, lip));
            c.dot(x + dx, sy, scale(edge, power));
            let crown = mix(self.body, pearl, z * (0.84 - 0.55 * s));
            c.dot(x + dx, base - h * z, scale(crown, power));
            if r > 6.0 && i % 7 == 3 && z > 0.49 {
                c.dot(
                    x + 0.87 * dx,
                    base - 0.78 * h * z,
                    scale(pearl, 0.81 * power),
                );
            }
        }
    }

    fn tentacles(&self, c: &mut Canvas, power: f32) {
        let r = self.r;
        let pairs = (0.32 * r).clamp(1.0, 4.0) as i32;
        for k in 0..2 * pairs {
            let lane = (k as f32 + 0.5) / pairs as f32 - 1.0;
            let seed = 2.4 * k as f32;
            let ribbon = lane.abs() < 0.27 && r > 5.5;
            let length = if ribbon {
                2.07 + lane
            } else {
                3.12 - 0.94 * lane.abs() + 0.39 * seed.sin()
            };
            let count = (length * r * 3.0).ceil() as usize;
            let dye = mix(
                mix(self.body, self.fringe, 0.46 + 0.43 * seed.cos()),
                0xebfcff,
                0.26,
            );
            for i in 0..=count {
                let t = i as f32 / count as f32;
                let z = length * t;
                // Each link follows the contraction and lift of its parent
                // with a delay. The pulse stretches the tail before it recoils.
                let phase = self.phase - z * (0.156 + 0.022 * lane);
                let (closed, rise) = stroke(phase);
                let root = lane * 0.94 * (1.0 - 0.216 * closed);
                let sweep = self.current - 1.58 * z;
                let wave = TAU * phase - 2.76 * z + seed;
                let bend = 0.36 * sweep.sin() + 0.17 * wave.sin() + 0.058 * (wave - 3.1 * z).cos();
                let dx = root * (1.0 - 0.37 * t) + bend * smooth(0.0, 0.89, z);
                let x = self.x + r * dx;
                let y = self.y + r * (z - rise + self.tilt * root + 0.045);
                if y >= 2.0 * c.h as f32 {
                    break;
                }
                let light = power
                    * (0.86 + 0.14 * (TAU * phase - 5.0 * z).cos())
                    * (1.12 - 0.19 * t)
                    * smooth(1.08, 0.64, t);
                // Scatter a little light along the whole strand, not just the bell.
                if i % 3 == 0 {
                    c.glow(x, y, 1.6 + 0.085 * r, dye, 0.12 * light);
                }
                if ribbon {
                    let fold = (2.0 * wave - 3.7 * z).sin();
                    let fan = r * (0.076 + 0.058 * fold) * (1.0 - t * t);
                    c.glow(x, y, 0.33 * r, dye, 0.35 * light / r);
                    c.dot(x - fan, y, scale(dye, light * (0.9 + 0.16 * fold)));
                    c.dot(x + fan, y, scale(self.fringe, light * (0.9 - 0.16 * fold)));
                } else {
                    c.dot(x, y, mix(PALETTE[1], dye, light));
                }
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
                let ray = i as f32 / w as f32 + 0.16 * depth;
                let shaft = 0.10
                    + 0.091 * noise2(7.0 * ray, depth * 0.43)
                    + 0.035 * noise2(26.0 * ray, 2.0)
                    + 0.10 * (-21.0 * (ray - 0.45).powi(2)).exp();
                let blue = mix(water, PALETTE[2], shaft * (1.0 - depth).powi(2));
                self.water.push(Cell::solid(blue));
            }
        }
        let mut rng = Rng::new(0x51ab_3dfc);
        self.plankton.clear();
        self.plankton.reserve(w * h / 39);
        for _ in 0..w * h / 39 {
            let z = rng.unit();
            self.plankton.push(Particle {
                x: rng.range(0.0, w as f32),
                y: rng.range(0.0, self.height),
                z,
                vy: 0.23 + 1.32 * z,
                phase: rng.phase(),
                ..Particle::default()
            });
        }
    }

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
        for p in &mut self.plankton {
            p.phase = (p.phase + dt * (0.41 + 0.69 * p.z)) % TAU;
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
            let x = p.x + (0.58 + p.z) * p.phase.sin();
            let y = p.y;
            let light = (0.21 + 0.57 * p.z * p.z) * (0.72 + 0.28 * (2.0 * p.phase).cos());
            let color = mix(PALETTE[3], PALETTE[4], p.z * 0.58);
            if p.z > 0.90 {
                c.glow(x, y, 3.4, color, 0.17 * light);
            }
            c.dot(x, y, scale(color, light));
        }

        let radius = (0.194 * h).min(0.175 * w).max(0.5);
        let mut swim =
            |x: f32, y: f32, size: f32, period: f64, offset: f32, hue: f32, light: f32| {
                let cycle = self.time / period;
                let phase = cycle.fract() as f32 + offset;
                let current = TAU * ((cycle / 4.7).fract() as f32 + offset);
                let tide = TAU * ((cycle / 7.3).fract() as f32 + offset);
                let r = size * radius;
                Jelly {
                    x: w * x + r * 0.44 * current.sin(),
                    y: h * y + r * 0.49 * tide.sin(),
                    r,
                    tilt: 0.16 * current.cos(),
                    phase,
                    current,
                    body: mix(PALETTE[3], PALETTE[4], hue),
                    fringe: mix(PALETTE[4], PALETTE[3], hue),
                    light,
                }
                .draw(c);
            };
        if w >= 48.0 && h >= 25.0 {
            swim(0.616, 0.169, 0.405, 2.93, 0.36, 0.17, 0.53);
        }
        swim(0.762, 0.536, 0.682, 3.57, 0.82, 0.99, 0.90);
        swim(0.327, 0.335, 1.0, 4.13, 0.058, 0.0, 1.0);
    }
}
