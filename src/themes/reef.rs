use crate::*;

pub const NAME: &str = "Bể cá";
pub const PALETTE: [Color; 5] = [0x030c1b, 0x052439, 0x075066, 0x68ebd8, 0xffac59];

// Fin, back, flank and pearl. Each shoal has its own pair of liveries.
const COLORS: [[Color; 4]; 6] = [
    [0x255589, 0x3088b5, 0x63cbd9, 0xa5e8ef],
    [0x464e97, 0x7368c8, 0xaca3fb, 0xe5c7ff],
    [0x1565ad, 0x0ab7c2, 0x55fada, 0xd5fff0],
    [0x3644bb, 0x427ef0, 0x70cbff, 0xffef99],
    [0xd7423d, 0xff7b29, 0xffc443, 0xfff5d5],
    [0xb52961, 0xf55583, 0xff9982, 0xffeed5],
];

// A terminal cell is twice as tall as a scale in the original reef atlas.
// Compress the silhouettes vertically, retaining the cheek, bars and forked tail.
const SPRITES: [&[&[u8]]; 5] = [
    &[b"><o>"],
    &[b"><(wo>"],
    &[b"t  tmmt", b"tmmmawwoa", b"t  tmat"],
    &[
        b"t    tmmmt",
        b"tm tmawmawat",
        b"tmmmawwmawwoa",
        b"tm tmwwmwaat",
        b"t    tmmmt",
    ],
    &[
        b"        tt",
        b"      tmmmmt",
        b"t   tmaawwaaaat",
        b"tmmmmaamwwaawwowa",
        b"t   tmaawwaaaat",
        b"      twwmmwt",
        b"         tt",
    ],
];
const SCALES: [&[u8; 4]; 4] = [b"=<>/", b"o+%x", b"08#@", b"*#@8"];

#[derive(Clone, Copy)]
struct Fish {
    // Positions and velocities in a frame translating with the school.
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    station: f32,
    wing: f32,
    phase: f32,
    size: usize,
    color: usize,
}

impl Fish {
    fn width(&self) -> i32 {
        let shape = SPRITES[self.size];
        shape[shape.len() / 2].len() as i32
    }
    fn height(&self) -> i32 {
        SPRITES[self.size].len() as i32
    }

    fn draw(&self, c: &mut Canvas, x: f32, y: f32, dir: i32, t: f32) {
        let x = x.round() as i32;
        if x < -self.width() / 2 || x >= c.w as i32 + self.width() / 2 {
            return;
        }
        let row = (y * 0.5).floor() as i32;
        let col = |i| x + dir * (i - self.width() / 2);
        let tones = COLORS[self.color];
        let phase = t * (5.7 - self.size as f32 * 0.5) + self.phase;
        let (beat, flash) = phase.sin_cos();
        let body = SPRITES[self.size];
        let energy = if self.size == 0 {
            0.62
        } else if self.size == 1 {
            0.77
        } else {
            0.96
        };
        c.glow(
            x as f32,
            y,
            self.width() as f32 * 0.66,
            tones[1],
            0.095 * energy,
        );
        for (j, line) in body.iter().enumerate() {
            for (i, &mark) in line.iter().enumerate() {
                if mark == b' ' {
                    continue;
                }
                let tail = i < 3 && self.size >= 2;
                let u = col(i as i32);
                let v = row + j as i32 - self.height() / 2;
                let (glyph, tint) = match mark {
                    b'o' => {
                        if self.size >= 2 {
                            c.put(u, v, 'o', 0xeaffff, 0x051325)
                        } else {
                            c.ink(u, v, 'o', scale(tones[3], energy))
                        };
                        continue;
                    }
                    b'>' | b'<' | b'(' => {
                        let ch = match (mark, dir > 0) {
                            (b'(', true) => '(',
                            (b'(', false) => ')',
                            (b'>', true) | (b'<', false) => '>',
                            _ => '<',
                        };
                        c.ink(u, v, ch, scale(tones[2], energy));
                        continue;
                    }
                    tone => {
                        let k = match tone {
                            b't' => 0,
                            b'm' => 1,
                            b'a' => 2,
                            _ => 3,
                        };
                        // Anchor every scale to the fish, never to the pixel or frame.
                        let index = (i * 5 + j * 7 + i * j + (self.phase * 11.) as usize) % 4;
                        let glyph = if tail && i == 0 {
                            if beat > 0.35 {
                                '/'
                            } else if beat < -0.35 {
                                '\\'
                            } else {
                                '='
                            }
                        } else {
                            SCALES[k][index] as char
                        };
                        let shimmer = if tail {
                            0.80 + 0.19 * beat
                        } else {
                            0.92 + 0.06 * flash + 0.02 * index as f32
                        };
                        (glyph, scale(tones[k], energy * shimmer))
                    }
                };
                if self.size <= 1 {
                    c.ink(u, v, glyph, tint)
                } else {
                    c.put(
                        u,
                        v,
                        glyph,
                        tint,
                        mix(PALETTE[0], tint, if tail { 0.19 } else { 0.26 }),
                    );
                }
            }
        }
    }
}

