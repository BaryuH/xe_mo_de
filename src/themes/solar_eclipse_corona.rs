use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Nhật thực & Vành nhật hoa";
pub const PALETTE: [Color; 5] = [0x020204, 0x1A1A2E, 0x6C757D, 0xDEE2E6, 0xFFFFFF];

pub struct Scene {
    time: f64,
    rays: Vec<[Ray; 8]>,
}

const SECTORS: usize = 512;

// The polar projection, radial falloff and magnetic tilt depend only on the
// viewport. Cache them for the eight independently shaded dots in each cell.
#[derive(Clone, Copy, Default)]
struct Ray {
    altitude: f32,
    sector: f32,
    bend_s: f32,
    bend_c: f32,
    inner: f32,
    outer: f32,
}

impl Ray {
    fn new(px: f32, py: f32, radius: f32) -> Self {
        let altitude = (px * px + py * py).sqrt() - radius;
        if altitude < 0. || altitude >= radius * 2.95 {
            return Self {
                altitude,
                ..Self::default()
            };
        }
        let h = altitude / radius;
        let (s, c) = (-0.22_f32).sin_cos();
        let along = px * c + py * s;
        let across = (py * c - px * s) * (1. + 0.53 * h);
        let theta = across.atan2(along);
        let units = SECTORS as f32 / TAU;
        // First-order angular shift for a transverse ripple of at most 0.056 rad.
        let amplitude = h * 0.019 * units * along * along / (along * along + across * across);
        let (s, c) = (4. * h).sin_cos();
        Self {
            altitude,
            sector: (theta + 1.5 * TAU) * units,
            bend_s: s * amplitude,
            bend_c: c * amplitude,
            inner: (-8.3 * h).exp(),
            outer: 1. - smooth(1.82, 2.95, h),
        }
    }
}

struct Stream {
    reach: f32,
    plume: f32,
    filament: f32,
    bead: f32,
}

// Circular noise slices keep the polar seam invisible. The photosphere is
// much steadier than the drifting bundles and the fine wind above it.
fn streams(time: f64, radius: f32) -> [Stream; SECTORS] {
    let breath = 1. + 0.083 * (time * 0.63).sin() as f32;
    let drift = 0.043 * (time * 0.17).sin() as f32;
    let z1 = 2.7 * (time * 0.037).sin() as f32;
    let z2 = 2.4 * (time * 0.061 + 0.8).sin() as f32;
    let z3 = 1.9 * (time * 0.056 + 2.6).sin() as f32;
    let detail = (radius * 0.76).clamp(4., 24.);
    std::array::from_fn(|i| {
        let theta = TAU * (i as f32 / SECTORS as f32 - 0.5);
        let (v, u) = (theta + drift).sin_cos();
        let fan = noise3(1.7 * u, 1.7 * v, z1);
        let bundle = noise3(4.8 * u + 7., 4.8 * v, z2);
        let thread = noise3(detail * u, detail * v + 9., z3);
        let plume = smooth(-0.52, 0.82, fan + 0.65 * bundle);
        let reach = 0.18 + 0.65 * u.powi(4) + 0.48 * plume + 0.09 * bundle;
        let (y, x) = theta.sin_cos();
        let bead = smooth(-0.22, 0.76, noise2(x * detail * 1.6, y * detail * 1.6));
        Stream {
            reach: breath * reach,
            plume,
            filament: thread + 0.37 * bundle + 0.15 * fan,
            bead,
        }
    })
}

struct Prominence {
    x: f32,
    y: f32,
    strength: f32,
    height: f32,
    width: f32,
}

impl Prominence {
    fn new(time: f64, radius: f32, angle: f32, scale: f32) -> Self {
        let age = (time % 12.) as f32;
        let (y, x) = (angle + 0.065 * (0.22 * time).sin() as f32).sin_cos();
        Self {
            x,
            y,
            strength: smooth(0., 1.6, age) * (1. - smooth(4.3, 8., age)),
            height: (radius * 0.235 + 0.77) * scale * smooth(0., 3.8, age),
            width: (radius * 0.121 + 0.43) * scale,
        }
    }

