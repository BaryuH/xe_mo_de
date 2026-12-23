use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Rừng trúc trong sương";
pub const PALETTE: [Color; 5] = [0x0B1210, 0x1B3B2B, 0x3A6B4C, 0x8AB17D, 0xD8E2DC];

pub struct Scene {
    time: f64,
    paper: Vec<Cell>,
}

// Root position, lean, bow and girth. Leave a break in the canopy just right of centre.
const PLANES: [&[(f32, f32, f32, f32)]; 3] = [
    &[
        (0.41, -0.035, 0.016, 0.85),
        (0.65, 0.085, -0.026, 1.0),
        (0.24, 0.062, 0.015, 0.95),
        (0.79, -0.095, 0.032, 0.8),
        (0.035, 0.095, -0.02, 1.2),
        (0.46, -0.053, -0.014, 0.63),
        (0.58, 0.14, 0.02, 0.68),
        (0.965, -0.035, -0.014, 1.1),
        (0.29, -0.16, 0.036, 0.8),
        (0.685, -0.01, -0.015, 0.7),
    ],
    &[
        (0.345, -0.085, 0.025, 0.86),
        (0.72, 0.14, -0.01, 0.94),
        (0.06, 0.12, -0.018, 1.1),
        (0.935, 0.045, -0.04, 0.86),
        (0.28, -0.165, 0.018, 0.66),
    ],
    &[
        (0.16, 0.145, -0.036, 1.08),
        (0.87, -0.14, 0.045, 0.92),
        (0.028, -0.018, 0.025, 0.75),
    ],
];

// A brush stroke with a bowed spine, a full shoulder and a fine point.
fn blade(c: &mut Canvas, x: f32, y: f32, dx: f32, dy: f32, width: f32, color: Color) {
    let steps = (2.6 * dx.abs().max(dy.abs())).ceil().max(3.) as usize;
    let norm = dx.hypot(dy).max(0.1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let bow = t * (1. - t);
        let px = x + dx * t;
        let py = y + dy * t - 0.52 * norm * bow;
        c.dot(px, py, color);
        let r = width * bow * (6. - 4. * t);
        if r > 0.16 {
            let ox = dy * r / norm;
            let oy = dx * r / norm;
            c.dot(px - ox, py + oy, color);
            c.dot(px + ox, py - oy, color);
        }
    }
}

struct Cane {
    root: f32,
    lean: f32,
    bow: f32,
    radius: f32,
    phase: f32,
    gust: f32,
    spacing: f32,
    depth: usize,
}

impl Cane {
    fn axis(&self, up: f32) -> f32 {
        self.root + up * (self.lean + self.bow * 4. * (1. - up) + self.gust * up)
    }

    fn stem(&self, c: &mut Canvas) {
        let h = (2 * c.h) as f32;
        let face = if self.root < c.w as f32 * 0.55 {
            1.
        } else {
            -1.
        };
        let base = [0.18, 0.105, 0.015][self.depth];
        for row in 0..2 * c.h {
            let up = 1. - (row as f32 + 0.5) / h;
            let cx = self.axis(up);
            let joint = (up / self.spacing + self.phase).fract();
            let dist = (joint - 0.5) * self.spacing * h;
            let radius =
                self.radius * (1. - 0.23 * up) * (1. + 0.19 * smooth(1.6, 0.4, dist.abs()));
            let opacity = [
                0.39 * smooth(0.15, 0.58, up),
                0.55 + 0.37 * smooth(0.05, 0.42, up),
                1.,
            ][self.depth];
            if opacity == 0. {
                continue;
            }
            let left = (cx - radius - 0.5).ceil() as usize;
            let right = ((cx + radius + 0.5).ceil() as usize).min(c.w);
            for x in left..right {
                let dx = x as f32 + 0.5 - cx;
                let coverage = sat(radius + 0.5 - dx.abs()).min(2. * radius);
                let side = dx * face / radius;
                let sheen = smooth(-0.55, 0.72, side) * smooth(1.1, 0.72, side);
                let rim = dist + 0.33 * side * side;
                let light = 0.23 * sheen + 0.035 * joint;
                let body = lerp(base + light, 0., smooth(1.15, 0.12, (rim + 0.77).abs()));
                let ink = c.p(lerp(
                    body,
                    0.47 + 0.23 * sheen,
                    smooth(0.95, 0.15, rim.abs()),
                ));
                let cell = c.cells[row / 2 * c.w + x];
                let wash = match (cell.ch, row % 2) {
                    ('▀', 0) | ('▄', 1) => cell.fg,
                    _ => cell.bg,
                };
                c.half(x as i32, row as i32, mix(wash, ink, coverage * opacity));
            }
        }
    }

