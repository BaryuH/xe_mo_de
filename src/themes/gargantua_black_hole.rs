use crate::*;

pub const NAME: &str = "Hố đen vũ trụ (Gargantua)";
pub const PALETTE: [Color; 5] = [0x000000, 0x3D1308, 0xC84B31, 0xF2A65A, 0xFFF8E7];

const INNER: f32 = 1.13;
const OUTER: f32 = 4.05;
const TILT: f32 = 0.213;

// A subpixel looks at one point in the disk, whether it arrives directly
// or around either side of the shadow. Cache the geometry, not the light.
#[derive(Clone, Copy, Default)]
struct Ray {
    arm: f32,
    strand: f32,
    knot: f32,
    outer: f32,
    gain: f32,
    rim: f32,
}

impl Ray {
    fn plasma(&mut self, r: f32, angle: f32, transmission: f32, winding: f32) {
        let log_r = r.ln();
        let eddy = (angle * 2. + 4.3 * log_r).sin();
        let twist = winding * log_r + 0.71 * eddy;
        self.arm = 3. * angle - twist;
        self.strand = 5. * angle - 1.84 * twist + 1.5 + 0.57 * (angle - log_r).cos();
        self.knot = 2. * angle - 3.7 * log_r + 0.84 * eddy;
        self.outer = smooth(1.28, 2.91, r);
        let doppler = 1. + 0.46 * angle.cos() / r.sqrt();
        let heat = (1.23 - 0.16 * r) * (1. - smooth(2.62, OUTER, r));
        self.gain = transmission * doppler * heat;
    }

    fn light(&self, rotation: &Rotation) -> f32 {
        if self.gain == 0. {
            return self.rim;
        }
        // Two overlapping spiral patterns rotate at different rates. Blending
        // radiance, not angles, avoids both phase jumps and unlimited shear.
        let stream = |p: &[f32; 3]| {
            let arm = 0.5 + 0.5 * (self.arm - p[0]).cos();
            let thread = 0.5 + 0.5 * (self.strand - p[1]).cos();
            let knot = 0.5 + 0.5 * (self.knot - p[2]).cos();
            let flame = arm.powi(4) * (0.48 + 0.59 * knot.powi(4));
            flame + 0.29 * thread.powi(6) + 0.21 * knot.powi(7) * thread
        };
        let mut flux = 0.19;
        if self.outer < 1. {
            flux += (1. - self.outer) * stream(&rotation.inner);
        }
        if self.outer > 0. {
            flux += self.outer * stream(&rotation.outer);
        }
        self.rim.max(self.gain * flux)
    }
}

struct Rotation {
    inner: [f32; 3],
    outer: [f32; 3],
}

impl Rotation {
    fn at(t: f64) -> Self {
        let phase = |rate: f64| (t * rate % std::f64::consts::TAU) as f32;
        Self {
            inner: [phase(2.16), phase(4.03), phase(1.22)],
            outer: [phase(0.78), phase(1.52), phase(0.43)],
        }
    }
}

