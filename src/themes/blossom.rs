use crate::*;

pub const NAME: &str = "Hoa anh đào";
pub const PALETTE: [Color; 5] = [0x100f25, 0x492451, 0xb53d73, 0xff88ae, 0xffedf0];

const MOON: f32 = 0.204;
const HORIZON: f32 = 0.69;

struct Bud {
    x: f32,
    y: f32,
    radius: f32,
    light: f32,
}

struct Petal {
    x: f32,
    y: f32,
    depth: f32,
    offset: f32,
    period: f32,
    phase: f32,
    drift: f32,
}

pub struct Scene {
    time: f64,
    print: Vec<Cell>,
    tips: Vec<Bud>,
    petals: Vec<Petal>,
}

// The tree is composed in the proportions of a horizontal scroll. Only the
// skeleton stretches with the paper; flowers and bark retain their scale.
struct Tree<'a> {
    c: &'a mut Canvas,
    rng: Rng,
    buds: Vec<Bud>,
    scale: f32,
}

type Knot = (f32, f32, f32);

impl Tree<'_> {
    fn wood(&mut self, a: Knot, b: Knot) {
        let (w, h) = (self.c.w as f32, 2. * self.c.h as f32);
        let (x, y, r) = (a.0 * w, a.1 * h, a.2 * self.scale);
        let (u, v, s) = (b.0 * w, b.1 * h, b.2 * self.scale);
        if r.max(s) < 0.66 {
            self.c.line(x, y, u, v, 0x26122d);
            return;
        }
        let (dx, dy) = (u - x, v - y);
        let len2 = dx * dx + dy * dy;
        let margin = r.max(s) + 1.;
        for j in (y.min(v) - margin) as i32..=(y.max(v) + margin) as i32 {
            for i in (x.min(u) - margin) as i32..=(x.max(u) + margin) as i32 {
                let (px, py) = (i as f32 + 0.5 - x, j as f32 + 0.5 - y);
                let t = sat((px * dx + py * dy) / len2);
                let radius = lerp(r, s, t).max(0.5);
                let (nx, ny) = ((px - dx * t) / radius, (py - dy * t) / radius);
                let grain = noise2(i as f32 * 0.52, j as f32 * 0.26);
                if nx * nx + ny * ny > 1. + 0.16 * grain {
                    continue;
                }
                let light = -0.79 * nx - 0.58 * ny + 0.18 * grain;
                let wood = mix(0x0b0918, 0x381835, 0.23 + 0.31 * light + grain * 0.23);
                self.c
                    .half(i, j, mix(wood, 0x925072, 0.8 * smooth(0.58, 1.12, light)));
            }
        }
    }

    fn limb(&mut self, knots: &[Knot]) {
        for pair in knots.windows(2) {
            self.wood(pair[0], pair[1]);
        }
    }

    // Unequal forks: the leader continues, the lateral bends away, and some
    // shoots terminate a generation early. Angles are measured from the zenith.
    fn fork(&mut self, a: Knot, angle: f32, len: f32, depth: u8) {
        let bend = self.rng.range(-0.32, 0.32);
        let end = angle + bend;
        let b = (
            a.0 + 0.56 * len * end.sin(),
            a.1 - len * end.cos(),
            a.2 * 0.65,
        );
        let mid = (
            a.0 + 0.24 * len * angle.sin(),
            a.1 - 0.43 * len * angle.cos(),
            a.2 * 0.84,
        );
        self.limb(&[a, mid, b]);
        if depth == 0 || (depth == 1 && self.rng.unit() < 0.31) {
            let radius = self.scale * self.rng.range(0.02, 0.052);
            self.buds.push(Bud {
                x: b.0 * self.c.w as f32,
                y: b.1 * 2. * self.c.h as f32,
                radius,
                light: self.rng.range(0.51, 0.88) - b.1 * 0.24,
            });
            return;
        }
        let side = if self.rng.unit() < 0.5 { 1. } else { -1. };
        let leader = end - side * self.rng.range(0.15, 0.55);
        let lateral = end + side * self.rng.range(0.49, 1.08);
        let reach = len * self.rng.range(0.66, 0.88);
        self.fork(b, leader, reach, depth - 1);
        self.fork(b, lateral, len * 0.59, depth - 1);
    }

    fn sprays(&mut self, shoots: &[(f32, f32, f32, f32, u8)]) {
        let start = self.buds.len();
        for &(x, y, angle, len, depth) in shoots {
            self.fork((x, y, len * 0.107), angle, len, depth);
        }
        let buds = &self.buds[start..];
        for b in buds {
            self.c.glow(b.x, b.y, 2.8 * b.radius, 0xb72a73, 0.32);
            self.c
                .glow(b.x, b.y, 1.42 * b.radius, 0xff80a4, b.light * 0.69);
        }
        for b in buds {
            let count = (b.radius * b.radius * 1.75).ceil() as usize;
            for _ in 0..count {
                let angle = self.rng.phase();
                let d = self.rng.unit().sqrt();
                let x = b.x + angle.cos() * b.radius * d * 1.46;
                let y = b.y + angle.sin() * b.radius * d * 0.91;
                let light = b.light - 0.15 * angle.sin() * d + self.rng.range(-0.15, 0.26);
                let col = self.c.p(light);
                let shape = self.rng.unit();
                if shape < 0.33 {
                    self.c.dot(x, y, col);
                    self.c.dot(x + 0.44, y - 0.42, col);
                } else {
                    let ch = match shape {
                        s if s < 0.45 => '`',
                        s if s < 0.68 => '*',
                        s if s < 0.8 => '+',
                        s if s < 0.91 => 'o',
                        _ => ':',
                    };
                    let flower = mix(col, 0xffefd9, 0.42 * smooth(0.44, 0.88, light));
                    self.c
                        .ink(x.floor() as i32, (y * 0.5).floor() as i32, ch, flower);
                }
            }
        }
    }

    fn paint(&mut self) {
        // The far boughs are printed first so the dark elbow cuts across them.
        self.limb(&[
            (0.748, 0.532, 0.024),
            (0.755, 0.407, 0.018),
            (0.726, 0.309, 0.014),
            (0.735, 0.221, 0.009),
            (0.809, 0.151, 0.005),
        ]);
        self.limb(&[
            (0.793, 0.617, 0.028),
            (0.861, 0.536, 0.021),
            (0.875, 0.451, 0.016),
            (0.928, 0.41, 0.011),
            (0.958, 0.34, 0.006),
        ]);
        self.sprays(&[
            (0.755, 0.407, 0.66, 0.081, 3),
            (0.726, 0.309, -0.81, 0.089, 3),
            (0.735, 0.221, -0.23, 0.089, 3),
            (0.809, 0.151, 0.97, 0.094, 3),
            (0.809, 0.151, -0.23, 0.064, 2),
            (0.875, 0.451, -0.41, 0.084, 3),
            (0.928, 0.41, 0.32, 0.082, 3),
            (0.958, 0.34, 1.4, 0.061, 2),
            (0.861, 0.536, 1.72, 0.084, 3),
        ]);
        // Flared roots, a hollow in the crook, then the long overhanging arm.
        self.limb(&[
            (0.841, 0.899, 0.055),
            (0.77, 0.896, 0.023),
            (0.7, 0.928, 0.006),
        ]);
        self.limb(&[
            (0.82, 0.869, 0.046),
            (0.893, 0.892, 0.024),
            (0.951, 0.873, 0.006),
        ]);
        self.limb(&[
            (0.835, 0.895, 0.074),
            (0.793, 0.809, 0.048),
            (0.78, 0.751, 0.043),
            (0.804, 0.659, 0.039),
            (0.793, 0.617, 0.037),
            (0.748, 0.532, 0.033),
            (0.688, 0.481, 0.029),
            (0.67, 0.411, 0.026),
            (0.627, 0.346, 0.021),
            (0.548, 0.32, 0.017),
            (0.506, 0.273, 0.013),
            (0.415, 0.253, 0.009),
            (0.34, 0.19, 0.005),
        ]);
        self.limb(&[
            (0.688, 0.481, 0.019),
            (0.631, 0.423, 0.014),
            (0.546, 0.412, 0.012),
            (0.47, 0.447, 0.009),
            (0.398, 0.417, 0.005),
        ]);
        self.limb(&[
            (0.627, 0.346, 0.014),
            (0.61, 0.254, 0.011),
            (0.569, 0.215, 0.008),
            (0.554, 0.145, 0.005),
        ]);
        self.limb(&[
            (0.415, 0.253, 0.008),
            (0.416, 0.189, 0.006),
            (0.393, 0.134, 0.004),
        ]);
        self.limb(&[
            (0.804, 0.659, 0.018),
            (0.755, 0.637, 0.013),
            (0.712, 0.58, 0.01),
            (0.653, 0.565, 0.006),
        ]);
        self.sprays(&[
            (0.34, 0.19, -1.64, 0.079, 3),
            (0.34, 0.19, -0.57, 0.061, 3),
            (0.393, 0.134, -1.03, 0.069, 3),
            (0.393, 0.134, 0.76, 0.068, 3),
            (0.506, 0.273, -0.54, 0.072, 3),
            (0.554, 0.145, -0.93, 0.079, 3),
            (0.554, 0.145, 0.51, 0.073, 3),
            (0.61, 0.254, 0.12, 0.078, 3),
            (0.398, 0.417, -1.24, 0.063, 3),
            (0.398, 0.417, -2.37, 0.045, 2),
            (0.47, 0.447, -2.01, 0.054, 3),
            (0.546, 0.412, -1.09, 0.048, 2),
            (0.548, 0.32, -1.67, 0.049, 2),
            (0.653, 0.565, -1.71, 0.071, 3),
            (0.712, 0.58, -0.88, 0.044, 2),
        ]);
    }
}

