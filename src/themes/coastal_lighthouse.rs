use crate::*;

pub const NAME: &str = "Hải đăng giữa biển đêm";
pub const PALETTE: [Color; 5] = [0x070B12, 0x14213D, 0x3D5A80, 0xE0E1DD, 0xFFF1A8];

const HORIZON: f32 = 0.67;
const LAMP: Color = PALETTE[4];
const INK: Color = PALETTE[0];

pub struct Scene {
    time: f64,
}

struct View {
    w: f32,
    h: f32,
    t: f32,
    x: f32,
    y: f32,
    side: f32,
    dip: f32,
    visibility: f32,
    flare: f32,
    inv_len: f32,
}

impl View {
    fn new(c: &Canvas, time: f64) -> Self {
        let w = c.w as f32;
        let h = c.h as f32 * 2.;
        // A full sweep per wallpaper loop keeps the beam aligned in the dissolve.
        let (front, side) = (0.17 + time * std::f64::consts::TAU / 10.).sin_cos();
        let side = -side as f32;
        let front = front as f32;
        let dip = 0.14 + 0.46 * front;
        Self {
            w,
            h,
            t: time as f32,
            x: (w * 0.805).floor() + 0.5,
            y: (h * 0.15).floor() * 2. + 1.,
            side,
            dip,
            visibility: smooth(-0.86, -0.14, front),
            flare: smooth(0.89, 1., front),
            inv_len: (side * side + dip * dip).sqrt().recip(),
        }
    }

    // Project the rotating shaft onto the sky. Its apparent reach and aperture
    // contract in depth; on the near pass it sweeps down towards the viewer.
    fn beam(&self, dx: f32, dy: f32) -> f32 {
        let along = (dx * self.side + dy * self.dip) * self.inv_len;
        if along <= 0. || self.visibility == 0. {
            return 0.;
        }
        let range = along * self.inv_len;
        let off = (dx * self.dip - dy * self.side).abs() * self.inv_len;
        let width = 0.013 + along * (0.135 + 0.195 * self.side.abs());
        let edge = off / width;
        let cone = 0.68 * smooth(1., 0.46, edge) + 0.32 * smooth(1.42, 0., edge);
        cone * self.visibility * smooth(1.18, 0.12, range) * smooth(0., 0.024, along)
    }

    fn sky(&self, c: &Canvas, u: f32, v: f32, coast: f32) -> Color {
        let dx = u - self.x / self.w;
        let dy = v - self.y / self.h;
        let light = self.beam(dx, dy);
        let haze = smooth(0.29, HORIZON, v);
        let mut col = c.p(0.034 + 0.29 * v / HORIZON + 0.17 * haze + 0.042 * (1. - u));
        if v > 0.23 || light > 0. {
            let a = noise2(u * 4.6 - self.t * 0.032, v * 12.4);
            let b = noise2(u * 10. - self.t * 0.063, v * 34. + a * 0.45);
            let mist = sat(0.44 + a * 0.43 + b * 0.26);
            let bank = smooth(0.23, 0.57, v) * (1. - 0.46 * haze);
            col = mix(col, c.p(0.67), bank * mist * 0.29);
            col = mix(col, LAMP, light * (0.32 + 0.34 * mist));
        }
        if v >= coast {
            let rim = smooth(coast, HORIZON, v);
            col = mix(col, c.p(0.29 + 0.12 * rim), 0.78);
        }
        col
    }

