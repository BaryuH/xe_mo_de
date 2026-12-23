use crate::*;

pub const NAME: &str = "Bể cá";
pub const PALETTE: [Color; 5] = [0x040f20, 0x061e33, 0x084660, 0x68ebd8, 0xffac59];

// The four original masks and swatches from the 1008 x 560 reef. Each byte
// describes a square scale, not a terminal cell (which is twice as high).
type Mask = &'static [&'static [u8]];
const TANG: Mask = &[
    b"         tt",
    b"       tmmmt",
    b"t     tmmmmmmt",
    b"tm   taaaWWaaaat",
    b"tmm tammaWWaaWOWa",
    b"tmmmmaammWWaaaWaaW",
    b"tmm taaamWWaaaaaa",
    b"tm   tWWWmmWWWWt",
    b"t      ttammt",
    b"         tt",
];
const CLOWN: Mask = &[
    b"      tttt",
    b"t   tamWWmmt",
    b"tm taaWmmWaWat",
    b"tmmamWWmmWaWOa",
    b"tm taWWmmWaaaaa",
    b"t   tmmWWmWWt",
    b"      tttt",
];
const MINNOW: Mask = &[
    b"     tmmt",
    b"t   tmaaaat",
    b"tmmtamWWWmOa",
    b"t  tmmaaaat",
    b"     tttt",
];
const DART: Mask = &[b"   ttt", b"t mmmmm", b"tmmWaWOa", b"t  ttt"];
const LAGOON: [Color; 4] = [0x2378bf, 0x16c8cc, 0x54f6dc, 0xd1ffec];
const SUN: [Color; 4] = [0xeb5059, 0xff883e, 0xffc85c, 0xfff1c0];
const ROSE: [Color; 4] = [0xa43f73, 0xeb6591, 0xff9e86, 0xffecbe];
const ICE: [Color; 4] = [0x225baf, 0x278beb, 0x65d3ff, 0xbbf7ff];
const IRIS: [Color; 4] = [0x4d4daa, 0x6173ef, 0xb595fe, 0xffd9ff];
const SCALES: [&[u8; 4]; 4] = [b"=<>/", b"o+%x", b"08#@", b"*#@8"];

struct Fish {
    x: f32,
    y: f32,
    size: f32,
    shape: Mask,
    tones: [Color; 4],
}
const fn fish(x: u16, y: u16, size: u8, shape: Mask, tones: [Color; 4]) -> Fish {
    Fish {
        x: x as f32,
        y: y as f32,
        size: size as f32,
        shape,
        tones,
    }
}

struct School {
    depth: f32,
    strip_center: f32,
    speed: f32,
    phase: f32,
    light: f32,
    members: &'static [Fish],
}

// Positions local to the same three strips as reef.hlsl. The gaps between
// formations are deliberate: the background should have places to rest.
const SCHOOLS: [School; 3] = [
    School {
        depth: 147.,
        strip_center: 80.,
        speed: -32.,
        phase: 1.7,
        light: 0.49,
        members: &[
            fish(161, 84, 6, DART, ICE),
            fish(227, 47, 5, DART, ICE),
            fish(242, 107, 5, DART, ICE),
            fish(294, 81, 4, DART, ICE),
            fish(325, 37, 4, DART, ICE),
            fish(329, 124, 4, DART, ICE),
            fish(382, 61, 4, DART, ICE),
            fish(419, 101, 4, DART, ICE),
            fish(456, 76, 3, DART, ICE),
            fish(543, 94, 3, DART, ICE),
            fish(790, 54, 4, DART, IRIS),
            fish(841, 82, 4, DART, IRIS),
            fish(859, 37, 3, DART, IRIS),
            fish(898, 61, 3, DART, IRIS),
        ],
    },
    School {
        depth: 268.,
        strip_center: 120.,
        speed: 59.,
        phase: 0.2,
        light: 0.95,
        members: &[
            fish(49, 80, 5, MINNOW, LAGOON),
            fish(138, 122, 6, MINNOW, ICE),
            fish(338, 147, 5, MINNOW, ICE),
            fish(374, 77, 6, MINNOW, LAGOON),
            fish(463, 193, 6, MINNOW, LAGOON),
            fish(476, 109, 7, MINNOW, ICE),
            fish(504, 43, 6, MINNOW, LAGOON),
            fish(594, 160, 8, MINNOW, LAGOON),
            fish(621, 72, 7, MINNOW, ICE),
            fish(791, 124, 10, TANG, LAGOON),
        ],
    },
    School {
        depth: 403.,
        strip_center: 92.,
        speed: -77.,
        phase: 4.4,
        light: 0.94,
        members: &[
            fish(842, 50, 4, DART, SUN),
            fish(814, 116, 6, DART, SUN),
            fish(755, 72, 5, DART, ROSE),
            fish(459, 48, 5, DART, SUN),
            fish(449, 133, 5, DART, ROSE),
            fish(393, 87, 5, CLOWN, SUN),
            fish(298, 119, 6, CLOWN, SUN),
            fish(271, 57, 6, CLOWN, ROSE),
            fish(134, 94, 8, CLOWN, SUN),
        ],
    },
];

