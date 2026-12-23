use crate::*;
pub const NAME: &str = "Lò sưởi củi bập bùng";
pub const PALETTE: [Color; 5] = [0x1A0805, 0x8B1E0F, 0xE85D04, 0xFAA307, 0xFFF3B0];

pub struct Scene {
    w: usize,
    hearth: usize,
    heat: Vec<f32>,
    embers: Pool,
    rng: Rng,
    t: f32,
    lag: f32,
}
impl Scene {
    fn tick(&mut self) {
        let w = self.w;
        let h = self.hearth;
        let dt = 1. / 30.;
        self.t += dt;
        let wind = 0.48 * (self.t * 1.7).sin() + 0.26 * noise2(self.t * 0.75, 3.);
        // Bottom coals feed travelling plumes. Read the untouched row below
        // before overwriting it; buoyancy transports exactly one row per step.
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let bed = smooth(0.31, 0.19, (u - 0.5).abs());
            let core =
                0.84 + 0.32 * noise2(u * 9., self.t * 1.1) + 0.12 * (self.t * 4. + u * 37.).sin();
            self.heat[h * w + x] = bed * core;
        }
        for y in 0..h {
            let height = (h - y) as f32 / h as f32;
            let gust = wind + 0.38 * (self.t * 3. - height * 6.).sin();
            for x in 1..w.saturating_sub(1) {
                let k = y * w + x;
                let a = k + w;
                let cool = (0.46 + 2.6 * self.rng.unit() + height * 0.7) / h as f32;
                let src = if self.rng.unit() < 0.5 + gust * 0.33 {
                    a - 1
                } else {
                    a + 1
                };
                let convection = self.heat[a] * 0.50
                    + self.heat[src] * 0.31
                    + 0.095 * (self.heat[a - 1] + self.heat[a + 1]);
                self.heat[k] = (convection - cool).max(0.);
            }
        }
        if self.rng.unit() < 0.23 {
            self.embers.spawn(Particle {
                x: self.rng.range(0.27, 0.73),
                y: 0.83,
                z: self.rng.range(0.65, 1.),
                vy: self.rng.range(-0.52, -0.19),
                life: self.rng.range(0.65, 2.2),
                phase: self.rng.phase(),
                ..Particle::default()
            });
        }
        self.embers.advance(dt, |p, dt| {
            p.vx = wind * 0.067 + 0.041 * (p.phase + 6. * p.life).sin();
            p.vy *= 1. - 0.35 * dt;
        });
    }
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            w,
            hearth: 0,
            heat: vec![],
            embers: Pool::new(32),
            rng: Rng::new(424242),
            t: 0.,
            lag: 0.,
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, h: usize) {
        self.w = w;
        self.hearth = (h * 17 / 10).max(1);
        self.heat.clear();
        self.heat.resize((self.hearth + 1) * w, 0.);
        for _ in 0..self.hearth {
            self.tick()
        }
    }
    fn update(&mut self, dt: f32) {
        self.lag += dt;
        while self.lag >= 1. / 30. {
            self.tick();
            self.lag -= 1. / 30.
        }
    }
    fn render(&self, c: &mut Canvas) {
        let w = c.w as f32;
        let h = c.h as f32 * 2.;
        let stone = (w / 9.).max(6.) as usize;
        for y in 0..c.h {
            for x in 0..c.w {
                let u = (x as f32 + 0.5) / w - 0.5;
                let v = (y as f32 * 2. + 1.) / h;
                let edge = (u / 0.395).powi(2) + ((0.46 - v).max(0.) / 0.405).powi(2);
                let light = (1. - u * u * 6. - (v - 0.83).powi(2) * 1.5).max(0.);
                let brick = y % 3 == 0 || (x + stone / 2 * ((y / 3) % 2)) % stone == 0;
                let mut base = if edge > 1. {
                    0.033 + 0.075 * light + 0.031 * (5. * edge).cos()
                } else {
                    0.098 * light
                };
                if edge > 1. && brick {
                    base *= 0.38
                }
                if v > 0.9 {
                    base *= 0.63
                }
                let col = |sy: usize| {
                    let heat = if sy <= self.hearth {
                        self.heat[sy * self.w + x]
                    } else {
                        0.
                    };
                    (heat, c.p((base + heat * 1.08).min(1.)))
                };
                let (a, top) = col(2 * y);
                let (b, bottom) = col(2 * y + 1);
                let intensity = (a + b) * 0.5;
                if (0.075..0.74).contains(&intensity) && (a - b).abs() < 0.085 {
                    c.put(
                        x as i32,
                        y as i32,
                        shade(0.19 + intensity),
                        c.p(intensity + 0.21),
                        c.p(base + intensity * 0.63),
                    );
                } else {
                    c.block(x as i32, y as i32, top, bottom)
                }
            }
        }
        // Cracked bark with two opposing highlights at the burn line.
        for k in [-1., 1.] {
            for x in 0..c.w {
                let u = (x as f32 + 0.5) / w - 0.5;
                if (u - 0.044 * k).abs() > 0.28 {
                    continue;
                }
                let surface = h * (0.845 + k * u * 0.18);
                let bark = noise2(x as f32 * 0.4, k + 3.5);
                for j in 0..(h * 0.078).max(2.) as i32 {
                    let glow = (0.47 + 0.15 * bark + 0.09 * (self.t * 2.4 + u * 19.).sin())
                        / (1. + j as f32 * 1.45);
                    c.half(
                        x as i32,
                        surface as i32 + j,
                        c.p(if bark > 0.45 { glow + 0.15 } else { glow }),
                    )
                }
                if bark > 0.52 {
                    c.ink(x as i32, (surface * 0.5) as i32, '╱', c.p(0.81));
                }
            }
        }
        for p in &self.embers.items {
            let k = sat(p.life * 2.) * p.z;
            let x = p.x * w;
            let y = p.y * h;
            c.glow(x, y, 2.5, c.p(0.52), 0.22 * k);
            c.ink(
                x as i32,
                (y * 0.5) as i32,
                if k > 0.88 {
                    '*'
                } else if k > 0.52 {
                    '\''
                } else {
                    '.'
                },
                c.p(k),
            );
        }
    }
}
