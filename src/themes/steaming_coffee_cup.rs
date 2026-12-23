use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Tách cà phê bốc khói";
pub const PALETTE: [Color; 5] = [0x100e13, 0x39201c, 0x93482a, 0xe89c56, 0xffefd2];

pub struct Scene {
    time: f32,
    still: Vec<Cell>,
}

struct Cup {
    cx: f32,
    lip: f32,
    r: f32,
}

fn proportions(w: usize, h: usize) -> Cup {
    let height = 2.0 * h as f32;
    Cup {
        cx: w as f32 * 0.458,
        lip: height * 0.444,
        r: (height * 0.253).min(w as f32 * 0.226).max(0.5),
    }
}

// Coordinates are measured in mouth radii, looking a little down into the cup.
fn width(y: f32) -> f32 {
    let t = sat(y / 1.085);
    0.50 + 0.50 * (1.0 - t * t).sqrt() - 0.018 * (9.0 * t).sin()
}

fn glaze(t: f32) -> Color {
    let shade = mix(0x132027, 0x527774, t * 1.65);
    mix(shade, 0xffe5b5, smooth(0.44, 1.08, t))
}

fn table(x: f32, y: f32, pal: &Palette) -> Color {
    let warmth = (-0.23 * (x + 1.8).powi(2) - 0.55 * (y - 0.23).powi(2)).exp();
    let air = pal.at(0.015 + 0.30 * warmth + 0.09 * (-x * x - y * y).exp());
    let edge = smooth(0.37, 0.64, y);
    if edge == 0.0 {
        return air;
    }
    let pool = (-0.20 * (x + 1.32).powi(2) - 2.4 * (y - 1.13 + 0.08 * x).powi(2)).exp();
    let cast = (-0.57 * (x - 0.59).powi(2) - 9.0 * (y - 1.31 - x * 0.09).powi(2)).exp();
    let grain = noise2(0.72 * x, 31.0 * y + 0.5 * x + noise2(x, 3.0 * y));
    let wood = pal.at((0.095 + pool * (0.51 + 0.061 * grain)) * (1.0 - 0.97 * cast));
    mix(air, wood, edge)
}

fn ceramic(x: f32, y: f32, room: Color) -> Color {
    let rim = x * x + (y / 0.275).powi(2);
    if rim <= 1.0 {
        let brew = ((x - 0.008) / 0.90).powi(2) + ((y - 0.026) / 0.191).powi(2);
        if brew < 1.0 {
            let eddy = 0.13 * noise2(3.2 * x, 7.5 * y);
            let foam = smooth(0.64, 1.09, brew + eddy - 0.12 * x);
            let dark = mix(0x26120f, 0x84381a, 0.32 - 0.25 * x + 0.31 * brew);
            return mix(dark, 0xe49846, foam);
        }
        let ivory = mix(0xbf8454, 0xffedc6, 0.7 - 0.56 * x);
        return mix(
            0x56342a,
            ivory,
            smooth(0.58, 0.93, rim) + 0.48 * smooth(-0.09, 0.03, y),
        );
    }
    if y > 0.0 && y < 1.085 && x.abs() <= width(y) {
        let u = x / width(y);
        let z = (1.0 - u * u).sqrt();
        let turn = y - 0.205 * z;
        let light = 0.55 * z - 0.61 * u;
        let sheen = (-65.0 * (u + 0.61).powi(2) - 6.0 * (y - 0.34).powi(2)).exp();
        let rings = (turn * 61.0 + 0.6 * noise2(x, y)).sin();
        let t = 0.32 + 0.68 * light - 0.41 * y + 0.27 * sheen + 0.031 * rings;
        let bounce = smooth(0.62, 1.0, u) * 0.34 + 0.23 * smooth(0.84, 1.1, y);
        let body = mix(glaze(t), 0xbf7750, bounce);
        return mix(body, 0x492a20, 0.71 * smooth(0.84, 0.93, turn));
    }
    if ((y - 1.068) / 0.126).powi(2) + (x / 0.51).powi(2) < 1.0 {
        return mix(0x201516, 0x9a5832, 0.31 - 1.08 * x);
    }
    // The loop leans out at the top. Both edges roll away from the key light.
    let a = (x - 0.986 + 0.24 * (y - 0.48)) / 0.416;
    let b = (y - 0.48) / 0.355;
    let tube = ((a * a + b * b).sqrt() - 1.0) / 0.254;
    if tube.abs() < 1.0 {
        let light = 0.53 - 0.18 * b - 0.39 * tube * (a + b) - 0.16 * tube * tube;
        return mix(glaze(light), 0xffbb75, 0.38 * smooth(0.38, 1.0, a));
    }
    let dish = ((x / 1.57).powi(2) + ((y - 1.108) / 0.366).powi(2)).sqrt();
    if dish < 1.0 {
        let shade = 0.65 * (-1.9 * (x - 0.29).powi(2) - 18.0 * (y - 1.09).powi(2)).exp();
        let light = 0.61 - 0.22 * x - shade + 0.18 * smooth(0.69, 1.0, dish);
        return mix(glaze(light), 0xffd098, 0.42 * smooth(0.87, 1.0, dish));
    }
    if (x / 1.57).powi(2) + ((y - 1.16) / 0.424).powi(2) < 1.0 {
        return glaze(0.17 - 0.29 * x);
    }
    room
}