impl Fish {
    fn draw(&self, c: &mut Canvas, x: f32, y: f32, scale_px: f32, school: &School, t: f32) {
        let dir = school.speed.signum();
        let size = self.size * scale_px;
        let half = self.shape.iter().map(|s| s.len()).max().unwrap() as f32 * 0.5;
        let radius = size * half;
        let phase = t * 3.5 + self.x * 0.046 + school.phase;
        let light = school.light * (0.95 + 0.05 * phase.cos());
        c.glow(x, y, radius * 1.32, self.tones[1], light * 0.16);

        // Project square scales onto the two halves of each character. Integrate
        // coverage, rather than snapping an entire moving sprite to one column.
        let rows = self.shape.len() as f32;
        let inv = size.recip();
        for col in (x - radius).floor().max(0.) as usize..((x + radius).ceil() as usize).min(c.w) {
            let u = (col as f32 + 0.5 - x) * dir * inv + half;
            let left = u - inv * 0.5;
            let right = u + inv * 0.5;
            let tail = smooth(half * 0.78, 0., u);
            let crest = y - rows * size * 0.5 + size * tail * (phase + 0.58 * u).sin();
            let first = (crest * 0.5).floor().max(0.) as usize;
            let last = (((crest + rows * size) * 0.5).ceil() as usize).min(c.h);
            for row in first..last {
                let top = (row as f32 * 2. - crest) * inv;
                let mut cover = [0.; 2];
                let mut total = 0.;
                let mut tint = 0;
                let mut best = 0.;
                let mut glyph = ' ';
                let mut eye = false;
                for j in top as usize..(((top + 2. * inv).ceil() as usize).min(self.shape.len())) {
                    let line = self.shape[j];
                    let dy = (j as f32 - top) * size;
                    let upper = sat(dy + size) - sat(dy);
                    let lower = sat(dy + size - 1.) - sat(dy - 1.);
                    for (i, &mark) in line
                        .iter()
                        .enumerate()
                        .take(right.ceil() as usize)
                        .skip(left as usize)
                    {
                        let tone = match mark {
                            b't' => 0,
                            b'm' => 1,
                            b'a' => 2,
                            b'W' => 3,
                            b'O' => {
                                // The scale may straddle four cells. Only the cell
                                // containing its center gets the pupil.
                                let pupil_x = x + dir * (i as f32 + 0.5 - half) * size;
                                let pupil_y = crest + (j as f32 + 0.5) * size;
                                eye = pupil_x.floor() as i32 == col as i32
                                    && (pupil_y * 0.5).floor() as i32 == row as i32;
                                2
                            }
                            _ => continue,
                        };
                        let dx = (right.min(i as f32 + 1.) - left.max(i as f32)) * size;
                        let area = dx * (upper + lower);
                        if area <= 0. {
                            continue;
                        }
                        cover[0] += dx * upper;
                        cover[1] += dx * lower;
                        total += area;
                        tint = mix(tint, self.tones[tone], area / total);
                        if area > best {
                            best = area;
                            let pattern = (i * 5 + j * 7 + i * j + self.x as usize) % 4;
                            glyph = SCALES[tone][pattern] as char;
                        }
                    }
                }
                if total < 0.015 {
                    continue;
                }
                let bg = c.cells[row * c.w + col].bg;
                let (cx, cy) = (col as i32, row as i32);
                let strength = light * (0.95 + 0.05 * (phase + u * 0.51).sin());
                if eye && size > 0.54 {
                    c.put(
                        cx,
                        cy,
                        '•',
                        scale(0xeeffff, strength),
                        mix(0x051325, tint, 0.14),
                    );
                } else if cover[0].min(cover[1]) < 0.23 || size < 0.37 {
                    let color = |a: f32| mix(bg, tint, a * strength * 0.78);
                    c.block(cx, cy, color(cover[0]), color(cover[1]));
                } else {
                    let value = strength * total * 0.5;
                    c.put(
                        cx,
                        cy,
                        glyph,
                        mix(bg, tint, value * 1.14),
                        mix(bg, tint, value * 0.51),
                    );
                }
            }
        }
    }
}