fn sky(u: f32, v: f32, w: f32, h: f32) -> Color {
    let radius = (0.106 * h).min(0.136 * w);
    let x = (u - MOON) * w / radius;
    let y = (v - 0.346) * h / radius;
    let d = x.hypot(y);
    let mut col = mix(0x0c0e2a, 0x535283, smooth(0., HORIZON, v));
    col = mix(col, 0xd595ad, smooth(0.4, 0.73, v));
    col = mix(col, 0x96c8ff, 0.45 * (-0.16 * d * d).exp());
    col = mix(col, 0xffecdf, 0.42 * smooth(1.86, 0.95, d));
    let disc = mix(
        0xfff9df,
        0xffd9cc,
        0.37 + 0.26 * y + 0.19 * noise2(2. * x, 2. * y),
    );
    col = mix(col, disc, smooth(1. + 0.55 / radius, 1. - 0.55 / radius, d));
    let silk = noise2(4.2 * u, 22. * v) + 0.36 * noise2(11. * u, 49. * v);
    col = mix(
        col,
        0xe5c7df,
        0.24 * smooth(0.21, 1., silk) * smooth(0.12, 0.52, v),
    );
    // Overlapping promontories leave a channel directly beneath the moon.
    for (k, ink) in [0x6f5982, 0x403966, 0x211e48].into_iter().enumerate() {
        let z = k as f32;
        let flank = smooth(0.29 - 0.04 * z, -0.04, u) + smooth(0.22 + 0.14 * z, 0.67, u);
        let ridge = 0.586 + 0.06 * z - flank * (0.12 - 0.022 * z)
            + 0.038 * noise2(8. * u, z + 3.)
            + 0.011 * noise2(33. * u, z - 1.);
        if v >= ridge {
            col = mix(
                ink,
                0xd9b6d7,
                smooth(ridge, HORIZON + 0.02, v) * (0.67 - 0.24 * z),
            );
        }
    }
    col
}