impl Cup {
    fn portrait(&self, c: &mut Canvas) {
        let Self { cx, lip, r } = *self;
        let mut rng = Rng::new(0xc0ffee);
        for j in 0..c.h {
            let y = (2.0 * j as f32 + 1.0 - lip) / r;
            for i in 0..c.w {
                let x = (i as f32 + 0.5 - cx) / r;
                let room = table(x, y, &c.pal);
                let mut paint = room;
                if x.abs() < 1.57 + 0.5 / r && (-0.275 - 1.0 / r..1.59 + 1.0 / r).contains(&y) {
                    // Average the glaze under the ink, preserving sub-cell coverage at the edges.
                    let row = |v| {
                        mix(
                            ceramic(x - 0.25 / r, v, room),
                            ceramic(x + 0.25 / r, v, room),
                            0.5,
                        )
                    };
                    paint = mix(row(y - 0.5 / r), row(y + 0.5 / r), 0.5);
                }
                let cell = &mut c.cells[j * c.w + i];
                *cell = Cell::solid(paint);
                if (0.31..0.99).contains(&y) && x.abs() < width(y) - 0.06 && rng.unit() < 0.36 {
                    cell.ch = ['·', '.', ':', '⠄', '⠁'][(5.0 * rng.unit()) as usize];
                    cell.fg = mix(
                        paint,
                        if rng.unit() < 0.6 { 0x150f0f } else { 0xffe0af },
                        0.38,
                    );
                } else if y > 0.65 && x.abs() > 1.62 && rng.unit() < 0.18 {
                    cell.ch = if rng.unit() < 0.4 { '─' } else { '⠤' };
                    cell.fg = mix(paint, 0xf3b06e, 0.13 * smooth(3.3, 1.2, x.abs()));
                }
            }
        }
        let mut ink = |x: f32, y: f32, dye| c.dot(cx + x * r, lip + y * r, dye);
        let steps = (r * 21.0).ceil() as usize;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (s, a) = (TAU * t).sin_cos();
            // Only the exposed crescent of the saucer is behind the bowl.
            let x = 1.57 * a;
            let y = 1.108 + 0.366 * s;
            if y > 1.20 || x.abs() > width(y) && !(x > 0.0 && x < 1.4 && y < 0.94) {
                ink(x, y, mix(0xb67446, 0xffeac4, 0.42 - 0.6 * a));
                if s > 0.53 {
                    ink(1.16 * a, 1.108 + 0.254 * s, 0x38514d);
                }
            }
            let y = 0.48 + 0.443 * s;
            let x = 0.986 + 0.52 * a - 0.24 * (y - 0.48);
            if x > width(y) {
                ink(x, y, mix(0xa16341, 0xffd69c, 0.39 - 0.51 * s));
            }
            if s > 0.0 {
                ink(0.50 * a, 1.068 + 0.126 * s, mix(0x633724, 0xd08c5d, -a));
            }
            if t <= 0.25 {
                let v = 1.085 * s;
                ink(-width(v), v, mix(0xffedc6, 0x8e6042, v * v));
                ink(width(v), v, mix(0xba8359, 0x59402d, v));
            }
        }
        // A broken crema spiral sits just inside the pale rolled lip.
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (s, a) = (TAU * t).sin_cos();
            let (sy, sx) = (TAU * (1.56 * t + 0.14)).sin_cos();
            let swirl = 0.16 + 0.67 * t;
            if t > 0.55 || rng.unit() > 0.44 {
                ink(
                    -0.05 + swirl * sx,
                    0.025 + 0.184 * swirl * sy,
                    mix(0x8d4524, 0xfac479, t),
                );
            }
            ink(
                0.903 * a,
                0.026 + 0.191 * s,
                mix(0x9e4d26, 0xffcb7b, 0.36 - 0.55 * a),
            );
            ink(a, 0.275 * s, mix(0xe7a86c, 0xfff6d9, 0.69 - 0.41 * a));
        }
    }

    fn steam(&self, c: &mut Canvas, time: f32) {
        let length = self.lip * 0.97;
        let back_edge = ((self.lip - 0.275 * self.r) * 0.5).floor() * 2.0;
        let steps = (length * 3.5).ceil().max(1.0) as usize;
        for (lane, strength, seed) in [(-0.41, 0.68, 1.1), (0.38, 0.56, 4.4), (-0.03, 0.89, 2.9)] {
            for i in 0..steps {
                let u = i as f32 / steps as f32;
                // Sample an upward-moving column of air. Fine rolls travel with
                // the hot plume, while the whole column leans in a slower draft.
                let advect = u * 9.8 - time * 1.23;
                let eddy = noise2(seed + 1.2 * u, advect * 0.23);
                let curl = advect + seed + 1.45 * eddy;
                let drift = u * (0.43 * (5.1 * u - 0.59 * time).sin() + 0.24);
                let roll = (0.054 + 0.22 * u) * curl.sin() + 0.29 * eddy * u;
                let x = self.cx + self.r * (lane + drift + roll);
                let y = self.lip - 0.025 * self.r - length * u;
                let density = strength
                    * smooth(0.0, 0.20, u)
                    * smooth(1.0, 0.37, u)
                    * (0.73 + 0.27 * (1.46 * advect + seed).cos());
                let radius = (self.r * (0.159 + 0.19 * u + 0.041 * curl.cos())).max(1.35);
                c.glow(x, y, radius, 0xffe4c6, 0.104 * density / radius);
                if y >= 0.0 && y < back_edge {
                    let veil = x + radius * (0.21 + 0.26 * (curl + 0.68).sin());
                    for (sx, alpha) in [(veil, density * 0.49), (x, density)] {
                        if sx >= 0.0 && sx < c.w as f32 {
                            let cell = c.cells[(y * 0.5) as usize * c.w + sx as usize];
                            let light = mix(cell.bg, 0xfff3e2, alpha);
                            c.dot(sx, y, light.max(cell.fg));
                        }
                    }
                }
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            time: 0.0,
            still: Vec::new(),
        };
        scene.resize(w, h);
        scene
    }
    fn resize(&mut self, w: usize, h: usize) {
        let mut c = Canvas::new(w, h, PALETTE);
        proportions(w, h).portrait(&mut c);
        self.still = c.cells;
    }
    fn update(&mut self, dt: f32) {
        self.time += dt;
    }
    fn render(&self, c: &mut Canvas) {
        c.cells.copy_from_slice(&self.still);
        proportions(c.w, c.h).steam(c, self.time);
    }
}