    fn sprays(&self, c: &mut Canvas, size: f32, time: f32) {
        let side = if self.root < 0.55 * c.w as f32 {
            1.
        } else {
            -1.
        };
        let mut up = (0.5 - self.phase).rem_euclid(1.) * self.spacing;
        let mut node = 0;
        while up < 1.06 {
            let phase = self.phase * TAU + node as f32 * 2.39;
            if up > 0.29 && (node + (self.phase * 9.) as usize) % 2 == 0 {
                let dir = if phase.cos() < -0.44 { -side } else { side };
                let x = self.axis(up);
                let y = (1. - up) * 2. * c.h as f32;
                let length = size * [0.085, 0.134, 0.19][self.depth] * (1. + 0.22 * phase.sin());
                let sway = (time * 0.89 + phase + up).sin();
                let rise = length * (0.28 + 0.17 * phase.cos() + 0.065 * sway);
                let tone = [0.32, 0.19, 0.06][self.depth];
                // Wash out the whole spray together rather than changing ink at each dot.
                let sample_x = ((x + dir * length * 0.68) as usize).min(c.w - 1);
                let sample_y = ((y * 0.5) as usize).min(c.h - 1);
                let haze = c.cells[sample_y * c.w + sample_x].bg;
                let opacity = [0.29, 0.79, 1.][self.depth];
                let branch = mix(haze, c.p(tone), opacity);
                let mut px = x;
                let mut py = y;
                for i in 1..=4 {
                    let t = i as f32 * 0.25;
                    let tx = x + length * dir * t;
                    let ty = y - rise * t - length * 0.48 * t * (1. - t);
                    c.line(px, py, tx, ty, branch);
                    px = tx;
                    py = ty;
                    if i == 1 || (i == 3 && length < 9.) {
                        continue;
                    }
                    let turn = phase + i as f32 * 2.1;
                    let tilt = 0.26 * turn.sin() + 0.11 * (time * 1.43 + turn).sin();
                    let n = if i == 4 && self.depth > 0 { 3 } else { 2 };
                    for j in 0..n {
                        let angle = tilt + [0.83, -0.48, 0.14][j];
                        let len = length * (0.45 + 0.125 * (turn + j as f32).cos());
                        let (s, co) = angle.sin_cos();
                        let color = c.p(tone + 0.08 + 0.11 * (turn * 1.7 + j as f32).cos());
                        blade(
                            c,
                            tx,
                            ty,
                            dir * len * co,
                            len * s,
                            (len * 0.068).min(0.64),
                            mix(haze, color, opacity),
                        );
                    }
                }
            }
            node += 1;
            up += self.spacing;
        }
    }
}

