use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Biển đêm ánh trăng";
pub const PALETTE: [Color; 5] = [0x080E1A, 0x13293D, 0x247BA0, 0xA9D6E5, 0xF8F9FA];

pub struct Scene {
    t: f32,
    stars: Vec<(f32, f32, f32)>,
    sky: Vec<Color>,
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            t: 0.,
            stars: Vec::new(),
            sky: vec![],
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, h: usize) {
        self.stars.clear();
        let mut rng = Rng::new(891437);
        for _ in 0..w * h / 68 {
            self.stars.push((
                rng.range(0., w as f32),
                rng.range(0., h as f32 * 0.71),
                rng.phase(),
            ))
        }
        let p = Palette::new(PALETTE);
        let height = h as f32 * 2.;
        let width = w as f32;
        let r = (height * 0.096).min(width * 0.135).max(1.);
        self.sky.clear();
        for sy in 0..(height * 0.49).ceil() as usize {
            for x in 0..w {
                let u = x as f32 / width;
                let v = sy as f32 / height;
                let dx = x as f32 + 0.5 - width * 0.654;
                let dy = sy as f32 + 0.5 - height * 0.24;
                let d = dx.hypot(dy) / r;
                let halo = 0.26 * (-0.49 * d * d).exp() + 0.13 * (-0.07 * d * d).exp();
                let mut sky = p.at(0.014 + 0.27 * v * v * 4. + halo);
                let maria = noise2(dx / r * 2., dy / r * 2.) * 0.048
                    + noise2(dx / r * 4., dy / r * 4.) * 0.022;
                sky = mix(
                    sky,
                    p.at(0.963 + maria),
                    smooth(1. + 0.5 / r, 1. - 0.5 / r, d),
                );
                // Narrow headlands, with a slot of sky over open water.
                for k in 0..2 {
                    let a = k as f32;
                    let silhouette = (0.125
                        + 0.035 * noise2(u * 13., a + 1.)
                        + 0.02 * noise2(u * 26., a + 6.))
                        * (smooth(0.44 - a * 0.105, 0., u) + 0.76 * smooth(0.76 + a * 0.04, 1., u));
                    if v > 0.492 - silhouette + 0.025 * a {
                        sky = p.at(0.145 - 0.081 * a + v * 0.02)
                    }
                }
                self.sky.push(sky);
            }
        }
    }
    fn update(&mut self, dt: f32) {
        self.t += dt;
    }
    fn render(&self, c: &mut Canvas) {
        let h = 2. * c.h as f32;
        let w = c.w as f32;
        let horizon = (0.49 * h).ceil();
        let water = |c: &Canvas, x: usize, y: usize| {
            if (y as f32) < horizon {
                return self.sky[y * c.w + x];
            }
            let u = (x as f32 + 0.5) / w;
            let z = (y as f32 - horizon) / (h - horizon).max(1.);
            let depth = 1. / (0.21 + z);
            let t = self.t * (0.48 + z * 1.36);
            let phase = TAU * depth * 3. + (t * 0.42 + u * 7.).sin();
            let a = phase + u * 14. + 1.2 * t;
            let b = phase * 1.53 - u * 37. - t * 1.32;
            let wave =
                0.52 * a.sin() + 0.29 * b.sin() + 0.19 * (u * 75. + depth * 29. + 0.91 * t).sin();
            let slope =
                0.45 * a.cos() + 0.38 * b.cos() + 0.17 * (u * 75. + depth * 29. + 0.91 * t).cos();
            let jitter = noise2(u * 19. + t * 0.3, y as f32 * 1.9 + t * 0.27);
            let dx = (u - 0.654 + 0.038 * slope + 0.024 * jitter) / (0.054 + 0.14 * z);
            let beam = (-1.35 * dx * dx).exp();
            let spec = smooth(0.61, 0.02, (slope - 0.18 - 0.34 * jitter).abs());
            let crest = smooth(0.42, 0.92, wave + 0.17 * jitter);
            let diffuse = 0.10 + 0.18 * (1. - z) + 0.09 * wave + 0.13 * crest;
            let v = diffuse + beam * (0.13 + 0.49 * spec + 0.25 * crest + 0.11 * jitter);
            c.p((v * 104.).round() / 104.)
        };
        for j in 0..c.h {
            for i in 0..c.w {
                c.block(
                    i as i32,
                    j as i32,
                    water(c, i, j * 2),
                    water(c, i, j * 2 + 1),
                )
            }
        }
        for &(x, y, k) in &self.stars {
            if (x - w * 0.654).hypot(y - h * 0.24) < h * 0.123 || y / h > 0.337 {
                continue;
            }
            let glow = 0.46 + 0.14 * (self.t * 0.73 + k).sin() + k * 0.025;
            if k > 5.82 {
                c.ink(x as i32, (y / 2.) as i32, '+', c.p(glow))
            } else {
                c.dot(x, y, c.p(glow))
            }
        }
    }
}