impl School {
    fn draw(&self, c: &mut Canvas, t: f32) {
        let unit = c.h as f32 / 280.;
        let w = c.w as f32;
        let repeat = 1008. * unit;
        for fish in self.members {
            let lead = fish.x + self.speed * t;
            let slide = 7. * (fish.y * 0.024 + self.phase + t * 0.9).sin();
            let pad = 10. * fish.size * unit;
            let mut x = (w * 0.5 + (lead - 504. - slide) * unit + pad).rem_euclid(repeat) - pad;
            while x < w + pad {
                let world = (x - w * 0.5) / unit + 504.;
                let wave = world * 0.007 + self.phase + t * 0.49;
                let sway = 15. * wave.sin() + 6. * (0.013 * world - t * 0.39 + self.phase).cos();
                let y =
                    self.depth + (fish.y - self.strip_center) / (1. + 0.057 * wave.cos()) + sway;
                fish.draw(c, x, y * unit, unit, self, t);
                x += repeat;
            }
        }
    }
}

struct Shelf {
    ledge: i32,
    floor: i32,
    stone: Color,
}

pub struct Scene {
    t: f32,
    shafts: Vec<f32>,
    shelf: Vec<Shelf>,
    motes: Vec<Particle>,
}

impl Scene {
    // Refract a one-dimensional strip, then project it obliquely through the
    // entire water column. Thin filaments travel across the broader beams.
    fn light(&mut self) {
        let t = self.t;
        for (i, ray) in self.shafts.iter_mut().enumerate() {
            let x = i as f32 + 1.7 * (0.087 * i as f32 + 0.49 * t).sin();
            let wide = 0.5 + 0.5 * (0.164 * x - 0.19 * t).cos();
            let fine = 0.5 + 0.5 * (0.63 * x + 0.43 * t + (0.31 * x - 0.34 * t).sin()).sin();
            *ray = wide * wide * (0.38 + 0.51 * fine * fine) + 0.11 * fine;
        }
    }

    fn water(&self, c: &mut Canvas) {
        let t = self.t;
        for j in 0..c.h {
            let d = (j as f32 + 0.5) / c.h as f32;
            let offset = c.h as f32 - j as f32 * 0.66;
            let tint = mix(PALETTE[1], PALETTE[2], (1. - d).powi(4) * 0.75);
            let deep = mix(tint, PALETTE[0], smooth(0.13, 1., d));
            let fade = 0.115 * (1. - d).powi(2);
            for i in 0..c.w {
                let ix = i + offset as usize;
                let ray = lerp(self.shafts[ix], self.shafts[ix + 1], offset.fract());
                let water = mix(deep, 0x62f7de, ray * fade);
                if d < 0.13 {
                    // Cross two families of wave crests at grazing incidence.
                    let x = i as f32;
                    let a = (x * 0.35 + 47. * d - t * 0.92).sin();
                    let b = (x * 0.19 - 69. * d + t * 0.75).sin();
                    let glint = sat(1. - 2.7 * (a + b * 0.8).abs()) * (1. - d / 0.13);
                    let crest = if glint < 0.09 {
                        ' '
                    } else if glint > 0.54 {
                        '~'
                    } else {
                        '-'
                    };
                    c.put(
                        i as i32,
                        j as i32,
                        crest,
                        mix(water, 0x71d8ea, glint * 0.79),
                        water,
                    );
                } else {
                    c.bg(i as i32, j as i32, water);
                }
            }
        }
        for p in &self.motes {
            let phase = p.phase + t * 0.61;
            let x = p.x + 1.35 * phase.cos();
            let y = (p.y - t * p.vy).rem_euclid(2. * c.h as f32);
            c.dot(
                x,
                y,
                mix(0x105474, 0x90fce2, p.z * (0.57 + 0.33 * phase.sin())),
            );
        }
    }

