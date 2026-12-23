use crate::*;

pub const NAME: &str = "Ô cửa sổ chuyến tàu đêm";
const INK: Color = 0x0D0D1A;
const NIGHT: Color = 0x1E1B38;
const HAZE: Color = 0x3B3355;
const IRIS: Color = 0x9381FF;
const PEACH: Color = 0xFFD8BE;
pub const PALETTE: [Color; 5] = [INK, NIGHT, HAZE, IRIS, PEACH];

pub struct Scene {
    seconds: f64,
}

// The same building, pole or cloud must keep its details as it crosses the pane.
fn seed(index: i64, layer: u64) -> Rng {
    Rng::new((index as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ layer)
}

// Composite soft edges into the two square samples of a terminal cell independently.
fn tint(c: &mut Canvas, x: usize, y: usize, color: Color, opacity: f32) {
    if opacity <= 0.0 || y >= c.h * 2 {
        return;
    }
    let cell = c.cells[y / 2 * c.w + x];
    let front = matches!((cell.ch, y % 2), ('▀', 0) | ('▄', 1));
    let under = if front { cell.fg } else { cell.bg };
    c.half(x as i32, y as i32, mix(under, color, opacity));
}

fn sky(c: &mut Canvas, w: f32, h: f32, t: f64) {
    let twilight = mix(IRIS, PEACH, 0.39);
    for y in 0..c.h {
        let gradient = |sy: usize| {
            let v = (sy as f32 + 0.5) / h;
            let blue = mix(NIGHT, mix(HAZE, IRIS, 0.49), smooth(0.04, 0.57, v));
            mix(blue, twilight, smooth(0.37, 0.66, v) * 0.88)
        };
        let top = gradient(2 * y);
        let bottom = gradient(2 * y + 1);
        for x in 0..c.w {
            c.block(x as i32, y as i32, top, bottom);
        }
    }

    let mx = w * (0.66 + 0.095 * (0.85 - 0.026 * t).sin() as f32);
    let my = h * (0.37 + 0.016 * (t * 0.02).sin() as f32);
    let r = (0.075 * h).min(w * 0.105);
    let mut stars = Rng::new(0x7472_6169_6e21);
    let twinkle = (1.35 * t).rem_euclid(std::f64::consts::TAU) as f32;
    for _ in 0..c.w * c.h / 92 {
        let x = w * stars.unit();
        let y = h * stars.range(0.08, 0.48);
        let brightness = stars.range(0.32, 0.87);
        let flicker = (stars.phase() + twinkle).sin();
        if (x - mx).powi(2) + (y - my).powi(2) > (r * 1.5).powi(2) {
            c.dot(x, y, mix(0x62598c, 0xffdece, brightness + 0.1 * flicker));
        }
    }
    c.glow(mx, my, 5.0 * r, IRIS, 0.36);
    c.glow(mx, my, 2.9 * r, PEACH, 0.24);
    c.glow(mx, my, 1.65 * r, PEACH, 0.38);
    for x in ((mx - r - 1.0) as usize)..((mx + r + 1.0).ceil() as usize).min(c.w) {
        let dx = x as f32 + 0.5 - mx;
        for y in ((my - r - 1.0) as usize)..((my + r + 1.0).ceil() as usize) {
            let dy = y as f32 + 0.5 - my;
            let edge = r + 0.5 - (dx * dx + dy * dy).sqrt();
            tint(c, x, y, mix(0xfff1d6, PEACH, 0.5 + 0.5 * dy / r), edge);
        }
    }

    // Long tatters of backlit cloud, some passing across the lower limb of the moon.
    let pitch = 0.53 * h;
    let offset = t * 0.008 / 0.53;
    for i in -1..=(w / pitch).ceil() as i64 + 1 {
        let mut rng = seed(i + offset.floor() as i64, 0x736b_7973_696c_6b21);
        let cx = (i as f32 - offset.fract() as f32 + rng.unit()) * pitch;
        let cy = rng.range(0.37, 0.52) * h;
        for _ in 0..3 {
            let center = cx + rng.range(-0.09, 0.09) * h;
            let y = (cy + rng.range(-0.023, 0.023) * h) as usize;
            let radius = rng.range(0.08, 0.24) * h;
            for x in ((center - radius) as usize)..((center + radius).ceil() as usize).min(c.w) {
                let f = (x as f32 + 0.5 - center) / radius;
                tint(c, x, y, 0xd6acdd, 0.18 * (1.0 - f * f));
            }
        }
    }
}

fn hills(c: &mut Canvas, h: f32, t: f64) {
    let far = (t * 0.017) as f32;
    let near = (t * 0.048) as f32;
    for x in 0..c.w {
        let u = (x as f32 + 0.5) / h;
        let a = u + far;
        let b = u + near;
        let ridge = h * (0.545 + 0.085 * noise2(a * 0.93, 8.1) + 0.018 * noise2(a * 4.6, 1.2));
        let foothills = h * (0.624 + 0.066 * noise2(b * 1.4, 5.6) + 0.021 * noise2(b * 6.0, 4.2));
        for y in (ridge.min(foothills) as usize)..(c.h * 2) {
            let v = y as f32 / h;
            let distant = mix(0x594e86, 0xa780b4, smooth(0.49, 0.72, v));
            let close = mix(HAZE, 0x78649b, smooth(0.56, 0.76, v));
            let color = mix(distant, close, y as f32 + 1.0 - foothills);
            tint(c, x, y, color, y as f32 + 1.0 - ridge.min(foothills));
        }
    }
}

fn town(c: &mut Canvas, w: f32, h: f32, t: f64) {
    // Distant apartment blocks break into little islands of amber light.
    let pitch = (h * 0.063).max(2.0);
    let shift = t * 0.12 * (h / pitch) as f64;
    for i in -1..=(w / pitch).ceil() as i64 {
        let mut rng = seed(i + shift.floor() as i64, 0x7a63_19f1_43af_c395);
        let left = ((i as f32 - shift.fract() as f32) * pitch).round() as i32;
        let top = (h * rng.range(0.613, 0.724)) as i32;
        let width = (pitch * rng.range(0.65, 1.25)).round() as i32;
        let wall = mix(0x302944, 0x524673, rng.unit());
        let lit = rng.unit() * 0.65;
        for x in left..left + width {
            for y in top..(0.82 * h).ceil() as i32 {
                c.half(x, y, wall);
            }
        }
        for x in (left..left + width).step_by(2) {
            for y in (top + 1..(0.765 * h) as i32).step_by(2) {
                if rng.unit() < lit {
                    let light = mix(0xc1b5ff, PEACH, rng.unit());
                    c.dot(x as f32 + 0.5, y as f32 + 0.5, light);
                    c.glow(x as f32 + 0.5, y as f32 + 0.5, pitch * 0.8, light, 0.17);
                }
            }
        }
    }

    // Low houses, each with its own eaves, chimney and occupied rooms.
    let pitch = (0.217 * h).max(6.0);
    let shift = t * 0.253 * (h / pitch) as f64;
    for i in -1..=(w / pitch).ceil() as i64 + 1 {
        let mut rng = seed(i + shift.floor() as i64, 0xde24_a515_c47c_86bf);
        if rng.unit() < 0.15 {
            continue;
        }
        let center = ((i as f32 + 0.5 - shift.fract() as f32) * pitch).round() as i32;
        let half = (pitch * rng.range(0.31, 0.47)).round() as i32;
        let eaves = (h * rng.range(0.706, 0.79)).round() as i32;
        let rise = if rng.unit() < 0.81 {
            half as f32 * rng.range(0.52, 0.88)
        } else {
            0.0
        };
        let wall = mix(0x16142a, 0x2d2548, rng.unit());
        let roof = mix(INK, NIGHT, rng.unit());
        let chimney = rng.unit() < 0.49;
        for dx in -half - 1..=half + 1 {
            let x = center + dx;
            let slope = rise * (1.0 - dx.abs() as f32 / (half + 1) as f32);
            let top = eaves - slope.round() as i32;
            if chimney && dx >= half / 2 && dx < half / 2 + (half / 4).max(1) {
                for y in eaves - rise.ceil() as i32 - 1..top {
                    c.half(x, y, roof);
                }
            }
            let lip = top + (h * 0.017).ceil() as i32;
            for y in top..lip {
                c.half(x, y, roof);
            }
            if dx.abs() <= half {
                for y in lip..(h * 0.9).ceil() as i32 {
                    c.half(
                        x,
                        y,
                        if dx > half / 2 {
                            mix(wall, INK, 0.4)
                        } else {
                            wall
                        },
                    );
                }
            }
        }
        let size = (0.021 * h).round().max(1.0) as i32;
        for y in (eaves + size + 1..(h * 0.84) as i32).step_by((3 * size + 1) as usize) {
            for x in
                (center - half + size..center + half - size + 1).step_by((size * 2 + 1) as usize)
            {
                if rng.unit() < 0.51 {
                    continue;
                }
                let light = if rng.unit() < 0.82 {
                    mix(0xc58069, PEACH, rng.unit())
                } else {
                    0x9e91db
                };
                c.glow(
                    x as f32 + size as f32 * 0.5,
                    y as f32 + size as f32 * 0.5,
                    size as f32 * 3.6,
                    light,
                    0.21,
                );
                for dx in 0..size {
                    for dy in 0..size {
                        c.half(x + dx, y + dy, light);
                    }
                }
            }
        }
    }
}

fn trackside(c: &mut Canvas, w: f32, h: f32, t: f64) {
    let span = (w * 0.76).min(1.64 * h).max(8.0);
    let travel = 0.52 * t + 0.72;
    let sway = (t * 1.57).sin() as f32;
    let thickness = (h * 0.021).max(1.1);
    let arm = (0.072 * h).max(2.0);
    let wire = (0.009 * h).clamp(0.68, 1.25);
    let verge = (t * 0.64) as f32;
    for x in 0..c.w {
        let u = x as f32 + 0.5;
        let v = u / h + verge;
        let bank = h * (0.861 + 0.022 * noise2(4.0 * v, 2.1) + 0.008 * noise2(13.0 * v, 1.8));
        for y in bank as usize..c.h * 2 {
            let color = if y as f32 / h > 0.889 { INK } else { 0x151328 };
            c.half(x as i32, y as i32, color);
        }

        let phase = (u / span + travel.fract() as f32).fract();
        let dx = span * (phase - phase.round());
        // Normalized inverted catenary: both ends stay pinned to their insulators.
        let bow = (1.0_f32.cosh() - (phase * 2.0 - 1.0).cosh()) / (1.0_f32.cosh() - 1.0);
        let upper = h * (0.166 + bow * (0.060 + 0.006 * sway));
        let lower = h * (0.218 + bow * (0.037 - 0.004 * sway));
        for (cy, weight) in [(upper, 1.0), (lower, 0.74)] {
            for y in ((cy - 1.0) as usize)..((cy + 1.0).ceil() as usize) {
                let coverage = 0.5 + 0.5 * wire * weight - (y as f32 + 0.5 - cy).abs();
                tint(c, x, y, INK, coverage.min(wire * weight));
            }
        }
        if dx.abs() > arm + 0.5 {
            continue;
        }
        let stem = 0.5 + thickness * 0.5 - dx.abs();
        let wood = mix(0x0a0a16, NIGHT, smooth(-0.1, thickness * 0.5, dx));
        for y in (0.134 * h) as usize..c.h * 2 {
            let z = (y as f32 + 0.5) / h;
            let crossbar = 0.5 + 0.5 * thickness - ((z - 0.191) * h).abs();
            let pin = if (0.148..0.195).contains(&z) {
                0.5 + 0.33 * thickness - (dx.abs() - 0.79 * arm).abs()
            } else {
                0.0
            };
            let brace = 0.79 - ((z - 0.26) * h + dx.abs()).abs();
            let support = if z > 0.19 { brace } else { 0.0 };
            tint(c, x, y, wood, stem.max(crossbar).max(pin).max(support));
        }
    }
}

fn frame(c: &mut Canvas, w: f32, h: f32) {
    let s = w.min(h);
    let inset = 0.056 * s;
    let r = 0.142 * s;
    let unit = (s * 0.018).max(0.72);
    for x in 0..c.w {
        let u = x as f32 + 0.5;
        let qx = (u - w * 0.5).abs() - (w * 0.5 - inset - r);
        for y in 0..c.h * 2 {
            let v = y as f32 + 0.5;
            let qy = (v - h * 0.5).abs() - (h * 0.5 - inset - r);
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
            if d < -unit * 1.5 {
                // A faint double reflection on the glass stays fixed to the carriage.
                let band = (u + 0.35 * v - 0.25 * s).abs() / s;
                let shine = 0.064 * (1.0 - smooth(0.014, 0.048, band))
                    + 0.037 * (1.0 - smooth(0.001, 0.009, (band - 0.061).abs()));
                tint(c, x, y, PEACH, shine * (1.0 - smooth(0.08, 0.59, v / h)));
                continue;
            }
            let bevel = smooth(0.5, 1.0, d / unit) * (1.0 - smooth(1.0, 2.05, d / unit));
            let edge = mix(HAZE, 0x887292, smooth(0.78, 0.95, v / h));
            let casing = mix(0x090914, edge, bevel * 0.72);
            tint(c, x, y, casing, smooth(-unit * 1.5, 0.15, d));
        }
    }
}

impl Theme for Scene {
    fn init(_: usize, _: usize) -> Self {
        Self { seconds: 0.0 }
    }

    fn resize(&mut self, _: usize, _: usize) {}

    fn update(&mut self, dt: f32) {
        self.seconds += dt as f64;
    }

    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        let w = c.w as f32;
        let h = 2.0 * c.h as f32;
        sky(c, w, h, self.seconds);
        hills(c, h, self.seconds);
        town(c, w, h, self.seconds);
        trackside(c, w, h, self.seconds);
        frame(c, w, h);
    }
}
