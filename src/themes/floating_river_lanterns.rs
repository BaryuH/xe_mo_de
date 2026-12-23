use crate::*;
use std::f32::consts::{PI, TAU};

pub const NAME: &str = "Hoa đăng trôi sông đêm";
pub const PALETTE: [Color; 5] = [0x090A0F, 0x1E2235, 0xB5651D, 0xF4A261, 0xFFE8A3];
struct Boat {
    lane: f32,
    z: f32,
    speed: f32,
    phase: f32,
}
pub struct Scene {
    t: f32,
    lanterns: Vec<Boat>,
}
impl Scene {
    fn lotus(&self, c: &mut Canvas, b: &Boat) {
        let w = c.w as f32;
        let h = c.h as f32 * 2.;
        let t = self.t;
        // Project equally spaced drift positions into depth; nearer lights grow and accelerate.
        let z = (b.z * 0.54 + 0.46 * b.z * b.z).clamp(0., 1.);
        let fade = smooth(0., 0.10, b.z) * smooth(1., 0.92, b.z);
        let u = 0.43
            + (b.lane - 0.5) * (0.53 + 0.45 * z)
            + 0.15 * z
            + 0.055 * (z * 6.2 + t * 0.18 + b.phase * 0.17).sin();
        let x = u * w;
        let y = h * (0.237 + 0.685 * z) + 0.28 * (self.t * 1.45 + b.phase).sin();
        let r = (h.min(w) * 0.112 * (0.27 + 0.87 * z)).max(1.1);
        let flame = 0.94 + 0.045 * (4.2 * t + b.phase).sin() + 0.045 * noise2(t * 3., b.phase);
        let value = fade * (0.65 + 0.35 * z) * flame;
        c.glow(x, y - r * 0.42, r * 3.1, c.p(0.50), value * 0.36);
        c.glow(x, y - r * 0.54, r * 1.58, c.p(0.76), value * 0.52);
        // Distorted specular streak. Separate waves break the streak into pieces.
        for j in 1..=(r * 3.7) as i32 {
            let f = j as f32 / (r * 3.7);
            let phase = j as f32 * 1.77 + b.phase;
            let caustic =
                (phase * 1.81 + t * 1.2).sin() * 0.28 + 0.64 + 0.2 * (phase - t * 1.74).cos();
            let dx = r * (0.17 + f * 0.43) * (phase + t * 1.58).sin();
            let width = (0.32 + 0.54 * caustic) * (1. - f * 0.52) * r;
            for i in -(width.ceil() as i32)..=width.ceil() as i32 {
                let k = (1. - (i as f32 / (width + 0.65)).abs()).max(0.) * (1. - f).powi(2);
                let a = k * caustic * value;
                if a > 0.065 {
                    c.half(
                        (x + dx).round() as i32 + i,
                        y as i32 + j,
                        c.p(0.125 + a * 0.74),
                    );
                }
            }
        }
        let light = |s: f32| c.pal.at(0.098 + value * s);
        let outer = light(0.59);
        let core = light(0.99);
        let amber = light(0.78);
        if r <= 1.78 {
            c.half(x as i32, y as i32, amber);
            c.dot(x, y - 0.85, core);
            c.dot(x + 0.5, y - 1.3, core);
            return;
        }
        // Folded petals bend outwards; pinched tips leave a dark gap at each side.
        let roll = 0.09 * (1.27 * t + b.phase).sin();
        for i in -(r.ceil() as i32)..=r.ceil() as i32 {
            let u = (x.floor() + i as f32 + 0.5 - x) / r;
            if u.abs() > 1. {
                continue;
            }
            let d = u.abs();
            let hull = 1. - d * d;
            let lip = y + r * (roll * u - 0.23 - 0.22 * d - 0.22 * (d * 6.4).cos().abs());
            let base = y + r * (0.22 * hull + roll * u - 0.45 * d.powi(4));
            for row in lip.ceil() as i32..=base as i32 {
                let f = sat((row as f32 - lip) / (base - lip).max(0.5));
                let fold = 0.081 * (u * 14.2 + f * 1.35).cos();
                let k = 0.29 + 0.33 * hull + 0.17 * (1. - f) + fold;
                c.half(x.floor() as i32 + i, row, c.p(0.09 + k * value));
            }
        }
        for side in [-1., 1.] {
            for (reach, lift, color) in [(0.98, 0.66, outer), (0.54, 0.89, amber)] {
                for i in 0..=(r * 3.) as i32 {
                    let f = i as f32 / (r * 3.);
                    let u = side * reach * f;
                    let v = roll * u - lift * f * f;
                    c.dot(x + u * r, y + v * r, color);
                    c.dot(x + u * r, y + (v - 0.27 * (PI * f).sin()) * r, color);
                }
            }
        }
        let wick = x + 0.12 * r * (t * 2.28 + b.phase).sin();
        c.line(x, y - 0.34 * r, wick, y - r * flame, core);
        c.dot(x + 0.5, y - 0.57 * r, core);
        c.dot(x - 0.5, y - 0.57 * r, core);
    }
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            t: 0.,
            lanterns: Vec::new(),
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, _: usize) {
        let mut rng = Rng::new(387126);
        self.lanterns.clear();
        let count = (w / 9).clamp(7, 17);
        for i in 0..count {
            let z = (i as f32 + 0.34) / count as f32;
            self.lanterns.push(Boat {
                z,
                lane: (i as f32 * 0.618034 + 0.14).fract(),
                speed: rng.range(0.023, 0.034),
                phase: rng.phase(),
            });
        }
    }
    fn update(&mut self, dt: f32) {
        self.t += dt;
        for l in &mut self.lanterns {
            l.z = (l.z + dt * l.speed * (1. + 0.17 * (self.t * 0.44 + l.phase).sin())).fract();
        }
        self.lanterns.sort_unstable_by(|a, b| a.z.total_cmp(&b.z));
    }
    fn render(&self, c: &mut Canvas) {
        let w = c.w as f32;
        let h = c.h as f32 * 2.;
        for x in 0..c.w {
            let u = x as f32 / w;
            let horizon = 0.16 + 0.035 * noise2(4. * u, 0.46) + 0.013 * noise2(u * 25., 2.2);
            for y in 0..c.h {
                let z = 2. * y as f32 / h;
                let k = if z < horizon {
                    0.16 + z * 0.72
                } else if z < 0.215 {
                    0.048
                } else {
                    let q = (x as f32 * 0.13 + 3.8 * y as f32 + self.t * (0.32 + 0.81 * z)).cos();
                    let sheen = 0.033 * (11. * u + 17. * z - self.t * 0.38).sin();
                    0.094 + 0.133 * (1. - z).powi(2) + 0.009 * (4. * q).round() + sheen
                };
                c.bg(x as i32, y as i32, c.p(k));
            }
        }
        for i in 0..(c.w / 5) {
            let a = i as f32;
            let x = w * (0.15 + a * 0.381966).fract();
            let y = h * 0.188;
            let s = 0.49 + 0.11 * (a * TAU * 0.62 + self.t * 0.42).cos();
            c.dot(x, y, c.p(s));
            c.glow(x, y, 1.65, c.p(0.58), 0.19);
        }
        for b in &self.lanterns {
            self.lotus(c, b)
        }
    }
}
