use crate::*;

pub const NAME: &str = "Mưa mã";
pub const PALETTE: [Color; 5] = [0x010607, 0x064039, 0x0BA461, 0x56FA94, 0xE3FFF5];

const CODE: &[u8] = b"01{}<>/$:;|ABCDEFGHJKLMNPRSTUXYZ234679";
const MICRO: [char; 12] = ['⠏', '⠳', '⠅', '⠽', '⠇', '⠚', '⠹', '⠗', '⠭', '⠼', '⠑', '⠪'];

#[derive(Clone, Copy)]
enum Plane {
    Distant,
    Middle,
    Near,
}

struct Stream {
    x: usize,
    plane: Plane,
    head: f32,
    length: f32,
    speed: f32,
    depth: f32,
    tint: Color,
    seed: u32,
}

impl Stream {
    fn new(x: usize, plane: Plane, h: f32, rng: &mut Rng) -> Self {
        let depth = match plane {
            Plane::Distant => rng.range(0.06, 0.28),
            Plane::Middle => rng.range(0.28, 0.67),
            Plane::Near => rng.range(0.79, 1.),
        };
        let scale = h.clamp(5., 48.);
        Self {
            x,
            plane,
            head: -1.,
            length: 2. + scale * rng.range(0.20, 0.56) * (0.7 + depth * 0.73),
            speed: (1.45 + depth * 6.8) * rng.range(0.78, 1.26) * (0.67 + scale * 0.012),
            depth,
            tint: match (rng.unit() * 4.) as u32 {
                0 => 0x50FFD5,
                1 => 0xACFF65,
                _ => 0x35FF84,
            },
            seed: (rng.unit() * 16777216.) as u32,
        }
    }

    // Address the tape by screen row, not distance to the moving head. A glyph
    // stays put as the phosphor decays, even on frames between two rows.
    fn bits(&self, row: usize) -> u32 {
        let k = self.seed.wrapping_add(row as u32).wrapping_mul(0x9e3779b9);
        (k ^ (k >> 16)).wrapping_mul(0x7feb352d)
    }

    fn distant(&self, c: &mut Canvas) {
        let vx = c.w as f32 * 0.54;
        let vy = c.h as f32 * 0.36;
        let slope = (self.x as f32 + 0.5 - vx) * 0.19 / c.w as f32;
        let project = |y: f32| self.x as f32 + 0.5 + slope * (y - vy);
        let brightness = 0.26 + 1.6 * self.depth;
        for y in (self.head - self.length).ceil() as usize..(self.head as usize + 1).min(c.h) {
            let d = self.head - y as f32;
            let bits = self.bits(y);
            if d < 0. || bits & 7 == 0 {
                continue;
            }
            let fade = (1. - d / self.length) * brightness;
            let light = (fade * 18.).round() / 18.;
            if light > 0. {
                let x = project(y as f32).floor() as i32;
                let ch = MICRO[(bits >> 8) as usize % MICRO.len()];
                c.ink(x, y as i32, ch, mix(PALETTE[0], 0x087169, light));
            }
        }
        // The most distant points can move in quarter-row increments.
        let x = project(self.head);
        c.dot(x, self.head * 2. + 1., scale(0x56EFC6, brightness));
    }