    fn ocean(&self, c: &Canvas, u: f32, v: f32) -> Color {
        let z = (v - HORIZON) / (1. - HORIZON);
        let dx = u - self.x / self.w;
        // The same length of swell occupies fewer scanlines near the horizon.
        let depth = 22. * z / (0.38 + z);
        let swell = noise2(u * 7.3 + self.t * 0.054, depth - self.t * 0.18);
        let ripple = noise2(u * 23. - self.t * 0.22, depth * 2.7 + swell * 0.7);
        let slope = 0.68 * swell + 0.37 * ripple;
        let facets = smooth(0.08, 0.62, slope);
        let mut col = c.p(0.33 - 0.245 * z.sqrt() + 0.127 * slope + 0.15 * facets);
        let ray = self.beam(dx, v - self.y / self.h);
        let shear = ripple * (0.012 + 0.036 * z);
        let drift = dx + shear - self.side * (0.47 + 0.21 * z);
        let sweep = smooth(0.18 + 0.075 * z, 0., drift.abs()) * self.visibility;
        let trail = smooth(0.041 + 0.10 * z, 0., (dx + shear).abs());
        let specular = (0.09 + 0.84 * facets) * (1. - z * 0.55);
        col = mix(
            col,
            LAMP,
            specular * (0.52 * sweep + 0.64 * ray + 0.46 * trail),
        );
        mix(col, c.p(0.62), 0.26 * smooth(0.077, 0., z))
    }

    fn tower(&self, c: &Canvas, mut col: Color, x: f32, y: f32, r: f32) -> Color {
        let d = x.abs();
        let glass = (0.79 * r).max(1.);
        let foot = 0.616 * self.h - self.y;
        let deck = glass + (0.46 * r).max(1.);
        let f = sat((y - deck) / (foot - deck).max(1.));
        let radius = r * (0.91 + 0.79 * f);
        if y >= deck && y < foot {
            // Curved white masonry, a navy daymark and a deep gallery shadow.
            let normal = x / radius;
            let lit = 1. - (normal + 0.32).powi(2) * 0.54;
            let shade = 0.19 + 0.52 * sat(lit) - 0.12 * f;
            let mut wall = c.p(shade);
            if (0.20..0.40).contains(&f) {
                wall = c.p(0.08 + 0.20 * sat(lit));
            }
            wall = mix(wall, INK, 0.52 * smooth(0.15, 0., f));
            let window = (x / r).abs() < 0.29;
            if window && (0.53..0.66).contains(&f) {
                wall = mix(LAMP, PALETTE[3], 0.29);
            } else if window && f > 0.77 {
                wall = INK;
            }
            col = mix(col, wall, sat(radius + 0.5 - d));
        } else if y >= glass && y < deck {
            col = mix(col, INK, sat(1.76 * r + 0.65 - d));
        } else if y.abs() < glass {
            if d < r * 0.84 {
                let pane = d / r;
                col = mix(LAMP, PALETTE[3], 0.39 * pane);
                if r > 2.6 && (pane - 0.61).abs() < 0.13 {
                    col = mix(col, INK, 0.53);
                }
            } else if d < r * 1.17 + 0.4 {
                col = c.p(0.085);
            } else if r > 1.85 && y > 0. && d < 1.77 * r {
                if y < 0.8 || (d - 1.64 * r).abs() < 0.48 {
                    col = c.p(0.12);
                }
            }
        } else if y <= -glass {
            let rise = -glass - y;
            let cap = 1.6 * r - (rise - 0.58).max(0.) * 1.48;
            let spire = if rise < 2.23 * r { 0.37 } else { 0. };
            let cover = sat(cap + 0.5 - d).max(spire * 2. * sat(1. - d));
            let metal = c.p(0.038 + 0.21 * smooth(0., r, -x) * sat(rise));
            col = mix(col, metal, cover);
        }
        col
    }

    fn rocks(&self, c: &Canvas, col: Color, u: f32, v: f32, ridge: f32, toe: f32) -> Color {
        if v < ridge || v > toe + 0.022 {
            return col;
        }
        let chop = noise2(u * 29. + self.t * 0.13, v * 69. - self.t * 0.36);
        let surf = v - toe + 0.009 * chop;
        if surf > 0. {
            return mix(col, c.p(0.68), smooth(0.014, 0., surf) * sat(0.56 + chop));
        }
        let face = noise2(u * 18. + v * 8., v * 14.);
        let chips = noise2(u * 46., v * 39.);
        let ledges = smooth(0.28, 0.46, face + chips * 0.28);
        let lip = smooth(0.032, 0., v - ridge);
        let rock = c.p(0.012 + (0.14 * ledges + 0.14 * lip) * (0.82 + chips * 0.45));
        mix(col, rock, sat((v - ridge) * self.h + 0.52))
    }

