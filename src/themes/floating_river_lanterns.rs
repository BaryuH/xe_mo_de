use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Hoa đăng trôi sông đêm";
pub const PALETTE: [Color; 5] = [0x040c26, 0x123565, 0xc33a32, 0xff962b, 0xffefaa];

pub struct Scene {
    t: f32,
    flow: f32,
    size: f32,
    count: usize,
}

// Centre each line on the wick. Hand-inked silhouettes keep the open spaces
// between petals legible down to the last three cells in the distance.
fn flower(radius: f32) -> &'static [&'static str] {
    if radius < 2.1 {
        &["*", r"\_/"]
    } else if radius < 3.6 {
        &["*", r"\`|'/", "`-'"]
    } else if radius < 5.5 {
        &["*", r"/\|/\", r"\`.(^).'/", "`-.V.-'"]
    } else if radius < 7.4 {
        &["(*)", r"/\ | /\", r"\`.\ (^) /.'/", r"\ ( V ) /", "`-._.-'"]
    } else if radius < 9.7 {
        &[
            "'",
            "(*)",
            r"/\  |  /\",
            r"\`. \ \ ^ / / .'/",
            r"\  `.( ).'  /",
            r"`-. \V/ .-'",
            "`---'",
        ]
    } else {
        &[
            "'",
            "(*)",
            r"/\   |   /\",
            r"/  \  ^  /  \",
            r"\`-._\  \/ \/  /_.-'/",
            r"\   `-. ( ) .-'   /",
            r"`-._  \V/  _.-'",
            "`-.___.-'",
        ]
    }
}

struct Lotus {
    x: f32,
    y: f32,
    r: f32,
    phase: f32,
    power: f32,
    paper: Color,
}

impl Lotus {
    fn reflection(&self, c: &mut Canvas, t: f32) {
        let r = self.r;
        let length = 3.1 * r + 3.;
        let start = (self.y * 0.5).floor() as usize + 1;
        let end = c.h.min(((self.y + length) * 0.5).ceil() as usize);
        for row in start..end {
            let dy = row as f32 * 2. + 1. - self.y;
            let v = dy / length;
            // The long wobble carries the whole ribbon. Short cross waves
            // shear it into slivers and expose dark water between them.
            let phase = self.phase + row as f32 * 2.37;
            let wave = (phase - t * 1.68).sin();
            let fold = (phase * 2.32 + t * 1.15).cos();
            let dx = r * ((dy * 0.39 - t + self.phase).sin() * 0.21 + (0.09 + 0.34 * v) * wave);
            let width = 0.8 + r * (0.86 - 0.41 * v + 0.15 * fold);
            let mid = self.x + dx;
            let strength = self.power * smooth(1., 0., v) * (0.62 + 0.28 * wave + 0.22 * fold);
            let gold = mix(0xffed92, 0xff6d20, v);
            let left = (mid - width * 1.6) as usize;
            let right = c.w.min((mid + width * 1.6).ceil() as usize);
            for x in left..right {
                let u = (x as f32 + 0.5 - mid) / width;
                let ripple = (4.6 * u + phase - t * 1.45).sin();
                let beam = strength * smooth(1.48, 0., u.abs());
                let glint = beam * (0.75 + 0.33 * ripple);
                let cell = &mut c.cells[row * c.w + x];
                cell.bg = mix(cell.bg, self.paper, beam * 0.83);
                cell.bg = mix(cell.bg, 0xffac34, glint * glint);
                if glint > 0.085 {
                    cell.ch = if glint > 0.53 {
                        '━'
                    } else if ripple > 0.43 {
                        '~'
                    } else if glint > 0.22 {
                        '─'
                    } else {
                        '·'
                    };
                    cell.fg = mix(cell.bg, gold, 0.38 + 0.95 * glint);
                }
            }
        }
    }

    fn draw(&self, c: &mut Canvas, t: f32) {
        let art = flower(self.r);
        let flicker =
            0.88 + 0.08 * (t * 3.7 + self.phase).sin() + 0.06 * noise2(t * 1.33, self.phase);
        let flame = self.y - (art.len() - 1) as f32 * 2.;
        let power = self.power * flicker;
        c.glow(
            self.x,
            self.y - self.r * 0.5,
            self.r * 2.95,
            self.paper,
            power * 0.33,
        );
        c.glow(
            self.x,
            flame + 1.4,
            self.r * 1.28 + 1.,
            0xff962b,
            power * 0.57,
        );
        c.glow(
            self.x,
            flame + 0.8,
            self.r * 0.57 + 1.,
            0xffdd64,
            power * 0.64,
        );
        self.reflection(c, t);

        let cx = self.x.floor() as i32;
        let base = (self.y * 0.5).floor() as i32;
        let sway = (t * 2.03 + self.phase).sin();
        let wick = mix(0xffbe47, 0xfffbd8, flicker);
        for (j, line) in art.iter().enumerate() {
            let y = base + 1 + j as i32 - art.len() as i32;
            if (y as usize) >= c.h {
                continue;
            }
            let from_base = art.len() - j - 1;
            let v = j as f32 / (art.len() - 1) as f32;
            for (i, mut ch) in line.chars().enumerate() {
                let offset = i as i32 - line.len() as i32 / 2;
                let x = cx + offset;
                if (x as usize) >= c.w || (ch == ' ' && from_base > 2) {
                    continue;
                }
                let cell = &mut c.cells[y as usize * c.w + x as usize];
                let u = offset as f32 / self.r;
                let heart = smooth(0.93, 0., u.abs());
                let gleam = (6.8 * u - 1.7 * t + self.phase + 1.6 * v).cos();
                let fold = 0.22 + 0.42 * heart + 0.17 * gleam - 0.24 * v;
                let paper = mix(self.paper, 0xffb827, fold);
                let rim = mix(0xff8727, 0xffef9c, 0.45 + 0.41 * heart + 0.21 * gleam);
                let is_flame = matches!(ch, '*' | '|') || j == 0;
                let (bg, fg) = if is_flame {
                    if ch == '\'' {
                        ch = if sway > 0.48 {
                            '/'
                        } else if sway < -0.48 {
                            '\\'
                        } else {
                            '\''
                        };
                    }
                    (mix(cell.bg, 0xffb31b, 0.57), wick)
                } else {
                    (mix(cell.bg, paper, 0.51 + 0.37 * heart), rim)
                };
                cell.bg = mix(cell.bg, bg, self.power);
                cell.ch = ch;
                cell.fg = if ch == ' ' {
                    0
                } else {
                    mix(cell.bg, fg, self.power)
                };
            }
        }
    }
}

impl Scene {
    fn water(&self, c: &mut Canvas) {
        let t = self.t;
        for y in 0..c.h {
            let v = (y as f32 + 0.5) / c.h as f32;
            let deep = mix(0x122d55, PALETTE[0], smooth(0., 0.85, v));
            let current = (1.28 * y as f32 - 0.57 * t).cos();
            for x in 0..c.w {
                let u = (x as f32 + 0.5) / c.w as f32;
                let swell = noise2(3.5 * u + 0.042 * t, 5.8 * v - 0.069 * t);
                let sheen = smooth(0.38, 0., (u - 0.31 + v * 0.18 + 0.061 * swell).abs());
                let bg = mix(
                    deep,
                    0x1b6490,
                    (0.18 + 0.14 * swell + 0.07 * current) * (0.46 + sheen),
                );
                let ripple = noise2(
                    x as f32 / (5.7 + v * 9.) + 0.12 * t,
                    y as f32 * 0.85 - 0.17 * t,
                );
                if ripple > 0.33 {
                    let ch = if ripple > 0.72 {
                        '~'
                    } else if ripple > 0.52 {
                        '-'
                    } else {
                        '·'
                    };
                    let fg = mix(bg, 0x5ab5d3, (ripple - 0.23) * (0.36 + 0.48 * sheen));
                    c.put(x as i32, y as i32, ch, fg, bg);
                } else {
                    c.bg(x as i32, y as i32, bg);
                }
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            t: 0.,
            flow: 0.48,
            size: 0.,
            count: 0,
        };
        scene.resize(w, h);
        scene
    }
    fn resize(&mut self, w: usize, h: usize) {
        self.size = (2. * h as f32).min(w as f32 * 0.64);
        // Give each reflection a channel; a closer pair must fit two open blooms.
        self.count = (self.size / 13.).round().clamp(4., 6.) as usize + 1;
    }
    fn update(&mut self, dt: f32) {
        self.t += dt;
        self.flow = (self.flow + dt * (0.119 + 0.012 * (self.t * 0.41).sin())) % 32.;
    }
    fn render(&self, c: &mut Canvas) {
        self.water(c);
        let w = c.w as f32;
        let h = (2 * c.h) as f32;
        let count = self.count;
        // Neighbours are displaced across the current, not along it. Their
        // stagger stays intact around the bend, including when a new one enters.
        for i in 0..count {
            let id = (i + 32 - self.flow as usize) % 32;
            let phase = (id as f32 * 0.381966).fract() * TAU;
            let p = (i as f32 + self.flow.fract()) / count as f32;
            let z = p * (0.68 + 0.32 * p);
            let side = if id.is_multiple_of(2) { 1. } else { -1. };
            let lateral = side * (0.064 + 0.041 * z) + 0.012 * (phase + self.t * 0.26).sin();
            let u = 0.83 - 0.59 * z + lateral + 0.021 * (z * 6.4).sin();
            let v = 0.134 + 0.645 * z + lateral * 0.94;
            let bob = 0.46 * (phase + self.t * 1.42).sin();
            let fade = smooth(0., 0.072, p) * smooth(1., 0.925, p);
            let lotus = Lotus {
                x: w * u,
                y: h * v + bob,
                r: (self.size * (0.026 + 0.147 * z)).max(1.35),
                phase,
                power: fade * (0.73 + 0.27 * z),
                paper: mix(0xff6320, 0xe32e48, 0.51 + 0.45 * phase.cos()),
            };
            lotus.draw(c, self.t);
        }
    }
}
