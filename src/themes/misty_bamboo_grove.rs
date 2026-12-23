use crate::*;

pub const NAME: &str = "Rừng trúc trong sương";
pub const PALETTE: [Color; 5] = [0x07191a, 0x164338, 0x457955, 0xa0bd79, 0xf2edc1];

pub struct Scene {
    time: f64,
    paper: Vec<Cell>,
    grove: [Vec<Cane>; 3],
}

// Fans from shared root beds, not parallel rows. The clearing between the
// two nearest groups opens into the light a little right of centre.
// Each tuple is (foot, lean, girth relative to its plane).
const PLANES: [&[(f32, f32, f32)]; 3] = [
    &[
        (0.43, -0.061, 0.81),
        (0.67, 0.074, 0.93),
        (0.25, 0.19, 1.12),
        (0.79, -0.19, 0.84),
        (0.035, 0.125, 1.14),
        (0.47, -0.023, 0.57),
        (0.62, 0.123, 0.62),
        (0.95, -0.081, 1.2),
        (0.28, -0.19, 0.81),
        (0.69, 0.044, 0.71),
        (0.41, -0.16, 0.95),
    ],
    &[
        (0.31, 0.11, 0.91),
        (0.76, -0.126, 1.05),
        (0.09, -0.132, 1.13),
        (0.965, -0.12, 0.95),
        (0.32, -0.139, 0.69),
        (0.735, 0.047, 0.65),
    ],
    &[
        (0.165, 0.154, 1.09),
        (0.87, -0.086, 0.96),
        (0.055, -0.015, 0.69),
        (0.916, 0.186, 0.67),
    ],
];

type Point = (f32, f32);

struct Node {
    up: f32,
    reach: f32,
    phase: f32,
}

struct Cane {
    root: f32,
    lean: f32,
    bow: f32,
    radius: f32,
    side: f32,
    phase: f32,
    depth: usize,
    nodes: Vec<Node>,
}

// Filter the wash independently from the calligraphic line on top. A feathery
// edge crossing an older stroke shouldn't replace it with a full-strength mark.
fn ink(cell: &mut Cell, ch: char, line: Color, wash: Color, alpha: f32) {
    if alpha < 0.004 {
        return;
    }
    if cell.ch == ' ' {
        cell.fg = cell.bg;
        cell.ch = ch;
    } else if alpha > 0.56 {
        cell.ch = ch;
    }
    cell.fg = mix(cell.fg, line, alpha);
    cell.bg = mix(cell.bg, wash, alpha);
}

// Project each cell onto the spine. A lance has a bowed back, a broad
// shoulder close to the stem and a point; the twig is a straight taper.
fn stroke(c: &mut Canvas, a: Point, b: Point, width: f32, color: Color, opacity: f32, leaf: bool) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx.hypot(dy).max(0.01);
    let (tx, ty) = (dx / length, dy / length);
    let bow = if leaf {
        -0.115 * length * tx.signum()
    } else {
        0.
    };
    let pad = width + bow.abs() + 1.3;
    let x0 = (a.0.min(b.0) - pad) as usize;
    let x1 = ((a.0.max(b.0) + pad).ceil() as usize).min(c.w);
    let y0 = ((a.1.min(b.1) - pad) * 0.5) as usize;
    let y1 = (((a.1.max(b.1) + pad) * 0.5).ceil() as usize).min(c.h);
    let ch = if ty.abs() < 0.36 {
        '-'
    } else if tx * ty > 0. {
        '\\'
    } else {
        '/'
    };
    let filter = 0.61 + 0.51 * tx.abs();
    for j in y0..y1 {
        let y = 2. * j as f32 + 1. - a.1;
        for i in x0..x1 {
            let x = i as f32 + 0.5 - a.0;
            let along = x * tx + y * ty;
            let t = sat(along / length);
            let arc = 4. * t * (1. - t);
            let across = y * tx - x * ty - arc * bow;
            let d = (across * across + (along - t * length).powi(2)).sqrt();
            let shape = if leaf {
                arc * (1.36 - 0.87 * t)
            } else {
                1. - 0.48 * t
            };
            let radius = width * shape;
            let coverage = smooth(radius + filter, radius * 0.24, d);
            let alpha = opacity * coverage * (0.38 + 0.62 * shape);
            if alpha > 0.004 {
                let cell = &mut c.cells[j * c.w + i];
                let wash = mix(cell.bg, color, 0.26 + 0.55 * radius);
                ink(cell, ch, color, wash, alpha);
            }
        }
    }
}

impl Cane {
    fn axis(&self, up: f32, wind: f32) -> f32 {
        self.root + up * (self.lean + self.bow * 4. * (1. - up) + wind * up)
    }