// Invert y = sin(theta) * (tilt * r + lens lift), x = r * cos(theta).
// At fixed x the projected height increases monotonically with radius.
// Solving it once on resize avoids holes where the far image stretches.
fn far_radius(x: f32, y: f32, tilt: f32, lift: f32) -> Option<f32> {
    let height_sq = |r: f32| (1. - (x / r).powi(2)) * (tilt * r + lift).powi(2);
    let mut lo = INNER.max(x.abs());
    let mut hi = OUTER;
    let target = y * y;
    if lo >= hi || target < height_sq(lo) || target > height_sq(hi) {
        return None;
    }
    for _ in 0..12 {
        let mid = (lo + hi) * 0.5;
        if height_sq(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some((lo + hi) * 0.5)
}

struct Projection {
    radius: f32,
    winding: f32,
}

impl Projection {
    fn trace(&self, x: f32, y: f32) -> Ray {
        let mut ray = Ray::default();
        // The near side passes *in front* of the shadow. Undo the camera's
        // perspective divide, then the inclination of the orbital plane.
        if y >= 0. {
            let z = y / TILT;
            let r = (x * x + z * z).sqrt() / (1. + z * (1. - TILT * TILT).sqrt() / 34.);
            if (INNER..OUTER).contains(&r) {
                ray.plasma(r, z.atan2(x), 1., self.winding);
                return ray;
            }
        }
        let d = (x * x + y * y).sqrt();
        let edge = (d - 1.).abs() * self.radius;
        if edge < 0.45 {
            ray.rim = (0.78 + 0.14 * x - 0.07 * y) * (1. - smooth(0.19, 0.45, edge));
        }
        if d < 1. {
            return ray;
        }
        if y < 0. {
            // Primary image: a tall crown over the core which flattens
            // into the wings of the disk on either side.
            let lift = 0.874 / (1. + (x / 1.17).powi(4));
            if let Some(r) = far_radius(x, y, TILT, lift) {
                ray.plasma(r, -(x / r).acos(), 0.95, self.winding);
            }
        } else if x.abs() < 1.45 {
            // The second, parity-reversed image is squeezed against the
            // lower limb. It samples the very same knots as the crown.
            let lift = 0.968 / (1. + (x / 1.32).powi(4));
            if let Some(r) = far_radius(x, y, 0.089, lift) {
                let transmission = 0.79 * (1. - smooth(0.74, 1.45, x.abs()));
                ray.plasma(r, -(-x / r).acos(), transmission, self.winding);
            }
        }
        ray
    }

    fn glow(x: f32, y: f32) -> f32 {
        let d = (x * x + y * y).sqrt();
        let beam = 1. + 0.30 * x.clamp(-1., 1.);
        let crown = if y < 0. { 1.21 } else { 1.09 };
        let ring = 0.29 * smooth(0.972, 1.045, d) * (1. - smooth(1.34, 2.3, d))
            / (1. + ((d - crown) / 0.235).powi(2));
        let front = smooth(0.07, 0.33, y) * (1. - smooth(0.78, 1.04, y));
        let wing = 0.205
            * lerp(front, 1., smooth(0.94, 1.08, d))
            * (1. - smooth(1.44, OUTER, x.abs()))
            * (1. - smooth(0.46, 1.18, y.abs()))
            / (1. + ((y - 0.08) / 0.52).powi(2));
        beam * (ring.max(wing) + 0.32 * ring.min(wing))
    }
}

struct Tile {
    index: usize,
    glow: f32,
    dots: [Ray; 8],
}

pub struct Scene {
    time: f64,
    tiles: Vec<Tile>,
    stars: Vec<(usize, Cell)>,
}

impl Scene {
    fn project(&mut self, w: usize, h: usize) {
        self.tiles.clear();
        self.stars.clear();
        if w == 0 || h == 0 {
            return;
        }
        let cx = w as f32 * 0.5;
        let cy = h as f32 * 1.065;
        let radius = (0.133 * w as f32).min(0.482 * h as f32);
        let projection = Projection {
            radius,
            winding: lerp(11.5, 18.7, smooth(4., 15., radius)),
        };
        let mut rng = Rng::new(0x258bcdef);
        let (s, c) = 0.102_f32.sin_cos();
        for index in 0..w * h {
            let dx = (index % w) as f32 + 0.5 - cx;
            let dy = (index / w) as f32 * 2. + 1. - cy;
            let x = (dx * c - dy * s) / radius;
            let y = (dy * c + dx * s) / radius;
            let glow = Projection::glow(x, y);
            let margin = 1. / radius;
            if x.abs() < OUTER + margin && y > -1.76 - margin && y < 1.34 + margin {
                let dots = std::array::from_fn(|i| {
                    let a = ((i & 1) as f32 * 0.5 - 0.25) / radius;
                    let b = ((i >> 1) as f32 * 0.5 - 0.75) / radius;
                    projection.trace(x + a * c - b * s, y + b * c + a * s)
                });
                if glow >= 0.006 || dots.iter().any(|d| d.gain > 0. || d.rim > 0.) {
                    self.tiles.push(Tile { index, glow, dots });
                    continue;
                }
            }
            if glow >= 0.006 {
                self.tiles.push(Tile {
                    index,
                    glow,
                    dots: [Ray::default(); 8],
                });
            } else if x * x + y * y > 2.3 && rng.unit() < 0.022 {
                let mag = rng.unit();
                let ch = if mag > 0.978 {
                    '+'
                } else if mag > 0.6 {
                    '·'
                } else {
                    '.'
                };
                self.stars.push((
                    index,
                    Cell {
                        ch,
                        fg: mix(0x343246, 0xd6c7b2, mag.powi(3)),
                        bg: 0,
                    },
                ));
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            time: 0.,
            tiles: Vec::new(),
            stars: Vec::new(),
        };
        scene.project(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.project(w, h);
    }

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
    }

    fn render(&self, c: &mut Canvas) {
        const BITS: [u32; 8] = [1, 8, 2, 16, 4, 32, 64, 128];
        let rotation = Rotation::at(self.time);
        for &(i, star) in &self.stars {
            c.cells[i] = star;
        }
        for tile in &self.tiles {
            let mut peak = 0.0_f32;
            let mut sum = 0.;
            let mut flux = [0.; 8];
            for (v, ray) in flux.iter_mut().zip(&tile.dots) {
                *v = ray.light(&rotation);
                sum += *v;
                peak = peak.max(*v);
            }
            let underpaint = tile.glow.max(0.078 * sum) + 0.084 * peak;
            let bg = c.p(underpaint);
            let threshold = (peak * 0.65)
                .max(0.105 * sum)
                .max(underpaint * 0.85 + 0.046);
            let mut mask = 0;
            for (v, bit) in flux.into_iter().zip(BITS) {
                if v >= threshold {
                    mask |= bit;
                }
            }
            c.cells[tile.index] = if mask == 0 {
                Cell::solid(bg)
            } else {
                Cell {
                    ch: char::from_u32(0x2800 | mask).unwrap(),
                    fg: c.p(0.06 + peak * 0.89 + 0.07 * sum * 0.125),
                    bg,
                }
            };
        }
    }
}
