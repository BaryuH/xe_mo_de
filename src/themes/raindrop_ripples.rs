use crate::*;
use std::f32::consts::TAU;
pub const NAME: &str = "Mặt hồ mưa rơi (Góc nhìn từ trên xuống)";
pub const PALETTE: [Color; 5] = [0x0A0F14, 0x1B3A4B, 0x4D7C8A, 0x98C1D9, 0xE0FBFC];
struct Drop {
    x: f32,
    y: f32,
    age: f32,
    energy: f32,
}
pub struct Scene {
    w: usize,
    h: usize,
    rng: Rng,
    field: Vec<f32>,
    drops: Vec<Drop>,
    next: f32,
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            w,
            h,
            rng: Rng::new(164633),
            field: vec![],
            drops: vec![
                Drop {
                    x: 0.36,
                    y: 0.44,
                    age: 1.68,
                    energy: 1.,
                },
                Drop {
                    x: 0.68,
                    y: 0.62,
                    age: 0.81,
                    energy: 0.86,
                },
            ],
            next: 0.32,
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, h: usize) {
        self.w = w;
        self.h = h;
        self.field.resize(8 * w * h, 0.);
    }
    fn update(&mut self, dt: f32) {
        self.next -= dt;
        for p in &mut self.drops {
            p.age += dt
        }
        self.drops.retain(|p| p.age < 4.2);
        while self.next <= 0. {
            self.drops.push(Drop {
                x: self.rng.range(0.09, 0.91),
                y: self.rng.range(0.12, 0.88),
                age: -self.next,
                energy: self.rng.range(0.72, 1.),
            });
            self.next += self.rng.range(0.64, 1.33)
        }
        let nx = 2 * self.w;
        let ny = 4 * self.h;
        let scale = ny as f32;
        self.field.fill(0.);
        // Accumulate signed heights before shading so crossing rings cancel or reinforce.
        for p in &self.drops {
            let cx = p.x * nx as f32;
            let cy = p.y * scale;
            let radius = p.age * scale * 0.184;
            let lambda = (scale * 0.069).max(5.);
            let amp = p.energy * smooth(4.2, 1.1, p.age) / (1. + p.age * 0.31);
            let edge = radius + lambda * 0.23;
            for j in (cy - edge) as usize..((cy + edge) as usize + 1).min(ny) {
                for i in (cx - edge) as usize..((cx + edge) as usize + 1).min(nx) {
                    let d = ((i as f32 - cx).powi(2) + (j as f32 - cy).powi(2)).sqrt();
                    let phase = (radius - d) / lambda;
                    if (-0.23..2.85).contains(&phase) {
                        let envelope = smooth(-0.23, 0., phase) * smooth(2.85, 0., phase);
                        self.field[j * nx + i] += amp * (TAU * phase).cos() * envelope;
                    }
                }
            }
        }
    }
    fn render(&self, c: &mut Canvas) {
        let nx = c.w * 2;
        for y in 0..c.h {
            for x in 0..c.w {
                let mut peak = 0f32;
                let mut trough = 0f32;
                for j in 0..4 {
                    for i in 0..2 {
                        let z = self.field[(4 * y + j) * nx + 2 * x + i];
                        peak = peak.max(z);
                        trough = trough.min(z);
                    }
                }
                let base =
                    0.04 + 0.037 * noise2(x as f32 / c.w as f32 * 2., y as f32 / c.h as f32 * 1.6);
                c.bg(x as i32, y as i32, c.p(base + 0.15 * peak + 0.12 * trough));
                if peak > 0.022 {
                    for j in 0..4 {
                        for i in 0..2 {
                            let z = self.field[(4 * y + j) * nx + 2 * x + i];
                            if z > (peak * 0.7).max(0.022) {
                                c.dot(
                                    x as f32 + i as f32 * 0.5,
                                    y as f32 * 2. + j as f32 * 0.5,
                                    c.p(0.11 + 0.89 * peak.sqrt()),
                                );
                            }
                        }
                    }
                }
            }
        }
        for p in &self.drops {
            if p.age < 0.37 {
                let x = (p.x * c.w as f32) as i32;
                let y = (p.y * c.h as f32) as i32;
                let glyph = match (p.age * 12.) as usize {
                    0 => "·",
                    1 => "o",
                    2 => "O",
                    _ => "( )",
                };
                c.text(
                    x - if glyph == "( )" { 1 } else { 0 },
                    y,
                    glyph,
                    c.p(1. - p.age * 1.92),
                );
            }
        }
    }
}