    fn stem(&self, c: &mut Canvas, wind: f32) {
        let mut joint = 0;
        for j in (0..c.h).rev() {
            let up = 1. - (j as f32 + 0.5) / c.h as f32;
            while joint + 1 < self.nodes.len()
                && up * 2. > self.nodes[joint].up + self.nodes[joint + 1].up
            {
                joint += 1;
            }
            let dist = (up - self.nodes[joint].up) * 2. * c.h as f32;
            let cx = self.axis(up, wind);
            let swelling = smooth(2.1, 0., dist.abs());
            let radius = self.radius * (1. - 0.27 * up) * (1. + 0.18 * swelling);
            let opacity = match self.depth {
                0 => 0.34 * smooth(0.09, 0.51, up),
                1 => 0.48 + 0.38 * smooth(0.05, 0.44, up),
                _ => 1.,
            };
            let shaft = 0.61 + 0.39 * (9. * up + self.phase).cos();
            let base = [0.29, 0.14, 0.026][self.depth];
            let left = (cx - radius - 0.5) as usize;
            let right = ((cx + radius + 0.5).ceil() as usize).min(c.w);
            for i in left..right {
                let dx = i as f32 + 0.5 - cx;
                let coverage = sat(radius + 0.5 - dx.abs()).min(2. * radius);
                let side = dx * self.side / radius.max(0.65);
                let sheen = smooth(-0.82, 0.69, side) * smooth(1.33, 0.71, side);
                let glint = smooth(0.52, 0., (side - 0.63).abs());
                let light = sheen * (0.19 + 0.19 * shaft) + glint * 0.13;
                let ring = dist - 0.29 * side * side;
                let under = smooth(1.8, 0.1, (ring + 1.54).abs());
                let body = (base + light + 0.06 * (1. - up)) * (1. - 0.68 * under);
                let wash = c.p(body + swelling * 0.116);
                let (ch, line) = if dist.abs() <= 1. {
                    // Raised collar and the narrow shadow just beneath it.
                    (if dist < 0. { '=' } else { '_' }, c.p(0.47 + 0.36 * sheen))
                } else {
                    let ch = if self.depth == 0 || side < -0.21 {
                        ':'
                    } else {
                        '|'
                    };
                    (ch, c.p(body + 0.045 + 0.19 * sheen))
                };
                ink(
                    &mut c.cells[j * c.w + i],
                    ch,
                    line,
                    wash,
                    coverage * opacity,
                );
            }
        }
    }

    fn sprays(&self, c: &mut Canvas, wind: f32, time: f32) {
        let tone = [0.31, 0.17, 0.044][self.depth];
        let opacity = [0.38, 0.86, 1.][self.depth];
        let wood = c.p(tone + 0.065);
        for node in &self.nodes {
            if node.reach == 0. {
                continue;
            }
            let x = self.axis(node.up, wind);
            let y = (1. - node.up) * 2. * c.h as f32;
            let reach = node.reach;
            let len = reach.abs();
            let wave = (time * 0.71 - 0.036 * x + node.phase).sin();
            let lift = len * (0.36 + 0.19 * node.phase.cos() + 0.054 * wave);
            let elbow = (x + reach * 0.36, y - lift * 0.77);
            let end = (x + reach, y - lift);
            let fork = (x + reach * 0.66, y - lift - len * (0.31 + 0.037 * wave));
            stroke(c, (x, y), elbow, 0.38, wood, opacity, false);
            stroke(c, elbow, end, 0.27, wood, opacity, false);
            stroke(c, elbow, fork, 0.21, wood, opacity, false);
            // Alternate leaflets, a lifted lateral and a drooping terminal fan.
            for (k, (base, angle, size)) in [
                (elbow, 1.28, 0.43),
                (fork, -0.91, 0.41),
                (fork, -0.16, 0.57),
                (end, -0.34, 0.63),
                (end, 0.39, 0.73),
                (end, 1.04, 0.54),
            ]
            .into_iter()
            .enumerate()
            {
                let phase = node.phase + k as f32 * 2.41;
                let pitch =
                    angle + 0.19 * phase.cos() + 0.08 * wave + 0.053 * (time * 1.18 + phase).sin();
                let (s, co) = pitch.sin_cos();
                let blade = len * size * (1. + 0.19 * phase.sin());
                let tip = (base.0 + reach.signum() * blade * co, base.1 + blade * s);
                let color = c.p(tone + 0.13 + 0.12 * phase.cos() - 0.045 * s);
                stroke(
                    c,
                    base,
                    tip,
                    (blade * 0.081).clamp(0.28, 0.79),
                    color,
                    opacity,
                    true,
                );
            }
        }
    }
}