    fn light(&self, dx: f32, dy: f32, altitude: f32) -> f32 {
        if self.strength == 0. || dx * self.x + dy * self.y <= 0. {
            return 0.;
        }
        let tangent = (dy * self.x - dx * self.y - 0.27 * altitude) / self.width;
        let q = tangent * tangent;
        if q > 5. {
            return 0.;
        }
        let gap = altitude - self.height * (1. - q);
        let arch = (-gap * gap * 3.9).exp() * (1. - smooth(0.84, 1.4, q));
        let pearl = (-q - 1.7 * altitude / self.width).exp();
        self.strength * (0.96 * arch + 0.89 * pearl)
    }
}

struct Diamond {
    x: f32,
    y: f32,
    size: f32,
    power: f32,
}

impl Diamond {
    fn new(time: f64, radius: f32) -> Self {
        let (s, c) = (-0.63 + 0.032 * (time * 0.26).sin() as f32).sin_cos();
        let power = 0.88 + 0.13 * (time * 0.83).cos() as f32 + 0.06 * (time * 1.68).sin() as f32;
        Self {
            x: (radius + 0.45) * c,
            y: (radius + 0.45) * s,
            size: radius * 0.088 + 0.43,
            power,
        }
    }

    fn sample(&self, px: f32, py: f32) -> (f32, f32) {
        let x = ((px - self.x) / self.size).abs();
        let y = ((py - self.y) / self.size).abs();
        if x > 10. || y > 8. {
            return (0., 0.);
        }
        let d2 = x * x + y * y;
        let halo = 0.87 * (1. - smooth(8., 64., d2)) / (1. + 0.48 * d2);
        // Long horizontal diffraction spike and a shorter perpendicular one.
        let spike = (1. - smooth(0.035, 0.34, y)) * (1. - smooth(0., 10., x)).powi(2)
            + (1. - smooth(0.025, 0.29, x)) * (1. - smooth(0., 6.6, y)).powi(2);
        let core = 1. - smooth(0.32, 1.95, x + 0.85 * y);
        (self.power * halo, self.power * (1.42 * core + 0.72 * spike))
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            time: 0.,
            rays: Vec::new(),
        };
        s.resize(w, h);
        s
    }

    fn resize(&mut self, w: usize, h: usize) {
        let cx = w as f32 * 0.5;
        let cy = h as f32;
        let radius = 0.416 * cx.min(cy);
        self.rays.clear();
        self.rays.extend((0..w * h).map(|index| {
            let dx = (index % w) as f32 + 0.5 - cx;
            let dy = (index / w) as f32 * 2. + 1. - cy;
            std::array::from_fn(|i| {
                Ray::new(
                    dx + (i & 1) as f32 * 0.5 - 0.25,
                    dy + (i >> 1) as f32 * 0.5 - 0.75,
                    radius,
                )
            })
        }));
    }

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
    }

    fn render(&self, c: &mut Canvas) {
        const BITS: [u32; 8] = [1, 8, 2, 16, 4, 32, 64, 128];
        let cx = c.w as f32 * 0.5;
        let cy = c.h as f32;
        let radius = 0.416 * cx.min(cy);
        if radius == 0. {
            return;
        }
        let wind = streams(self.time, radius);
        let diamond = Diamond::new(self.time, radius);
        let west = Prominence::new(self.time + 3.7, radius, 2.59, 1.);
        let north = Prominence::new(self.time + 9.5, radius, -1.98, 0.76);
        let phase = (self.time * 1.33 % std::f64::consts::TAU) as f32;
        let outer = 3.95 * radius + 1.;
        let (phase_s, phase_c) = phase.sin_cos();
        let x0 = (cx - outer) as usize;
        let x1 = ((cx + outer).ceil() as usize).min(c.w);
        for y in ((cy - outer) * 0.5) as usize..(((cy + outer) * 0.5).ceil() as usize).min(c.h) {
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 * 2. + 1. - cy;
                let d2 = dx * dx + dy * dy;
                if d2 > (outer + 1.).powi(2) {
                    continue;
                }
                if d2 < (radius - 0.81).max(0.).powi(2) {
                    c.bg(x as i32, y as i32, 0);
                    continue;
                }

                let mut dots = [0.0_f32; 8];
                let mut peak = 0.0_f32;
                let mut ruby = 0.0_f32;
                let mut glint = 0.0_f32;
                let mut haze = 0.;
                let mut shadow = false;
                let rays = &self.rays[y * c.w + x];
                for (i, (dot, ray)) in dots.iter_mut().zip(rays).enumerate() {
                    let altitude = ray.altitude;
                    if altitude < 0. {
                        shadow = true;
                        continue;
                    }
                    if ray.outer == 0. {
                        continue;
                    }
                    let h = altitude / radius;
                    let sector = ray.sector + ray.bend_s * phase_c - ray.bend_c * phase_s;
                    let a = &wind[sector as usize % SECTORS];
                    let b = &wind[(sector as usize + 1) % SECTORS];
                    let f = sector.fract();
                    let plume = lerp(a.plume, b.plume, f);
                    let reach = lerp(a.reach, b.reach, f);
                    let thread = smooth(0.01, 0.71, lerp(a.filament, b.filament, f));
                    let bead = lerp(a.bead, b.bead, f);
                    let windfall = (-h / reach).exp() * ray.outer;
                    let flow = 0.89 + 0.11 * (h * 11. + 5. * plume - phase).cos();
                    let px = dx + (i & 1) as f32 * 0.5 - 0.25;
                    let py = dy + (i >> 1) as f32 * 0.5 - 0.75;
                    let (bloom, spike) = diamond.sample(px, py);
                    let prominence = if altitude < radius * 0.37 + 1.6 {
                        west.light(px, py, altitude) + north.light(px, py, altitude)
                    } else {
                        0.
                    };
                    let rim = 0.51 + 0.29 * bead + 0.11 * bead.powi(4);
                    let pearl =
                        (0.81 + 0.24 * bead) * (1. - smooth(rim - 0.19, rim + 0.12, altitude));
                    let wisp = (0.59 + 0.26 * plume) * thread * windfall * flow;
                    haze += 0.43 * ray.inner
                        + (0.17 + 0.19 * plume + 0.12 * thread) * windfall * flow
                        + bloom
                        + 0.16 * prominence;
                    *dot = pearl.max(wisp).max(spike).max(prominence);
                    peak = peak.max(*dot);
                    ruby = ruby.max(prominence);
                    glint = glint.max(bloom + spike);
                }
                // Any cell crossed by the moon must stay pure black beneath
                // its Braille dots, including the cell carrying the diamond.
                let diffuse = if shadow { 0. } else { haze * 0.125 };
                let bg = if shadow {
                    0
                } else {
                    let silver = mix(c.p(diffuse), 0x9abde3, diffuse * 0.19);
                    let warm = mix(silver, 0xffebc8, glint * 0.245);
                    mix(warm, 0xba3546, ruby * 0.34)
                };
                let mut mask = 0;
                for (level, bit) in dots.into_iter().zip(BITS) {
                    if level > (peak * 0.59).max(0.037) {
                        mask |= bit;
                    }
                }
                if mask == 0 {
                    c.bg(x as i32, y as i32, bg);
                } else {
                    let silver = c.p(diffuse + peak * 1.16);
                    let fg = mix(silver, 0xff765b, ruby * (1. - 0.55 * diffuse));
                    c.put(
                        x as i32,
                        y as i32,
                        char::from_u32(0x2800 | mask).unwrap(),
                        fg,
                        bg,
                    );
                }
            }
        }

        let mut rng = Rng::new(0xa3c9_34fb_2df2_65a7);
        for _ in 0..c.w * c.h / 51 {
            let x = (rng.unit() * c.w as f32) as usize;
            let y = (rng.unit() * c.h as f32) as usize;
            let mag = rng.unit();
            let speed = rng.range(0.42, 1.42);
            let offset = rng.phase();
            if (x as f32 + 0.5 - cx).powi(2) + (2. * y as f32 + 1. - cy).powi(2)
                < (2.06 * radius).powi(2)
            {
                continue;
            }
            let cell = &mut c.cells[y * c.w + x];
            // Keep the stellar positions fixed as faint streamers drift past.
            let twinkle = (self.time * speed as f64 + offset as f64).sin() as f32;
            cell.ch = if mag > 0.94 {
                '+'
            } else if mag > 0.44 {
                '·'
            } else {
                '.'
            };
            cell.fg = mix(0x4e5871, 0xe9f6ff, mag.powi(3) + 0.11 * twinkle);
        }
    }
}