struct School {
    fish: Vec<Fish>,
    dir: i32,
    center: f32,
    radius: f32,
    speed: f32,
    distance: f32,
    circuit: f32,
    margin: f32,
}

impl School {
    fn new(w: f32, center: f32, radius: f32, plane: usize, rng: &mut Rng) -> Self {
        let far = plane == 0;
        let leader = if far || w < 22. || radius < 3. {
            1
        } else if radius < 6. || w < 54. {
            2
        } else if radius < 7. || w < 84. || plane == 2 {
            3
        } else {
            4
        };
        // The hidden length is just wider than the largest fish, so even a
        // leader followed closely by a wing can cross the seam independently.
        let margin = [3., 4., 6., 8., 10.][leader];
        let circuit = w + 2. * margin;
        let pods = (circuit / if far { 68. } else { 92. }).round().max(1.) as usize;
        let length = circuit / pods as f32;
        let pitch = [7., 10., 14., 16., 17.][leader];
        let columns = ((length / pitch - 0.55).round() as usize).max(2);
        let gap = length / (columns as f32 + 0.65);
        let mut fish = Vec::new();
        for pod in 0..pods {
            for rank in 0..columns {
                let pair = rank > 0
                    && radius > 3.
                    && (rank < 3 || (rank + plane) % 4 == 1)
                    && rank + 1 < columns;
                for side in 0..=pair as usize {
                    let station = -(rank as f32) * gap - side as f32 * gap * rng.range(0.08, 0.45)
                        + rng.range(-0.14, 0.14) * gap;
                    let wing = if pair {
                        (side as f32 * 2. - 1.) * rng.range(0.38, 0.71)
                    } else if rank == 0 {
                        0.
                    } else {
                        rng.range(-0.4, 0.4)
                    };
                    let size = if rank == 0 {
                        leader
                    } else if far || leader == 1 {
                        0
                    } else if rank == 1 && side == 0 {
                        (leader - 1).max(2)
                    } else if leader >= 3 && (rank == 2 || (rank + side) % 3 == 1) {
                        2
                    } else {
                        1
                    };
                    let phase = rng.phase();
                    let x = station + pod as f32 * length;
                    fish.push(Fish {
                        station: x,
                        wing,
                        phase,
                        x,
                        y: radius * (wing + 0.13 * phase.sin()),
                        vx: 0.,
                        vy: 0.,
                        size,
                        color: plane * 2 + ((side + rank + pod) % 2),
                    });
                }
            }
        }
        Self {
            fish,
            dir: if plane == 1 { 1 } else { -1 },
            center,
            radius,
            speed: [0.033, 0.059, 0.077][plane] * w.clamp(32., 112.),
            distance: margin + [0.19, 0.72, 0.79][plane] * w / pods as f32,
            circuit,
            margin,
        }
    }