fn lake(u: f32, v: f32, t: f32) -> Cell {
    let z = sat((v - HORIZON) / (1. - HORIZON));
    let band = 24. / (z + 0.31);
    let a = (u * 42. + band + t * 0.93).sin();
    let b = (u * 81. - band * 2.7 - t * 1.12).sin();
    let slope = 0.44 * a + 0.29 * b + 0.27 * (u * 156. + band * 4.2 - t * 1.36).sin();
    let dx = (u - MOON + 0.034 * slope) / (0.051 + 0.088 * z);
    let beam = (-dx * dx).exp();
    let deep = mix(0x514c7e, 0x11112c, z.sqrt());
    let mist = mix(deep, 0xaf91b7, 0.11 * slope + 0.13 * (1. - z));
    let silver = smooth(-0.05, 0.69, slope);
    let bg = mix(
        mist,
        0xffdfd6,
        beam * (0.16 + silver * 0.56) * (1. - 0.4 * z),
    );
    // The ripples hold their shape; the silver reflection runs along them.
    let thread = (83. * u - 4. * band).cos();
    if thread < -0.45 {
        return Cell::solid(bg);
    }
    Cell {
        ch: if thread > 0.74 { '~' } else { '-' },
        fg: mix(bg, 0xffedec, (0.09 + 0.76 * beam) * (0.13 + 0.87 * silver)),
        bg,
    }
}