    fn letters(&self, c: &mut Canvas, wave: f32) {
        let z = self.depth;
        let x = self.x as f32 + 0.5;
        let h = c.h as f32;
        let u = x / c.w as f32;
        let shade = 1. - smooth(0.46, 0.08, u) * 0.48;
        let exposure = |y: f32| lerp(shade, 1., smooth(0.13, 0.61, y / h));
        let power = z * z;
        c.glow(
            x,
            self.head * 2. + 1.,
            1.5 + 2.65 * z,
            self.tint,
            (0.04 + 0.20 * power) * exposure(self.head),
        );

        // A low rolling return wave travels up through the falling columns.
        // Only selected addresses change on its crest, once per crossing.
        let period = h + 13.;
        let phase = wave + (0.095 * x).sin() * 0.055 + 0.06 * z;
        let top = (self.head - self.length).ceil() as usize;
        let end = ((self.head + 1.1).ceil() as usize).min(c.h);
        for y in top..end {
            let d = self.head - y as f32;
            let bits = self.bits(y);
            let pass = phase + y as f32 / period;
            let crest = 1. - smooth(0., 2.3, (pass - pass.round()).abs() * period);
            let shift = if bits & 3 == 0 {
                pass.floor() as i32 * 7
            } else {
                0
            };
            let index = ((bits >> 8) as i32 + shift).rem_euclid(CODE.len() as i32);
            let glyph = CODE[index as usize] as char;

            // Cross-fade the hot core over adjacent glyphs. The longer green
            // afterimage falls away independently of the white leading edge.
            let front = smooth(-1.1, -0.04, d);
            let core = smooth(1.55, 0.04, d);
            let tail = sat(1. - d / self.length);
            let grain = 0.74 + (bits >> 24) as f32 * 0.001;
            let lit = exposure(y as f32);
            let trail = tail * (0.58 + 0.42 * tail) * grain * lit;
            let level = trail * (0.20 + 0.62 * z + 0.21 * crest);
            let green = mix(c.p(level), self.tint, level * 0.34);
            let hot = mix(green, PALETTE[4], core * (0.12 + power) * lit);
            let cell = &mut c.cells[y * c.w + self.x];
            let alpha = front * smooth(0., 0.13, tail);
            let bg = mix(cell.bg, self.tint, alpha * level * (0.045 + 0.07 * power));
            let fg = mix(bg, hot, alpha);
            if fg != bg {
                *cell = Cell { ch: glyph, fg, bg };
            }
        }
    }
}

pub struct Scene {
    rng: Rng,
    streams: Vec<Stream>,
    mist: Vec<Color>,
    height: f32,
    wave: f32,
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            rng: Rng::new(307),
            streams: Vec::new(),
            mist: Vec::new(),
            height: 0.,
            wave: 0.,
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.height = h as f32;
        self.mist.clear();
        self.mist.reserve(w * h);
        for y in 0..h {
            let v = y as f32 / self.height;
            for x in 0..w {
                let u = x as f32 / w as f32;
                let haze = noise2(3.4 * u + 0.2, v * 1.7);
                let curtain = noise2(x as f32 * 0.068, v * 0.31 + 3.);
                let light = sat(0.34 + 0.25 * haze + 0.18 * curtain - 0.6 * (v - 0.58).powi(2));
                self.mist.push(mix(PALETTE[0], 0x04322C, light * light));
            }
        }

        self.streams.clear();
        let mut add = |x, plane, rng: &mut Rng| {
            let mut s = Stream::new(x, plane, self.height, rng);
            s.head = rng.range(0., self.height + s.length);
            self.streams.push(s);
        };
        for x in 0..w {
            if self.rng.unit() < 0.56 {
                add(x, Plane::Distant, &mut self.rng);
            }
        }
        let mut next = (self.rng.unit() * w.min(4) as f32) as usize;
        for x in 0..w {
            if x == next {
                add(x, Plane::Near, &mut self.rng);
                next += self.rng.range(3., 7.) as usize;
            } else if self.rng.unit() < 0.55 {
                add(x, Plane::Middle, &mut self.rng);
            }
        }
    }

    fn update(&mut self, dt: f32) {
        self.wave = (self.wave + dt * 0.14) % CODE.len() as f32;
        for s in &mut self.streams {
            s.head += dt * s.speed;
            let end = self.height + s.length;
            if s.head >= end {
                let elapsed = (s.head - end) / s.speed;
                *s = Stream::new(s.x, s.plane, self.height, &mut self.rng);
                s.head += elapsed * s.speed;
            }
        }
    }

    fn render(&self, c: &mut Canvas) {
        for (cell, &bg) in c.cells.iter_mut().zip(&self.mist) {
            *cell = Cell::solid(bg);
        }
        for s in &self.streams {
            match s.plane {
                Plane::Distant => s.distant(c),
                _ => s.letters(c, self.wave),
            }
        }
    }
}
