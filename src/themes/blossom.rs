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
    time: f32,
    print: Vec<Cell>,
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
                if shape < 0.21 {
                    self.c.half(x.floor() as i32, y.floor() as i32, col);
                } else if shape < 0.6 {
                    self.c.dot(x, y, col);
                    self.c.dot(x + 0.44, y - 0.42, col);
                } else {
                    let ch = match shape {
                        s if s < 0.69 => '`',
                        s if s < 0.81 => '*',
                        s if s < 0.9 => '+',
                        s if s < 0.94 => 'o',
                        _ => ':',
                    };
                    self.c
                        .ink(x.floor() as i32, (y * 0.5).floor() as i32, ch, col);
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

fn lake(u: f32, v: f32, t: f32) -> Color {
    let z = sat((v - HORIZON) / (1. - HORIZON));
    let band = 24. / (z + 0.31);
    let a = (u * 42. + band + t * 1.27).sin();
    let b = (u * 81. - band * 2.7 - t * 1.83).sin();
    let slope = 0.44 * a + 0.29 * b + 0.27 * (u * 156. + band * 4.2 - t * 2.1).sin();
    let dx = (u - MOON + 0.034 * slope) / (0.051 + 0.088 * z);
    let beam = (-dx * dx).exp();
    let deep = mix(0x514c7e, 0x11112c, z.sqrt());
    let mist = mix(deep, 0xaf91b7, 0.11 * slope + 0.13 * (1. - z));
    let silver = smooth(0.05, 0.57, slope) * 0.78 + 0.2;
    mix(mist, 0xffe4d7, beam * silver * (1. - 0.36 * z))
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
                lake(u, v, 0.)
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
                // Leave open water uninked. The trunk and reeds can still
                // pick up its colour as a background where they cross it.
                c.cells[j * c.w + i] = Cell {
                    bg: lake(u, v, 0.),
                    ..Cell::default()
                };
            } else {
                c.block(i as i32, j as i32, pigment(j * 2), pigment(j * 2 + 1));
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

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            time: 0.,
            print: Vec::new(),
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
        for _ in 0..(w * h / 69).max(5) {
            let b = &tree.buds[(rng.unit() * tree.buds.len() as f32) as usize];
            let depth = rng.unit();
            self.petals.push(Petal {
                x: b.x,
                y: b.y,
                depth,
                offset: rng.unit(),
                period: rng.range(13., 18.) - depth * 6.,
                phase: rng.phase(),
                drift: rng.range(0.28, 0.84),
            });
        }
        self.print = c.cells;
    }

    fn update(&mut self, dt: f32) {
        self.time += dt;
    }

    fn render(&self, c: &mut Canvas) {
        let (w, h, t) = (c.w as f32, c.h as f32 * 2., self.time);
        let first = (HORIZON * c.h as f32) as usize;
        let sky = first * c.w;
        c.cells[..sky].copy_from_slice(&self.print[..sky]);
        for j in first..c.h {
            let v = (j as f32 * 2. + 0.5) / h;
            for i in 0..c.w {
                let k = j * c.w + i;
                if self.print[k].ch == '\0' {
                    let u = (i as f32 + 0.5) / w;
                    c.block(i as i32, j as i32, lake(u, v, t), lake(u, v + 1. / h, t));
                } else {
                    c.cells[k] = self.print[k];
                }
            }
        }
        for p in &self.petals {
            let cycle = (t / p.period + p.offset).fract();
            let fall = (cycle / 0.87).min(1.);
            let age = fall * p.period * 0.87;
            // Integrate a shared gust between detachment and contact. Holding
            // both limits still after impact anchors each ripple on the lake.
            let start = t - cycle * p.period;
            let wind = |s: f32| (0.69 * s + p.y * 0.032).sin() + 0.37 * (1.32 * s).sin();
            let gust = wind(start + age) - wind(start);
            let spin = age * (2.1 + p.depth) + p.phase;
            let swing = smooth(0., 0.7, age) * (0.46 + 0.64 * p.depth);
            let x = p.x - w * (p.drift * fall + 0.046 * gust) + h * 0.031 * spin.sin() * swing;
            if x < 0. || x >= w {
                continue;
            }
            let y = lerp(p.y, h * (0.714 + 0.276 * p.depth), fall)
                + h * (0.016 * (spin * 1.6).cos() - 0.023 * gust) * swing * (1. - fall * fall);
            if fall >= 1. {
                let fade = (cycle - 0.87) / 0.13;
                if self.print[(y as usize / 2) * c.w + x as usize].ch == '\0' {
                    let r = (0.006 + 0.043 * fade) * h;
                    let col = mix(0xffbeda, 0x584466, fade);
                    c.line(x - r, y, x - 0.5 * r, y + 0.36, col);
                    c.line(x + 0.5 * r, y + 0.36, x + r, y, col);
                }
                continue;
            }
            let turn = spin.cos();
            let col = c.p(0.65 + p.depth * 0.24 + 0.12 * turn);
            if p.depth < 0.34 {
                c.dot(x, y, col);
            } else {
                if p.depth > 0.71 {
                    c.glow(x, y, 0.036 * h, 0xff67a8, 0.29);
                }
                let glyph = match turn {
                    a if a > 0.82 => '*',
                    a if a > 0. => '`',
                    a if a > -0.68 => '\'',
                    _ => ',',
                };
                c.ink(x as i32, (y * 0.5).floor() as i32, glyph, col);
            }
        }
    }
}