fn landscape(c: &mut Canvas) {
    let (w, h) = (c.w as f32, c.h as f32 * 2.);
    let mut rng = Rng::new(4573521);
    for i in 0..c.w {
        let u = (i as f32 + 0.5) / w;
        let edge = 1.09 - 0.22 * smooth(0.22, 0.78, u) - 0.045 * smooth(0.7, 1., u)
            + 0.014 * noise2(14. * u, 3.)
            + 0.005 * noise2(43. * u, 1.);
        let pigment = |j: usize| {
            let v = (j as f32 + 0.5) / h;
            if v < HORIZON {
                sky(u, v, w, h)
            } else if v < edge {
                lake(u, v, 0.).bg
            } else {
                let moss = noise2(61. * u, 30. * v);
                mix(
                    0x090918,
                    0x5b264e,
                    0.56 * smooth(edge + 0.09, edge, v) + 0.22 * moss,
                )
            }
        };
        for j in 0..c.h {
            let v = (j as f32 * 2. + 0.5) / h;
            if v >= HORIZON && v + 1. / h < edge {
                // A null glyph marks open water in the print, never in the frame.
                c.cells[j * c.w + i] = Cell {
                    bg: lake(u, v, 0.).bg,
                    ..Cell::default()
                };
            } else {
                let top = pigment(j * 2);
                let bottom = pigment(j * 2 + 1);
                // Keep the sharp half-cell outlines of the moon and ridges,
                // but leave the smooth washes free for moving ink.
                if (top >> 16).abs_diff(bottom >> 16) > 26 {
                    c.block(i as i32, j as i32, top, bottom);
                } else {
                    c.bg(i as i32, j as i32, mix(top, bottom, 0.5));
                }
            }
        }
        let x = i as f32;
        if rng.unit() < 0.45 {
            let y = rng.range(0.02, 0.46);
            if ((u - MOON) * w).hypot((y - 0.346) * h) > 0.16 * h {
                c.dot(x, y * h, 0x9589b6);
            }
        }
        if edge < 1.02 {
            let y = edge * h;
            c.line(
                x,
                y,
                x + rng.range(-1.9, 0.6),
                y - rng.range(0., 0.038) * h,
                0x291936,
            );
            if rng.unit() < 0.61 {
                c.dot(x, y - rng.unit() * 1.6, c.p(rng.range(0.43, 0.87)));
            }
            for _ in 0..((1. - edge) * h * 0.47) as usize {
                let y = rng.range(edge, 1.) * h;
                let col = c.p(rng.range(0.29, 0.73));
                if rng.unit() < 0.75 {
                    c.dot(x, y, col);
                } else {
                    c.ink(i as i32, (y * 0.5) as i32, '`', col);
                }
            }
        }
    }
}

fn breeze(t: f32, y: f32) -> f32 {
    (0.56 * t + y * 0.041).sin() + 0.33 * (0.94 * t - y * 0.026).sin()
}

