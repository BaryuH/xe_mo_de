use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Hố đen vũ trụ (Gargantua)";
pub const PALETTE: [Color; 5] = [0x000000, 0x3D1308, 0xC84B31, 0xF2A65A, 0xFFF8E7];

const SAMPLES: usize = 256;
const LANES: usize = 64;

struct Orbit {
    radius: f32,
    altitude: f32,
    heat: f32,
    phase: f32,
    speed: f32,
    plasma: [f32; SAMPLES],
}

impl Orbit {
    fn new(i: usize, rng: &mut Rng) -> Self {
        let t = i as f32 / LANES as f32;
        let radius = 1.18 + 2.48 * t;
        let a = rng.phase();
        let b = rng.phase();
        let c = rng.phase();
        let plasma = std::array::from_fn(|j| {
            let u = TAU * j as f32 / SAMPLES as f32;
            let knots = 0.5 + 0.5 * (17.0 * u + c).sin();
            0.80 + 0.14 * (4.0 * u + a).sin() + 0.11 * (9.0 * u + b).sin() + 0.30 * knots.powi(5)
        });
        Self {
            radius,
            altitude: rng.range(-0.027, 0.027),
            heat: rng.range(0.78, 1.13) * (1.0 - 0.32 * t) * (1.0 - smooth(0.68, 1.0, t)),
            phase: 0.0,
            speed: 0.84 * SAMPLES as f32 / (TAU * radius * radius.sqrt()),
            plasma,
        }
    }

    fn light(&self, angle: f32) -> f32 {
        let u = angle + self.phase;
        let i = u as usize;
        lerp(
            self.plasma[i % SAMPLES],
            self.plasma[(i + 1) % SAMPLES],
            u - i as f32,
        )
    }
}

// Cache the image of the disk, not its light: each dot sees a location in
// a rotating plasma stream. Both lensed images look up the same stream.
#[derive(Clone, Copy, Default)]
struct Ray {
    lane: Option<u8>,
    angle: f32,
    gain: f32,
}

#[derive(Clone, Default)]
struct Tile {
    index: usize,
    glow: f32,
    dots: [Ray; 8],
}

pub struct Scene {
    disk: Vec<Orbit>,
    tiles: Vec<Tile>,
}

