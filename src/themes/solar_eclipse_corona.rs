use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Nhật thực & Vành nhật hoa";
pub const PALETTE: [Color; 5] = [0x020204, 0x1A1A2E, 0x6C757D, 0xDEE2E6, 0xFFFFFF];

pub struct Scene {
    time: f64,
}

const SECTORS: usize = 512;

struct Stream {
    falloff: f32,
    plume: f32,
    filament: f32,
}

// Sample circular slices of three noise volumes. The wide field sets the reach
// of the wind, while the two finer fields split it into bundles and threads.
fn streams(time: f64, radius: f32) -> [Stream; SECTORS] {
    let breath = 1.0 + 0.085 * (time * 0.64).sin() as f32;
    let drift = 0.05 * (time * 0.19).sin() as f32;
    let z1 = 3.0 * (time * 0.044).sin() as f32;
    let z2 = 2.5 * (time * 0.063 + 0.8).sin() as f32;
    let z3 = 1.7 * (time * 0.058 + 2.6).sin() as f32;
    let detail = (radius * 0.82).clamp(4.0, 24.0);
    std::array::from_fn(|i| {
        let theta = TAU * (i as f32 / SECTORS as f32 - 0.5);
        let (v, u) = (theta + drift).sin_cos();
        let fan = noise3(1.6 * u, 1.6 * v, z1);
        let bundle = noise3(4.3 * u + 7.0, 4.3 * v, z2);
        let thread = noise3(detail * u, detail * v + 9.0, z3);
        let plume = smooth(-0.6, 0.75, fan + 0.53 * bundle);
        let reach = 0.24 + 0.43 * u.powi(4) + 0.39 * plume;
        Stream {
            falloff: 1.0 / (breath * reach),
            plume,
            filament: thread + 0.44 * bundle + 0.15 * fan,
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
    fn new(time: f64, radius: f32) -> Self {
        let cycle = (time + 1.1) / 9.5;
        let age = cycle.fract() as f32 * 9.5;
        let angle = (cycle.floor() * 2.39996323 - 0.81) as f32;
        let (y, x) = angle.sin_cos();
        Self {
            x,
            y,
            strength: smooth(0.0, 0.63, age) * (1.0 - smooth(0.9, 3.1, age)),
            height: (radius * 0.23 + 0.65) * smooth(0.0, 2.2, age),
            width: radius * 0.105 + 0.46,
        }
    }

    fn light(&self, dx: f32, dy: f32, altitude: f32) -> f32 {
        if self.strength == 0.0 || dx * self.x + dy * self.y <= 0.0 {
            return 0.0;
        }
        let tangent = (dy * self.x - dx * self.y) / self.width;
        let q = tangent * tangent;
        if q > 6.0 {
            return 0.0;
        }
        // A thin loop rises above a broader, rapidly fading pearl of light.
        let gap = altitude - self.height * (1.0 - q);
        let arch = (-gap * gap * 4.8).exp() * (1.0 - smooth(0.85, 1.4, q));
        let pearl = (-q - altitude / self.width).exp();
        self.strength * (0.8 * arch + 0.95 * pearl)
    }
}

impl Theme for Scene {
    fn init(_: usize, _: usize) -> Self {
        Self { time: 0.0 }
    }

    fn resize(&mut self, _: usize, _: usize) {}

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
    }

    fn render(&self, c: &mut Canvas) {
        let cx = c.w as f32 * 0.5;
        let cy = c.h as f32;
        let radius = 0.37 * cx.min(cy);
        if radius == 0.0 {
            return;
        }
        let wind = streams(self.time, radius);
        let flare = Prominence::new(self.time, radius);
        let phase = (self.time * 1.85 % std::f64::consts::TAU) as f32;
        let rim = (0.57 + radius * 0.008).min(1.05);
        let outer = 3.55 * radius + rim;
        let (tilt_s, tilt_c) = (-0.29_f32).sin_cos();
        let x0 = (cx - outer) as usize;
        let x1 = ((cx + outer).ceil() as usize).min(c.w);
        for y in ((cy - outer) * 0.5) as usize..(((cy + outer) * 0.5).ceil() as usize).min(c.h) {
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 * 2.0 + 1.0 - cy;
                let distance = (dx * dx + dy * dy).sqrt();
                if distance > outer + 1.0 {
                    continue;
                }
                if distance < radius - 1.0 {
                    c.bg(x as i32, y as i32, 0);
                    continue;
                }

                // Separate the diffuse light from the eight bright subpixels.
                // Mixed cells stay black beneath the limb so no glow leaks in.
                let mut dots = [0.0_f32; 8];
                let mut peak = 0.0_f32;
                let mut haze = 0.0;
                let mut shadow = false;
                for (i, dot) in dots.iter_mut().enumerate() {
                    let px = dx + (i & 1) as f32 * 0.5 - 0.25;
                    let py = dy + (i >> 1) as f32 * 0.5 - 0.75;
                    let altitude = (px * px + py * py).sqrt() - radius;
                    if altitude < 0.0 {
                        shadow = true;
                        continue;
                    }
                    let h = altitude / radius;
                    // Bend the sheets toward a tilted magnetic equator as
                    // they rise. Interpolate through the seam at +/- pi.
                    let along = px * tilt_c + py * tilt_s;
                    let across = py * tilt_c - px * tilt_s;
                    let theta = (across * (1.0 + 0.48 * h)).atan2(along);
                    let s = (theta / TAU + 0.5) * SECTORS as f32;
                    let a = &wind[s as usize % SECTORS];
                    let b = &wind[(s as usize + 1) % SECTORS];
                    let f = s.fract();
                    let plume = lerp(a.plume, b.plume, f);
                    let thread = smooth(-0.08, 0.61, lerp(a.filament, b.filament, f));
                    let envelope =
                        (-h * lerp(a.falloff, b.falloff, f)).exp() * (1.0 - smooth(1.55, 2.55, h));
                    let flow = 0.91 + 0.09 * (h * 12.0 + 5.0 * plume - phase).cos();
                    let inner = (-6.4 * h).exp();
                    let light = flare.light(px, py, altitude);
                    haze += 0.42 * inner + (0.13 + 0.13 * plume) * envelope + 0.55 * light;
                    *dot = if altitude < rim {
                        1.0
                    } else {
                        0.64 * thread * envelope * flow + light
                    };
                    peak = peak.max(*dot);
                }
                let diffuse = if shadow { 0.0 } else { haze * 0.125 };
                let bg = if shadow { 0 } else { c.p(diffuse) };
                if peak < 0.012 {
                    c.bg(x as i32, y as i32, bg);
                    continue;
                }
                const BITS: [u32; 8] = [1, 8, 2, 16, 4, 32, 64, 128];
                let mut mask = 0x2800;
                for (level, bit) in dots.into_iter().zip(BITS) {
                    if level >= peak * 0.48 {
                        mask |= bit;
                    }
                }
                let fg = c.p(diffuse + peak);
                c.put(x as i32, y as i32, char::from_u32(mask).unwrap(), fg, bg);
            }
        }

        let mut rng = Rng::new(0xa3c9_34fb_2df2_65a7);
        for _ in 0..c.w * c.h / 65 {
            let x = rng.unit() * c.w as f32;
            let y = rng.unit() * cy * 2.0;
            let base = rng.range(0.28, 0.61);
            let speed = rng.range(0.7, 2.5);
            let offset = rng.phase();
            if (x - cx).powi(2) + (y - cy).powi(2) < (1.95 * radius).powi(2)
                || c.cells[(y * 0.5) as usize * c.w + x as usize].ch != ' '
            {
                continue;
            }
            let twinkle = (self.time * speed as f64 + offset as f64).sin() as f32;
            c.dot(x, y, c.p(base + 0.095 * twinkle));
        }
    }
}