    fn paint(&self, c: &mut Canvas) {
        let r = (self.h * 0.034).min(self.w * 0.044).max(1.);
        for i in 0..c.w {
            let x = i as f32 + 0.5;
            let u = x / self.w;
            let dx = x - self.x;
            let coast = HORIZON
                - smooth(0.31, -0.08, u)
                    * (0.12 + 0.043 * noise2(u * 14., 3.) + 0.016 * noise2(u * 41., 4.));
            let crag = 0.024 * noise2(u * 17., 6.) + 0.013 * noise2(u * 53., 8.);
            let ridge = 0.578
                + smooth(0.038, 0.11, (dx / self.w).abs()) * crag
                + 0.076 * smooth(0.87, 1., u)
                + 0.188 * smooth(0.75, 0.54, u);
            let toe = 0.819 - 0.081 * smooth(1., 0.57, u) + 0.014 * noise2(u * 21., 1.);
            let sample = |c: &Canvas, y: f32| {
                let v = y / self.h;
                let mut col = if v < HORIZON {
                    self.sky(c, u, v, coast)
                } else {
                    self.ocean(c, u, v)
                };
                if dx.abs() < 2. * r + 1. {
                    col = self.tower(c, col, dx, y - self.y, r);
                }
                if u > 0.49 {
                    col = self.rocks(c, col, u, v, ridge, toe);
                }
                col
            };
            for j in 0..c.h {
                let y = j as f32 * 2.;
                let top = sample(c, y + 0.5);
                let bottom = sample(c, y + 1.5);
                c.block(i as i32, j as i32, top, bottom);
            }
        }
        self.specks(c, r);
        c.glow(self.x, self.y, 5.8 * r, LAMP, 0.105 + 0.29 * self.flare);
        c.glow(self.x, self.y, 2.35 * r, LAMP, 0.28 + 0.21 * self.flare);
    }

    fn specks(&self, c: &mut Canvas, r: f32) {
        let mut rng = Rng::new(0x183f2a);
        for i in 0..c.w * c.h / 11 {
            let star = i % 5 == 0;
            let speed = rng.range(0.21, 0.98);
            let phase = rng.phase();
            let mut x = rng.unit() * self.w;
            let mut y = rng.unit() * self.h;
            if star {
                y *= 0.40;
            } else {
                x = (x + self.t * speed).rem_euclid(self.w);
                y = y * 0.54 + self.h * 0.065 + 0.65 * (phase + self.t * 0.37).sin();
            }
            if (x - self.x).abs() < 2. * r + 1. || y < 0. || y >= self.h {
                continue;
            }
            let beam = self.beam((x - self.x) / self.w, (y - self.y) / self.h);
            let opacity = if star {
                (0.32 + 0.14 * (phase + self.t * speed).sin()) * (1. - beam)
            } else {
                beam * (0.19 + 0.53 * speed)
            };
            if opacity > 0.054 {
                let cell = &mut c.cells[(y as usize / 2) * c.w + x as usize];
                if matches!(cell.ch, '▀' | '▄') {
                    cell.bg = mix(cell.bg, cell.fg, 0.5);
                }
                let tint = if star { PALETTE[3] } else { LAMP };
                let color = mix(cell.bg, tint, opacity);
                c.dot(x, y, color);
            }
        }
    }
}

impl Theme for Scene {
    fn init(_: usize, _: usize) -> Self {
        Self { time: 0. }
    }

    fn resize(&mut self, _: usize, _: usize) {}

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
    }

    fn render(&self, c: &mut Canvas) {
        View::new(c, self.time).paint(c);
    }
}