fn mist(c: &mut Canvas, t: f32, depth: usize) {
    let high = [0.56, 0.735, 0.9][depth];
    let width = [0.24, 0.17, 0.13][depth];
    let drift = t * [0.037, -0.058, 0.082][depth];
    for x in 0..c.w {
        let u = (x as f32 + 0.5) / c.w as f32;
        let centre = high + 0.052 * (8. * u - 3. * drift + depth as f32 * 4.).sin();
        let light = smooth(0.65, 0., (u - 0.56).abs());
        let tint = mix(0x77ae9c, 0xeff3d5, light);
        let start = ((centre - width - 0.04) * c.h as f32) as usize;
        let end = (((centre + width + 0.04) * c.h as f32).ceil() as usize).min(c.h);
        for y in start..end {
            let v = (y as f32 + 0.5) / c.h as f32;
            let curl = noise2(3.1 * u - drift, 11. * v);
            let d = smooth(width, 0., (v - centre + 0.035 * curl).abs());
            let alpha = [0.22, 0.39, 0.21][depth] * d * (0.81 + 0.58 * curl);
            if alpha < 0.004 {
                continue;
            }
            let cell = &mut c.cells[y * c.w + x];
            cell.bg = mix(cell.bg, tint, alpha);
            if cell.ch != ' ' {
                cell.fg = mix(cell.fg, tint, alpha);
            } else {
                let thread = noise2(8. * u - drift * 1.7, v * 31.);
                if thread > 0.15 {
                    cell.ch = '~';
                    cell.fg = mix(cell.bg, 0xf5ffed, alpha * (thread - 0.15) * 1.46);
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
            grove: Default::default(),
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
                let opening = sat(1. - 3.1 * (u - 0.56).powi(2) - 2.15 * (v - 0.52).powi(2));
                let shaft = u + 0.26 * v;
                let rays = smooth(0.16, 0., (shaft - 0.67).abs())
                    + 0.51 * smooth(0.061, 0., (shaft - 0.83).abs());
                let wash = noise2(4. * u, 3.1 * v) + 0.28 * noise2(14. * u, 9. * v);
                let tone = 0.092 + 0.53 * opening + 0.069 * wash + 0.094 * rays;
                let sky = mix(palette.at(tone), 0xe4f2d3, opening * (0.28 + 0.41 * rays));
                self.paper.push(Cell::solid(mix(
                    sky,
                    0x173d36,
                    0.73 * smooth(0.76, 1.02, v),
                )));
            }
        }
        let size = (h as f32 * 2.).min(w as f32 * 0.86).max(1.);
        let mut rng = Rng::new(0xbab0_58ed_713f);
        for (depth, plane) in self.grove.iter_mut().enumerate() {
            plane.clear();
            let count = if w < 65 {
                [5, 3, 2][depth]
            } else {
                PLANES[depth].len()
            };
            for &(x, lean, girth) in &PLANES[depth][..count] {
                let side = if x < 0.56 { 1. } else { -1. };
                let phase = rng.phase();
                let mut nodes = Vec::new();
                let spacing = [0.15, 0.186, 0.224][depth] * rng.range(0.89, 1.15);
                let mut up = rng.range(0.01, spacing);
                let mut next = rng.range(0.23, 0.63);
                while up < 1.05 {
                    let mut reach = 0.;
                    if up > next {
                        let dir = if rng.unit() < 0.28 { -side } else { side };
                        reach = size * [0.081, 0.126, 0.174][depth] * rng.range(0.74, 1.18) * dir;
                        next = up + rng.range(0.28, 0.46);
                    }
                    nodes.push(Node {
                        up,
                        reach,
                        phase: rng.phase(),
                    });
                    up += spacing * rng.range(0.91, 1.1) * (1.12 - 0.29 * up);
                }
                plane.push(Cane {
                    root: x * w as f32,
                    lean: size * lean,
                    bow: size * rng.range(-0.027, 0.027),
                    radius: girth
                        * (size * [0.011, 0.018, 0.034][depth]).max([0.48, 0.68, 1.08][depth]),
                    side,
                    phase,
                    depth,
                    nodes,
                });
            }
        }
    }

    fn update(&mut self, dt: f32) {
        self.time += f64::from(dt);
    }

    fn render(&self, c: &mut Canvas) {
        c.cells.copy_from_slice(&self.paper);
        let t = self.time as f32;
        let (w, h) = (c.w as f32, c.h as f32 * 2.);
        let size = h.min(w * 0.86);
        for (depth, plane) in self.grove.iter().enumerate() {
            for cane in plane {
                let wave =
                    (t * 0.46 - cane.root * 0.029).sin() + 0.38 * (t * 0.77 + cane.phase).sin();
                let wind = size * 0.015 * wave;
                cane.stem(c, wind);
                cane.sprays(c, wind, t);
            }
            mist(c, t, depth);
        }
        for i in 0..if c.w < 65 { 2 } else { 4 } {
            let phase = i as f32 * 2.4;
            let fall = (0.11 + i as f32 * 0.29 + t * (0.047 + 0.008 * phase.cos())).fract();
            let turn = t * (0.83 + 0.17 * phase.sin()) + phase;
            let x = w * (0.22 + 0.55 * (i as f32 * 0.618).fract() + 0.081 * fall)
                + size * 0.064 * turn.sin();
            let y = h * (1.25 * fall - 0.125) + size * 0.021 * (2. * turn).sin();
            let len = (size * 0.061).max(1.85) * (0.89 + 0.16 * phase.cos());
            let (s, co) = (turn * 1.18).sin_cos();
            let tip = (x + len * co, y + len * s * 0.73);
            let color = c.p(0.58 + 0.32 * (turn * 1.49).cos());
            stroke(c, (x, y), tip, 0.34 + 0.16 * co.abs(), color, 1., true);
        }
    }
}