    fn bubbles(&self, c: &mut Canvas) {
        let streams = (c.w / 24).max(2);
        for n in 0..streams {
            let seed = n as f32 * 3.86;
            let base = (n as f32 + 0.46 + 0.17 * (seed + 2.).cos()) * c.w as f32 / streams as f32;
            let height = self.shelf[base as usize].floor.max(2) as f32;
            let count = (height / 12.).ceil() as usize;
            for k in 0..count {
                let phase = seed + k as f32 * 2.72;
                let age = ((k as f32 + 0.29 * phase.sin()) / count as f32
                    + self.t * (3.65 + 0.65 * seed.sin()) / height)
                    .rem_euclid(1.);
                let x = base
                    + (0.55 + 1.55 * age) * (phase + self.t * 1.9).sin()
                    + age * (self.t * 0.88 + seed).sin();
                let y = height * (1. - age);
                let color = mix(
                    0x277b95,
                    0xaefffa,
                    (0.26 + 0.18 * phase.cos()) * smooth(0., 0.12, age) * smooth(1., 0.84, age),
                );
                if k % 4 == 0 && height > 38. {
                    c.ellipse(x, y, 0.85, 0.93, color);
                    c.dot(x - 0.45, y - 0.6, mix(color, 0xffffff, 0.33));
                } else {
                    c.ink(
                        x as i32,
                        (y * 0.5) as i32,
                        if k % 3 == 0 { 'o' } else { '°' },
                        color,
                    );
                }
            }
        }
    }

