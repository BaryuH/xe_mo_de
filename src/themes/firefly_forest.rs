use crate::*;
use std::f32::consts::TAU;
pub const NAME: &str = "Rừng đom đóm đêm hè";
pub const PALETTE: [Color; 5] = [0x060D0A, 0x10281E, 0x2D6A4F, 0xB7E4C7, 0xE9FF70];

struct Fly {
    x: f32,
    y: f32,
    depth: f32,
    phase: f32,
    omega: f32,
}
pub struct Scene {
    t: f32,
    grove: Vec<Cell>,
    flies: Vec<Fly>,
}
impl Scene {
    fn trees(&self, c: &mut Canvas) {
        let mut rng = Rng::new(862146);
        let h = c.h as f32 * 2.;
        let w = c.w as f32;
        for j in 0..c.h {
            for i in 0..c.w {
                let u = i as f32 / w;
                let v = j as f32 / (h * 0.5);
                let clearing = sat(1. - ((u - 0.56) * 1.67).powi(2) - ((v - 0.48) * 1.41).powi(2));
                let mist = (0.17 + 0.062 * noise2(u * 3., v * 6.)) * clearing;
                c.bg(
                    i as i32,
                    j as i32,
                    c.p(0.103 + mist + 0.061 * (14. * u + 3. * v).sin().abs()),
                );
            }
        }
        // Nested forest edges leave a pool of clear space, open to the middle sky.
        for layer in 0..3 {
            let z = layer as f32 / 2.;
            let trunk = c.p(0.196 - 0.18 * z);
            for k in 0..(12 - 3 * layer) {
                let side = if k % 2 == 0 { 1. } else { -1. };
                let offset = (k / 2) as f32 / (6. - 1.5 * layer as f32);
                let x0 = w
                    * (0.50 + side * (0.51 - offset * (0.49 - 0.3 * z) + rng.range(-0.031, 0.031)));
                let r = (0.34 + z * z * w * 0.014) * rng.range(0.8, 1.35);
                let lean = rng.range(-0.082, 0.082) * w;
                let phi = rng.phase();
                for j in 0..c.h * 2 {
                    let y = j as f32 / h;
                    let x = x0 + lean * (1. - y) + 0.05 * r * (8. * y + phi).sin();
                    let width = r * (0.46 + y * 0.55 + 1.12 * smooth(0.78, 1., y));
                    let left = (x - width).round() as i32;
                    let right = (x + width).round() as i32;
                    for i in left..=right {
                        c.half(
                            i,
                            j as i32,
                            if i == left {
                                mix(trunk, c.p(0.37), 0.22)
                            } else {
                                trunk
                            },
                        )
                    }
                }
                for _ in 0..4 {
                    let sy = rng.range(0.16, 0.59);
                    let sx = x0 + lean * (1. - sy);
                    let dx = rng.range(0.052, 0.143) * w * if rng.unit() < 0.54 { -1. } else { 1. };
                    let dy = rng.range(0.07, 0.23) * h;
                    c.line(sx, sy * h, sx + dx * 0.46, sy * h - dy * 0.72, trunk);
                    c.line(
                        sx + dx * 0.46,
                        sy * h - dy * 0.72,
                        sx + dx,
                        sy * h - dy,
                        trunk,
                    );
                }
            }
        }
        for x in 0..c.w {
            let u = x as f32 / w;
            let boundary = 0.12
                + 0.26 * (2. * u - 1.).abs().powi(2)
                + 0.12 * noise2(7. * u, 0.13)
                + 0.053 * noise2(26. * u, 1.1);
            let ground = 0.86 + 0.09 * (u * 3.6).sin() + 0.052 * noise2(12. * u, 8.);
            for j in 0..c.h {
                let y = (j as f32 + 0.5) / c.h as f32;
                if y < boundary || y > ground {
                    let d = (y - boundary).abs().min((y - ground).abs());
                    let n = noise2(x as f32 * 0.33, y * 18.);
                    let v = 0.042 + 0.133 * smooth(0.16, 0., d) + n * 0.085;
                    c.put(
                        x as i32,
                        j as i32,
                        ramp(0.34 + 0.33 * n),
                        c.p(v),
                        c.p(v * 0.34),
                    );
                }
            }
            let foot = ground * h;
            if x % 2 == 1 {
                c.line(
                    x as f32,
                    foot,
                    x as f32 + rng.range(-1.2, 1.2),
                    foot - rng.range(0.5, 3.),
                    c.p(0.17),
                );
            }
        }
    }
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            t: 0.,
            grove: vec![],
            flies: vec![],
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, h: usize) {
        let mut c = Canvas::new(w, h, PALETTE);
        self.trees(&mut c);
        self.grove = c.cells;
        let mut rng = Rng::new(462943);
        self.flies.clear();
        for _ in 0..(w * h / 85).clamp(24, 68) {
            self.flies.push(Fly {
                x: rng.range(0.08, 0.91),
                y: rng.range(0.23, 0.88),
                depth: rng.range(0.26, 1.),
                phase: rng.phase(),
                omega: rng.range(0.43, 1.09),
            })
        }
        self.flies
            .sort_unstable_by(|a, b| a.depth.total_cmp(&b.depth));
    }
    fn update(&mut self, dt: f32) {
        self.t += dt;
    }
    fn render(&self, c: &mut Canvas) {
        c.cells.copy_from_slice(&self.grove);
        let h = c.h as f32 * 2.;
        let w = c.w as f32;
        // Low, cool pools of mist recede behind the warmer moving lights.
        for i in 0..5 {
            let k = i as f32;
            let phase = self.t * (0.103 + 0.023 * k) + k * 1.8;
            let x = w * (0.12 + 0.19 * k + 0.055 * phase.sin());
            let y = h * (0.64 + 0.113 * (phase * 0.83).cos());
            c.glow(x, y, h * 0.255, c.p(0.52), 0.128 + 0.06 * phase.cos());
        }
        for i in 0..(c.w / 3) {
            let u = i as f32 * 3. + 1.;
            let a = noise2(u * 0.37, 8.3);
            let height = (0.044 + 0.053 * (a + 1.)) * h;
            let bend = height * 0.33 * (1.2 * self.t + 0.24 * u).sin();
            let base = h - 0.5;
            c.line(u, base, u + bend * 0.28, base - height * 0.62, c.p(0.145));
            c.line(
                u + bend * 0.28,
                base - height * 0.62,
                u + bend,
                base - height,
                c.p(0.246 + 0.064 * a),
            );
        }
        for f in &self.flies {
            let t = self.t * f.omega;
            let z = f.depth;
            let a = f.phase;
            let x = (f.x + 0.088 * z * (t + a).sin() + 0.031 * noise2(a, t * 0.69)) * w;
            let y = (f.y + 0.105 * z * (1.67 * t - a).sin() + 0.04 * noise2(t * 0.53, a)) * h;
            let breath =
                (0.5 + 0.5 * (2.72 * t + 2.11 * a + 0.4 * noise2(t * 0.3, a)).sin()).powi(3);
            let intensity = (0.081 + 0.919 * breath) * (0.43 + 0.57 * z);
            let r = 1.32 + z * z * h * 0.088;
            c.glow(x, y, r * 1.82, c.p(0.68), intensity * 0.22);
            c.glow(x, y, r, c.p(0.98), intensity * 0.49);
            let col = c.p(0.44 + 0.32 * z + 0.44 * intensity);
            c.dot(x, y, col);
            if intensity > 0.4 && z > 0.73 {
                let radius = 0.30 + 0.21 * intensity;
                for k in 0..5 {
                    let (s, cos) = (TAU * k as f32 / 5.).sin_cos();
                    c.dot(x + cos * radius, y + s * radius, col)
                }
            }
        }
    }
}
