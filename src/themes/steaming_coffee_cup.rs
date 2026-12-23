use crate::*;
pub const NAME: &str = "Tách cà phê bốc khói";
pub const PALETTE: [Color; 5] = [0x12100E, 0x3E2723, 0x8D6E63, 0xD7CCC8, 0xFAF3E0];

pub struct Scene {
    time: f32,
    still: Vec<Cell>,
}
struct Cup {
    cx: f32,
    r: f32,
    lip: f32,
    foot: f32,
}
fn proportions(w: usize, h: usize) -> Cup {
    let height = 2. * h as f32;
    let r = (0.211 * height).min(0.173 * w as f32).max(1.);
    let lip = (height * 0.535).round();
    Cup {
        cx: (w as f32 * 0.472).round(),
        r,
        lip,
        foot: lip + 1.06 * r,
    }
}
impl Scene {
    fn porcelain(c: &mut Canvas) {
        let Cup {
            cx: x,
            r,
            lip: y,
            foot,
        } = proportions(c.w, c.h);
        let light = c.p(0.87);
        let umber = c.p(0.48);
        let milk = c.p(0.96);
        let h = c.h as f32 * 2.;
        for j in 0..c.h {
            for i in 0..c.w {
                let dx = (i as f32 - x) / r;
                let v = 2. * j as f32;
                let bounce = (-0.27 * dx * dx - 0.13 * ((v - y) / r).powi(2)).exp();
                let shadow = (-0.51 * dx * dx - 4. * ((v - foot) / r).powi(2)).exp();
                let table = if v > foot - 0.18 * r {
                    0.056 + 0.05 * (1. - v / h)
                } else {
                    0.
                };
                c.bg(
                    i as i32,
                    j as i32,
                    c.p(0.02 + 0.14 * bounce + table - 0.13 * shadow),
                );
            }
        }
        // Saucer, ring foot, and the open loop of the handle are behind the glaze.
        c.ellipse(x, foot + 0.13 * r, r * 1.47, r * 0.225, umber);
        c.ellipse(x + r * 1.04, y + r * 0.42, r * 0.38, r * 0.31, light);
        c.ellipse(x + r * 1.04, y + r * 0.42, r * 0.285, r * 0.213, umber);
        for j in y as i32..=foot.ceil() as i32 {
            let t = sat((j as f32 - y) / (foot - y));
            let width = r * (1. - 0.48 * t.powi(3));
            for i in -(width.floor() as i32)..=width.floor() as i32 {
                let u = i as f32 / width;
                let k = 0.22
                    + 0.26 * (1. - t)
                    + 0.21 * (1. - (u + 0.56).abs())
                    + 0.123 * (-53. * (u + 0.55).powi(2)).exp();
                c.half(x as i32 + i, j, c.p(k));
            }
            for side in [-1., 1.] {
                c.dot(x + side * width, j as f32, light);
                c.dot(x + side * width, j as f32 + 0.5, light);
            }
        }
        for i in -(r as i32)..=r as i32 {
            let u = i as f32 / r;
            let dy = 0.18 * r * (1. - u * u).sqrt();
            for j in (y - dy) as i32..=(y + dy) as i32 {
                c.half(x as i32 + i, j, c.p(0.145 + 0.18 * (1. - u * u)))
            }
        }
        c.ellipse(x, y, r, 0.18 * r, milk);
        c.ellipse(x - r * 0.1, y, r * 0.59, 0.069 * r, umber);
        let row = (foot * 0.5) as i32;
        let left = (x - r * 0.49) as i32;
        let right = (x + r * 0.49) as i32;
        c.ink(left, row, '╰', light);
        for i in left + 1..right {
            c.ink(i, row, '─', light)
        }
        c.ink(right, row, '╯', light);
        for j in 0..(r * 0.28) as i32 {
            c.ink((x - r * 0.63) as i32, (y * 0.5) as i32 + 2 + j, '│', milk)
        }
    }
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            time: 0.,
            still: vec![],
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, h: usize) {
        let mut c = Canvas::new(w, h, PALETTE);
        Self::porcelain(&mut c);
        self.still = c.cells;
    }
    fn update(&mut self, dt: f32) {
        self.time += dt;
    }
    fn render(&self, c: &mut Canvas) {
        c.cells.copy_from_slice(&self.still);
        let Cup { cx, r, lip, .. } = proportions(c.w, c.h);
        let length = (lip - 0.28 * r) * 0.87;
        for strand in 0..3 {
            let k = strand as f32 - 1.;
            let phase = k * 1.34;
            let t = self.time * (0.91 + 0.08 * k);
            let path = |u: f32| {
                let twist = u * 10. - t * 1.19 + phase;
                let turbulence = noise2(2.7 * k + u * 2., t * 0.29 - 1.82 * u);
                cx + r
                    * (k * 0.39
                        + u * 0.31 * (u * 5. - t * 0.48).sin()
                        + (0.07 + 0.16 * u) * twist.sin()
                        + 0.17 * u * turbulence
                        + 0.07 * (1.8 * twist + u).sin())
            };
            let steps = (length * 2.) as i32;
            for j in 0..steps {
                let u = j as f32 / steps as f32;
                let y = lip - 0.24 * r - u * length;
                let x = path(u);
                let breath = (0.76 + 0.24 * (u * 14. - t * 1.54).cos()) * (1. - u).powf(0.79);
                let light = c.p(0.18 + 0.56 * breath);
                c.glow(x, y, r * (0.16 + 0.19 * u), c.p(0.68), 0.076 * breath);
                if j % 4 == 0 {
                    let slope = path(u + 0.038) - path(u);
                    let ch = if u > 0.85 {
                        '.'
                    } else if u > 0.67 {
                        '\''
                    } else if slope.abs() < 0.19 {
                        '~'
                    } else if slope > 0. {
                        '('
                    } else {
                        ')'
                    };
                    c.ink(x.round() as i32, (y * 0.5) as i32, ch, light);
                }
                if u < 0.72 {
                    c.dot(x + 0.86 + k * 0.48, y, c.p(0.19 + 0.24 * breath))
                }
            }
        }
    }
}
