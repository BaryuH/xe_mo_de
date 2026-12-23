use std::f32::consts::TAU;

pub fn sat(t: f32) -> f32 {
    t.clamp(0., 1.)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let s = sat((t - a) / (b - a));
    s * s * (3. - 2. * s)
}

// Integer lattice hash and compact simplex kernels. Noise returns roughly -1..1.
fn hash(x: i32, y: i32, z: i32) -> usize {
    let mut n = (x as u32).wrapping_mul(0x8da6b343)
        ^ (y as u32).wrapping_mul(0xd8163841)
        ^ (z as u32).wrapping_mul(0xcb1ab31f);
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    (n ^ (n >> 16)) as usize
}
pub fn noise2(x: f32, y: f32) -> f32 {
    const F: f32 = 0.3660254;
    const G: f32 = 0.21132487;
    let s = (x + y) * F;
    let i = (x + s).floor() as i32;
    let j = (y + s).floor() as i32;
    let t = (i + j) as f32 * G;
    let x = x - i as f32 + t;
    let y = y - j as f32 + t;
    let corner = |a: i32, b: i32| {
        let q = (a + b) as f32 * G;
        let dx = x - a as f32 + q;
        let dy = y - b as f32 + q;
        let k = (0.5 - dx * dx - dy * dy).max(0.);
        let h = hash(i + a, j + b, 0) & 7;
        let u = if h & 1 == 0 { dx } else { -dx };
        let v = if h & 2 == 0 { dy } else { -dy };
        let d = if h < 4 {
            (u + v) * std::f32::consts::FRAC_1_SQRT_2
        } else if h & 1 == 0 {
            v
        } else {
            if h & 2 == 0 { dx } else { -dx }
        };
        k.powi(4) * d
    };
    99. * (corner(0, 0) + corner((x > y) as i32, (x <= y) as i32) + corner(1, 1))
}
pub fn noise3(x: f32, y: f32, z: f32) -> f32 {
    const GRAD: [[f32; 3]; 12] = [
        [1., 1., 0.],
        [-1., 1., 0.],
        [1., -1., 0.],
        [-1., -1., 0.],
        [1., 0., 1.],
        [-1., 0., 1.],
        [1., 0., -1.],
        [-1., 0., -1.],
        [0., 1., 1.],
        [0., -1., 1.],
        [0., 1., -1.],
        [0., -1., -1.],
    ];
    let s = (x + y + z) / 3.;
    let i = (x + s).floor() as i32;
    let j = (y + s).floor() as i32;
    let k = (z + s).floor() as i32;
    let t = (i + j + k) as f32 / 6.;
    let x = x - i as f32 + t;
    let y = y - j as f32 + t;
    let z = z - k as f32 + t;
    let rx = (x >= y) as i32 + (x >= z) as i32;
    let ry = (y > x) as i32 + (y >= z) as i32;
    let rz = 3 - rx - ry;
    let corner = |a: i32, b: i32, c: i32| {
        let q = (a + b + c) as f32 / 6.;
        let dx = x - a as f32 + q;
        let dy = y - b as f32 + q;
        let dz = z - c as f32 + q;
        let f = 0.6 - dx * dx - dy * dy - dz * dz;
        if f <= 0. {
            return 0.;
        }
        let g = GRAD[hash(i + a, j + b, k + c) % 12];
        f.powi(4) * (dx * g[0] + dy * g[1] + dz * g[2])
    };
    32. * (corner(0, 0, 0)
        + corner(rx / 2, ry / 2, rz / 2)
        + corner(rx.min(1), ry.min(1), rz.min(1))
        + corner(1, 1, 1))
}

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    pub fn unit(&mut self) -> f32 {
        let mut s = self.0;
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        self.0 = s;
        (s >> 40) as f32 / 16777216.
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        lerp(a, b, self.unit())
    }
    pub fn phase(&mut self) -> f32 {
        self.unit() * TAU
    }
}

#[derive(Clone, Copy, Default)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub phase: f32,
}
pub struct Pool {
    pub items: Vec<Particle>,
    capacity: usize,
}
impl Pool {
    pub fn new(capacity: usize) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
            capacity,
        }
    }
    pub fn spawn(&mut self, p: Particle) {
        if self.items.len() < self.capacity {
            self.items.push(p)
        }
    }
    pub fn advance(&mut self, dt: f32, mut force: impl FnMut(&mut Particle, f32)) {
        self.items.retain_mut(|p| {
            force(p, dt);
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
            p.life > 0.
        })
    }
}

/// Contour one iso-value on a row-major scalar field. An asymptotic decider
/// keeps the two branches of a saddle paired as the field evolves.
pub fn marching_squares(
    field: &[f32],
    nx: usize,
    level: f32,
    mut segment: impl FnMut(f32, f32, f32, f32),
) {
    if nx < 2 {
        return;
    }
    let ny = field.len() / nx;
    for y in 0..ny.saturating_sub(1) {
        for x in 0..nx - 1 {
            let i = y * nx + x;
            let v = [
                field[i] - level,
                field[i + 1] - level,
                field[i + nx + 1] - level,
                field[i + nx] - level,
            ];
            // Almost all squares are on the same side of a particular isoline.
            let sign = v[0] >= 0.;
            if (v[1] >= 0.) == sign && (v[2] >= 0.) == sign && (v[3] >= 0.) == sign {
                continue;
            }
            let mut cuts = [(0., 0.); 4];
            let mut n = 0;
            for edge in 0..4 {
                let a = v[edge];
                let b = v[(edge + 1) & 3];
                if (a >= 0.) == (b >= 0.) {
                    continue;
                }
                let t = a / (a - b);
                let (u, w) = match edge {
                    0 => (t, 0.),
                    1 => (1., t),
                    2 => (1. - t, 1.),
                    _ => (0., 1. - t),
                };
                cuts[n] = (x as f32 + u, y as f32 + w);
                n += 1;
            }
            if n == 4 && v[0] * v[2] < v[1] * v[3] {
                cuts.rotate_left(1)
            }
            for pair in cuts[..n].chunks_exact(2) {
                segment(pair[0].0, pair[0].1, pair[1].0, pair[1].1)
            }
        }
    }
}