    fn advance(&mut self, dt: f32, t: f32) {
        self.distance = (self.distance + dt * self.speed).rem_euclid(self.circuit);
        for i in 0..self.fish.len() {
            let mut f = self.fish[i];
            // A turn propagates backwards from the lead swimmer. Stations
            // are soft springs, not paths: the local current can shear them.
            let turn = t * 0.73 + self.center * 0.38 + f.station * 0.057;
            let home = f.station + 1.45 * turn.cos() + 0.81 * (t * 1.22 + f.phase).sin();
            let depth =
                self.radius * (f.wing + 0.26 * turn.sin() + 0.14 * (t * 1.51 + f.phase).sin());
            let mut ax = 2.1 * (home - f.x) - 2.35 * f.vx;
            let mut ay = 3.2 * (depth - f.y) - 2.7 * f.vy;
            for (j, other) in self.fish.iter().enumerate() {
                if i == j {
                    continue;
                }
                let dx = other.x - f.x;
                if dx.abs() > 23. {
                    continue;
                }
                let dy = other.y - f.y;
                let u = dx / (0.5 * (other.width() + f.width()) as f32 + 3.);
                let v = dy / ((other.height() + f.height()) as f32 + 2.);
                let repel = 8. * sat(1. - u * u - v * v);
                ax -= dx * repel;
                ay -= dy * repel;
                // Follow the heading and centroid ahead, never tug the
                // leader backwards. Separation still acts in both directions.
                if dx > 0. && f.wing != 0. {
                    let weight = 1. - dx / 23.;
                    ax += weight * (0.08 * dx + 0.79 * (other.vx - f.vx));
                    ay += weight * (0.19 * dy + 0.79 * (other.vy - f.vy));
                }
            }
            f.vx += ax * dt;
            f.vy += ay * dt;
            f.x += f.vx * dt;
            f.y += f.vy * dt;
            self.fish[i] = f;
        }
    }

    fn draw(&self, c: &mut Canvas, t: f32) {
        for f in &self.fish {
            let along = (f.x + self.distance).rem_euclid(self.circuit) - self.margin;
            let x = if self.dir > 0 {
                along
            } else {
                c.w as f32 - 1. - along
            };
            f.draw(c, x, self.center + f.y, self.dir, t);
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
    schools: Vec<School>,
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
            let fade = 0.19 * (1. - d).powi(2);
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
            let count = (height / 8.).ceil() as usize;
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
                    (0.6 + 0.33 * phase.cos()) * smooth(0., 0.12, age) * smooth(1., 0.84, age),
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
            (0.12, 0.21, 0xff776c),
            (0.32, 0.096, 0xf3ac58),
            (0.74, 0.17, 0xed76b4),
            (0.94, 0.18, 0xff9956),
        ] {
            let x = u * c.w as f32;
            let base = self.shelf[x as usize].floor as f32 + 0.5;
            let radius = (h as f32 * size).min(c.w as f32 * 0.15);
            let wave = (self.t * 0.83 + x).sin() * radius * 0.052;
            c.glow(x, base - radius * 0.55, radius, tint, 0.12);
            for branch in -2..=2 {
                let s = branch as f32 * 0.5;
                let n = (radius * (1. - 0.34 * s.abs()) * 1.6).ceil() as usize;
                let mut px = x;
                let mut py = base;
                for k in 1..=n {
                    let f = k as f32 / n as f32;
                    let xx = x
                        + s * radius * 0.66 * (f * (2. - f))
                        + wave * f
                        + 0.37 * (k as f32 + s * 4.).sin();
                    let yy = base - k as f32 * 0.62;
                    let color = mix(0x6a355e, tint, 0.24 + 0.76 * f);
                    c.line(px, py, xx, yy, color);
                    if k % 4 == 2 && k < n {
                        let side = if k % 8 == 2 { 1. } else { -1. };
                        c.line(xx, yy, xx + side, yy - 0.7, color);
                        c.line(
                            xx + side,
                            yy - 0.7,
                            xx + side,
                            yy - 1.49,
                            mix(color, tint, 0.57),
                        );
                    }
                    px = xx;
                    py = yy;
                }
                c.ink(
                    px as i32,
                    ((py - 0.36) * 0.5) as i32,
                    '*',
                    mix(tint, 0xffefba, 0.65),
                );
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
            schools: Vec::new(),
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
        self.schools.clear();
        let deep = h >= 21 && w >= 48;
        let mut add = |plane, center, radius| {
            self.schools.push(School::new(
                w as f32,
                center * height,
                radius * height,
                plane,
                &mut rng,
            ))
        };
        if deep {
            add(0, 0.194, 0.092);
            add(1, 0.426, 0.147);
            add(2, 0.685, 0.128);
        } else {
            add(1, 0.285, 0.153);
            add(2, 0.614, 0.157);
        }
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
        for _ in 0..w * h / 35 {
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
        let steps = (dt * 15.).ceil().max(1.) as usize;
        let step = dt / steps as f32;
        for _ in 0..steps {
            self.t += step;
            for school in &mut self.schools {
                school.advance(step, self.t);
            }
        }
        self.light();
    }

    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        self.water(c);
        self.bubbles(c);
        self.garden(c);
        for school in &self.schools {
            school.draw(c, self.t);
        }
    }
}