impl Scene {
    fn project(&mut self, w: usize, h: usize) {
        self.tiles.clear();
        if w == 0 || h == 0 {
            return;
        }
        let cx = w as f32 * 0.5;
        let cy = h as f32 * 1.055;
        let radius = (0.143 * w as f32).min(0.54 * h as f32);
        let mut rng = Rng::new(0x258bcdef);
        self.tiles.resize(w * h, Tile::default());
        for (index, tile) in self.tiles.iter_mut().enumerate() {
            tile.index = index;
            let x = ((index % w) as f32 + 0.5 - cx) / radius;
            let y = (2.0 * (index / w) as f32 + 1.0 - cy) / radius;
            let d = (x * x + y * y).sqrt();
            let beam = 1.0 - 0.33 * x.clamp(-1.0, 1.0);
            let edge = 1.0 - smooth(1.35, 3.7, x.abs());
            let axis = 0.17 * sat(1.0 - (x / 2.35).powi(2)).sqrt();
            let distance = (y - axis).abs();
            // Inside the shadow only the foreground ribbon can spill light.
            let foreground = smooth(0.0, 0.13, y) * (1.0 - smooth(0.32, 0.50, y));
            let haze = 0.32
                * edge
                * lerp(foreground, 1.0, smooth(0.90, 1.0, d))
                * (1.0 - smooth(0.0, 0.78, distance))
                / (1.0 + (distance / 0.23).powi(2));
            let rim = if y < 0.0 { 1.16 } else { 1.055 };
            let bloom = 0.34 * smooth(0.97, rim, d) * (1.0 - smooth(rim, 2.35, d))
                / (1.0 + ((d - rim) / 0.24).powi(2));
            tile.glow = beam * (bloom.max(haze) + 0.25 * bloom.min(haze));
            if d > 1.65 && tile.glow < 0.06 && rng.unit() < 0.035 {
                let dot = (rng.unit() * 8.0) as usize;
                tile.dots[dot].gain = 0.19 + 0.49 * rng.unit().powi(4);
            }
        }

        let mut plot = |x: f32, y: f32, ray: Ray| {
            let sx = ((cx + radius * x) * 2.0).floor() as i32;
            let sy = ((cy + radius * y) * 2.0).floor() as i32;
            if sx < 0 || sy < 0 || sx >= 2 * w as i32 || sy >= 4 * h as i32 {
                return;
            }
            let tile = &mut self.tiles[sy as usize / 4 * w + sx as usize / 2];
            let dot = &mut tile.dots[(sy as usize % 4) * 2 + sx as usize % 2];
            if ray.gain > dot.gain {
                *dot = ray;
            }
        };

        // A thin photon ring marks the edge of the shadow.
        let n = (TAU * radius * 4.0).ceil() as usize;
        for i in 0..n {
            let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
            plot(
                x,
                y,
                Ray {
                    gain: 0.73 - 0.18 * x - 0.09 * y,
                    ..Ray::default()
                },
            );
        }

        let (tilt, flat) = 0.098_f32.sin_cos();
        for (lane, orbit) in self.disk.iter().enumerate() {
            let r = orbit.radius;
            let mut theta = 0.0;
            while theta < TAU {
                let (s, c) = theta.sin_cos();
                // Rotate the circular orbit about the camera's x axis, then
                // perspective-divide. Positive z points towards the observer.
                let depth = r * s * flat - orbit.altitude * tilt;
                let perspective = 18.0 / (18.0 - depth);
                let x = r * c * perspective;
                let y = (r * s * tilt + orbit.altitude * flat) * perspective;
                let angle = theta * (SAMPLES as f32 / TAU);
                let ray = |beam: f32| Ray {
                    lane: Some(lane as u8),
                    angle,
                    gain: orbit.heat * beam,
                };
                if depth >= 0.0 {
                    plot(x, y, ray(0.81 - 0.31 * c + 0.17 * s));
                } else {
                    // Approximate strong lensing with two impact parameters.
                    // The primary joins the wings; the inverted, compressed
                    // secondary grazes the far edge of the shadow.
                    let d2 = x * x + y * y;
                    let inv = 1.0 / d2.sqrt();
                    let far = -depth / r;
                    let impact = (d2 + far * (0.94 - 0.129 * depth).powi(2)).sqrt();
                    let u = x * inv;
                    let v = y * inv;
                    plot(u * impact, v * impact, ray(0.84 - 0.29 * u));
                    let inner = 1.015 + far * far * (0.068 * r - 0.04) / (1.0 + d2);
                    plot(-u * inner, -v * inner, ray((0.69 + 0.23 * u) * far));
                }
                // Resolve the rapid change of image angle behind the hole.
                let magnification = if depth < 0.0 {
                    0.24 / (c * c + 0.009)
                } else {
                    0.0
                };
                theta += 0.30 / (radius * (1.3 * r + magnification));
            }
        }
        self.tiles
            .retain(|t| t.glow >= 0.005 || t.dots.iter().any(|d| d.gain > 0.0));
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut rng = Rng::new(0xc05b1ac);
        let mut scene = Self {
            disk: (0..LANES).map(|i| Orbit::new(i, &mut rng)).collect(),
            tiles: Vec::new(),
        };
        scene.project(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.project(w, h);
    }

    fn update(&mut self, dt: f32) {
        for orbit in &mut self.disk {
            orbit.phase = (orbit.phase + dt * orbit.speed).rem_euclid(SAMPLES as f32);
        }
    }

    fn render(&self, c: &mut Canvas) {
        const BITS: [u8; 8] = [1, 8, 2, 16, 4, 32, 64, 128];
        for tile in &self.tiles {
            let mut peak = 0.0_f32;
            let mut sum = 0.0;
            let flux = tile.dots.map(|dot| {
                let light = dot.gain
                    * dot
                        .lane
                        .map_or(1.0, |i| self.disk[i as usize].light(dot.angle));
                sum += light;
                peak = peak.max(light);
                light
            });
            let bg = c.p(tile.glow.max(sum * 0.082));
            let mut mask = 0;
            for (light, bit) in flux.into_iter().zip(BITS) {
                if light > (0.48 * peak).max(tile.glow * 0.9 + 0.045) {
                    mask |= bit;
                }
            }
            c.cells[tile.index] = if mask == 0 {
                Cell::solid(bg)
            } else {
                Cell {
                    ch: char::from_u32(0x2800 | mask as u32).unwrap(),
                    fg: c.p(peak),
                    bg,
                }
            };
        }
    }
}