    fn garden(&self, c: &mut Canvas) {
        let h = (c.h * 2) as i32;
        for (i, s) in self.shelf.iter().enumerate() {
            for y in s.ledge..s.floor {
                let tint = if y == s.ledge { 0x136477 } else { 0x093952 };
                c.half(
                    i as i32,
                    y,
                    mix(tint, 0x031e3b, (y - s.ledge) as f32 * 0.13),
                );
            }
        }
        // Tall eelgrass frames a lower, open channel through the centre.
        for (u, fraction, tint) in [
            (0.035, 0.34, 0x42d4ad),
            (0.27, 0.13, 0x18aeab),
            (0.69, 0.1, 0x28a0a9),
            (0.88, 0.23, 0x40dba7),
            (0.99, 0.38, 0x37b7bf),
        ] {
            let root = u * c.w as f32;
            let base = self.shelf[root as usize].floor as f32 + 1.;
            for j in -2..=2 {
                let seed = root + j as f32 * 1.77;
                let length = h as f32 * fraction * (0.79 + 0.21 * seed.sin());
                for k in 0..(length * 0.5).ceil() as usize {
                    let f = (k as f32 * 2.) / length;
                    let y = base - f * length;
                    let bend = (self.t * 1.19 + u * 8. - f * 2.4).sin() * f * length * 0.12;
                    let x = root
                        + bend
                        + j as f32 * (0.44 + f * length * 0.085)
                        + 0.69 * (seed + f * 6. + self.t).sin();
                    let col = mix(
                        0x064156,
                        tint,
                        (0.24 + 0.76 * f) * (0.8 + 0.18 * seed.cos()),
                    );
                    let glyph = ['Y', 'V', '/', '|', '\\'][(k + (j + 3) as usize) % 5];
                    c.put(
                        x.round() as i32,
                        (y * 0.5) as i32,
                        glyph,
                        col,
                        mix(PALETTE[0], col, 0.24),
                    );
                }
            }
        }
        for (u, size, tint) in [
            (0.052, 0.14, 0xff7f76),
            (0.134, 0.117, 0xe39cef),
            (0.244, 0.10, 0xffb861),
            (0.713, 0.105, 0xff8b91),
            (0.85, 0.13, 0xffaf6b),
            (0.962, 0.16, 0xec82b1),
        ] {
            let x = u * c.w as f32;
            let base = self.shelf[x as usize].floor as f32 + 0.5;
            let radius = (h as f32 * size).min(c.w as f32 * 0.15);
            let wave = (self.t * 0.83 + x).sin() * radius * 0.052;
            c.glow(x, base - radius * 0.55, radius, tint, 0.12);
            for branch in -2..=2 {
                let s = branch as f32 * 0.5;
                let n = (radius * (1. - 0.39 * s.abs()) * 0.5).ceil() as usize;
                for k in 1..=n {
                    let f = k as f32 / n as f32;
                    let xx = x + s * radius * 0.54 * smooth(0., 0.65, f) + wave * f;
                    let yy = (base * 0.5) as i32 - k as i32;
                    let color = mix(0x512749, tint, 0.28 + 0.59 * f);
                    let ch = if k == n {
                        '*'
                    } else {
                        ['Y', '+', '#'][(k + (branch + 2) as usize) % 3]
                    };
                    let tip = if k == n {
                        mix(color, 0xffdfab, 0.72)
                    } else {
                        color
                    };
                    c.put(xx.round() as i32, yy, ch, tip, mix(PALETTE[0], color, 0.31));
                }
            }
        }
        for (i, s) in self.shelf.iter().enumerate() {
            for y in s.floor..h {
                let color = if y == s.floor {
                    mix(s.stone, 0x46c5bb, 0.47)
                } else {
                    mix(
                        s.stone,
                        0x020d20,
                        smooth(s.floor as f32, h as f32, y as f32),
                    )
                };
                let glyph = ['+', '=', 'x', '*', '%', '#'][(i * 31 + y as usize * 17) % 6];
                c.put(i as i32, y / 2, glyph, color, mix(PALETTE[0], color, 0.28));
            }
            if i % 7 == 2 {
                c.ink(
                    i as i32,
                    s.floor / 2,
                    if i % 3 == 1 { '*' } else { '·' },
                    if i % 3 == 1 { 0xffb360 } else { 0x5ed7c6 },
                );
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            t: 0.,
            shafts: Vec::new(),
            shelf: Vec::new(),
            motes: Vec::new(),
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        let mut rng = Rng::new(0xdead_7123);
        let height = 2. * h as f32;
        self.shafts.resize(w + h + 1, 0.);
        self.light();
        self.shelf.clear();
        for i in 0..w {
            let x = i as f32;
            let edge = (2. * x / w as f32 - 1.).powi(2);
            let rock = noise2(x * 0.052, 8.);
            let ledge = height * (0.898 - 0.132 * edge + 0.047 * rock);
            let floor = height * (0.963 - 0.073 * edge + 0.021 * noise2(0.105 * x, 3.));
            self.shelf.push(Shelf {
                ledge: ledge as i32,
                floor: floor as i32,
                stone: mix(
                    0x10315a,
                    0x157876,
                    0.42 + 0.32 * rock + rng.range(-0.14, 0.14),
                ),
            });
        }
        self.motes.clear();
        for _ in 0..w * h / 72 {
            self.motes.push(Particle {
                x: rng.unit() * w as f32,
                y: rng.unit() * height,
                z: rng.unit(),
                vy: rng.range(0.27, 1.2),
                phase: rng.phase(),
                ..Particle::default()
            });
        }
    }

    fn update(&mut self, dt: f32) {
        self.t += dt;
        self.light();
    }

    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        self.water(c);
        self.bubbles(c);
        for school in &SCHOOLS {
            school.draw(c, self.t);
        }
        self.garden(c);
    }
}