// Spread ink between adjacent glyph centres. Ease the transfer and lift the
// shared weights so even at a four-way crossing the petal keeps a bright core.
// Where the print already has a stroke, light it rather than punching a hole.
fn fleck(c: &mut Canvas, x: f32, y: f32, glyph: char, ink: Color, opacity: f32) {
    let x = x - 0.5;
    let y = (y - if glyph == ',' { 1.55 } else { 0.85 }) * 0.5;
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (smooth(0., 1., x - i), smooth(0., 1., y - j));
    for (row, wy) in [(j as i32, 1. - v), (j as i32 + 1, v)] {
        if row as usize >= c.h {
            continue;
        }
        for (col, wx) in [(i as i32, 1. - u), (i as i32 + 1, u)] {
            if col as usize >= c.w {
                continue;
            }
            let a = opacity * (1. - (1. - wx * wy).powi(2));
            if a < 0.003 {
                continue;
            }
            let cell = &mut c.cells[row as usize * c.w + col as usize];
            let backlight = smooth(148., 232., ((cell.bg >> 8) & 255) as f32);
            let tint = mix(ink, 0xc43169, backlight);
            if cell.ch == ' ' {
                cell.ch = glyph;
                cell.fg = cell.bg;
            }
            cell.fg = mix(cell.fg, tint, a);
            cell.bg = mix(cell.bg, tint, a * 0.17);
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            time: 0.,
            print: Vec::new(),
            tips: Vec::new(),
            petals: Vec::new(),
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        let mut c = Canvas::new(w, h, PALETTE);
        landscape(&mut c);
        let mut tree = Tree {
            c: &mut c,
            rng: Rng::new(321),
            buds: Vec::new(),
            scale: (h as f32 * 2.).min(w as f32 * 0.77),
        };
        tree.paint();
        let mut rng = Rng::new(649813);
        self.petals.clear();
        for _ in 0..(w * h / 91).clamp(7, 86) {
            let b = &tree.buds[(rng.unit() * tree.buds.len() as f32) as usize];
            let depth = rng.unit();
            self.petals.push(Petal {
                x: b.x,
                y: b.y,
                depth,
                offset: rng.unit(),
                period: rng.range(16., 23.) - depth * 4.,
                phase: rng.phase(),
                drift: rng.range(0.22, 0.59),
            });
        }
        tree.buds
            .retain(|b| b.light > 0.54 && b.y > 0. && rng.unit() < 0.52);
        self.tips = tree.buds;
        self.print = c.cells;
    }

    fn update(&mut self, dt: f32) {
        self.time += f64::from(dt);
    }

    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        let (w, h, t) = (c.w as f32, c.h as f32 * 2., self.time as f32);
        let first = (HORIZON * c.h as f32) as usize;
        let sky = first * c.w;
        c.cells[..sky].copy_from_slice(&self.print[..sky]);
        for j in first..c.h {
            let v = (j as f32 * 2. + 0.5) / h;
            for i in 0..c.w {
                let k = j * c.w + i;
                if self.print[k].ch == '\0' {
                    let u = (i as f32 + 0.5) / w;
                    c.cells[k] = lake(u, v + 0.5 / h, t);
                } else {
                    c.cells[k] = self.print[k];
                }
            }
        }
        // The trunk and branch junctions stay registered to the print. Only
        // the flexible ends bow in the wind, with a little lag along the arm.
        for b in &self.tips {
            let wind = breeze(t - 0.022 * b.x, b.y);
            let x = b.x - b.radius * (0.4 + 0.32 * wind);
            let y = b.y + b.radius * (0.63 + 0.19 * wind);
            c.glow(x, y, 1.5 + b.radius, 0xff7a9d, 0.14 + 0.06 * wind);
            fleck(c, x, y, '*', 0xffebda, b.light);
        }
        for p in &self.petals {
            let cycle = (t / p.period + p.offset).fract();
            let fall = (cycle / 0.86).min(1.);
            let age = fall * p.period * 0.86;
            // Integrate the shared breeze from detachment to contact. Both
            // endpoints stop advancing when the petal reaches the water.
            let start = t - cycle * p.period - 0.022 * p.x;
            let gust = breeze(start + age, p.y) - breeze(start, p.y);
            let spin = age * (1.24 + 0.47 * p.depth) + p.phase;
            let swing = smooth(0., 1.2, age) * (0.49 + 0.51 * p.depth);
            let drift = (w * p.drift).min(p.x * 0.89).min(h * 0.98);
            let x = p.x - drift * fall - h * 0.047 * gust + h * 0.025 * spin.sin() * swing;
            let y = lerp(p.y, h * (0.714 + 0.276 * p.depth), fall)
                + h * (0.012 * (spin * 1.63).cos() - 0.017 * gust) * swing * (1. - fall * fall);
            let fade = smooth(0., 0.028, cycle) * smooth(1., 0.89, cycle);
            let face = 0.5 + 0.5 * spin.cos();
            let ink = c.p(0.69 + p.depth * 0.14 + 0.17 * face);
            let alpha = fade * (0.69 + 0.31 * p.depth) * (0.78 + 0.22 * face);
            c.glow(x, y, 1.8 + 1.6 * p.depth, 0xff6598, alpha * 0.27);
            let glyph = if p.depth > 0.66 { '*' } else { ',' };
            fleck(c, x, y, glyph, ink, alpha);
            if fall == 1.
                && x >= 0.
                && x < w
                && self.print[(y as usize / 2) * c.w + x as usize].ch == '\0'
            {
                let wave = (cycle - 0.86) / 0.14;
                let radius = (0.009 + 0.056 * wave) * h;
                let light = smooth(0., 0.12, wave) * (1. - wave) * 0.74;
                for dx in [-radius, radius] {
                    fleck(c, x + dx, y + 0.23, '-', 0xffcbd9, light);
                }
            }
        }
    }
}