fn mist(c: &mut Canvas, time: f32) {
    for x in 0..c.w {
        let u = (x as f32 + 0.5) / c.w as f32;
        let gust = 8. * u - time * 0.19;
        let high = 0.72 + 0.049 * gust.sin() + 0.018 * (gust * 2.3).cos();
        let low = 0.90 + 0.044 * (11. * u - time * 0.37).cos();
        for y in c.h / 2..c.h {
            let v = (y as f32 + 0.5) / c.h as f32;
            let curl = noise2(4.2 * u - 0.13 * time, v * 12.);
            let veil = smooth(0.135, 0., (v - high + 0.02 * curl).abs());
            let wisp = smooth(0.105, 0., (v - low + 0.03 * curl).abs());
            let density = (0.31 * veil + 0.26 * wisp) * (0.72 + 0.42 * curl);
            if density < 0.005 {
                continue;
            }
            let cell = &mut c.cells[y * c.w + x];
            cell.bg = mix(cell.bg, PALETTE[4], density);
            if cell.ch != ' ' {
                cell.fg = mix(cell.fg, PALETTE[4], density);
            } else if density > 0.155 {
                let thread = noise2(9. * u - time * 0.29, v * 34.);
                if thread > 0.16 {
                    cell.ch = if thread > 0.43 { '~' } else { '░' };
                    cell.fg = mix(cell.bg, PALETTE[4], (thread - 0.16) * 0.38);
                }
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            time: 0.,
            paper: Vec::new(),
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        let palette = Palette::new(PALETTE);
        self.paper.clear();
        self.paper.reserve(w * h);
        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32;
                let wash = noise2(4. * u, 2.8 * v) + 0.25 * noise2(12. * u, 9. * v);
                let light = sat(1. - 3.1 * (u - 0.55).powi(2) - 2.25 * (v - 0.53).powi(2));
                let tone = 0.085 + 0.59 * light + 0.052 * wash + 0.11 * smooth(0.28, 0.8, v);
                self.paper.push(Cell::solid(mix(
                    palette.at(tone),
                    PALETTE[4],
                    0.32 * light * light,
                )));
            }
        }
    }

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
    }

    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        c.cells.copy_from_slice(&self.paper);
        let time = self.time as f32;
        let w = c.w as f32;
        let h = (c.h * 2) as f32;
        let size = h.min(w * 0.86).max(10.);
        let drift = size * 0.018 * (time * 0.19).sin();
        let breeze = (time * 0.62).sin() + 0.38 * (time * 1.11).cos();
        let mut rng = Rng::new(0xbab0_58ed_713f);
        for (depth, &plane) in PLANES.iter().enumerate() {
            let count = if c.w < 65 {
                [4, 3, 2][depth]
            } else {
                plane.len()
            };
            for &(x, lean, bow, girth) in &plane[..count] {
                let phase = rng.unit();
                let cane = Cane {
                    root: w * x + drift * [0.15, 0.47, 1.][depth],
                    lean: size * lean,
                    bow: size * bow,
                    radius: girth
                        * (size * [0.009, 0.015, 0.026][depth]).max([0.44, 0.63, 0.96][depth]),
                    phase,
                    gust: size * (0.015 * breeze + 0.007 * (0.75 * time + phase * TAU).sin()),
                    spacing: [0.127, 0.167, 0.206][depth] * rng.range(0.85, 1.08),
                    depth,
                };
                cane.stem(c);
                cane.sprays(c, size, time);
            }
            if depth == 1 {
                mist(c, time);
            }
        }

        for i in 0..if c.w < 65 { 3 } else { 5 } {
            let phase = i as f32 * 2.4;
            let fall = (0.11 + i as f32 * 0.37 + time * (0.049 + 0.009 * phase.cos())).fract();
            let turn = time * (1.14 + 0.25 * phase.sin()) + phase;
            let x = w * (0.24 + 0.45 * (i as f32 * 0.618).fract() + 0.09 * fall)
                + size * 0.058 * turn.sin();
            let y = h * (1.19 * fall - 0.095) + size * 0.019 * (2. * turn).sin();
            let len = (size * 0.053).max(1.7) * (0.82 + 0.17 * phase.cos());
            let (s, co) = (turn * 1.46).sin_cos();
            let color = c.p(0.72 + 0.26 * (turn * 1.9).cos());
            blade(
                c,
                x,
                y,
                len * co,
                len * s * 0.61,
                0.32 * turn.cos().abs(),
                color,
            );
        }
    }
}
