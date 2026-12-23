use crate::*;

pub const NAME: &str = "Hoàng hôn";
pub const PALETTE: [Color; 5] = [0x0c082c, 0x7025d7, 0xfe249f, 0xff684f, 0xffed81];

struct Star {
    x: f32,
    y: f32,
    phase: f32,
    light: Color,
}

pub struct Scene {
    sky: Vec<Cell>,
    horizon: usize,
    stars: Vec<Star>,
    time: f32,
    travel: f32,
}

// Summit, elevation above the horizon, left and right foothills in screen fractions.
type Peak = (f32, f32, f32, f32);
const DISTANT: &[Peak] = &[
    (0.035, 0.36, 0.13, 0.16),
    (0.155, 0.45, 0.18, 0.195),
    (0.235, 0.35, 0.12, 0.16),
    (0.31, 0.25, 0.10, 0.14),
    (0.388, 0.145, 0.11, 0.105),
    (0.574, 0.093, 0.088, 0.075),
    (0.659, 0.235, 0.125, 0.11),
    (0.72, 0.30, 0.12, 0.15),
    (0.833, 0.395, 0.185, 0.14),
    (0.958, 0.465, 0.17, 0.18),
];
const NEAR: &[Peak] = &[
    (0.268, 0.163, 0.16, 0.15),
    (0.185, 0.22, 0.12, 0.112),
    (0.081, 0.39, 0.145, 0.17),
    (-0.015, 0.32, 0.1, 0.17),
    (0.672, 0.12, 0.115, 0.11),
    (0.774, 0.257, 0.142, 0.105),
    (0.898, 0.345, 0.17, 0.147),
    (1.035, 0.29, 0.165, 0.1),
];

fn mountains(mut sky: Color, u: f32, altitude: f32, height: f32) -> Color {
    for (peaks, shadow, light, rim) in [
        (DISTANT, 0x471b71, 0x922c89, 0xff7b9a),
        (NEAR, 0x100b32, 0x342064, 0xbf49dd),
    ] {
        for &(x, h, left, right) in peaks {
            let dx = (u - x) / if u < x { left } else { right };
            let edge = (h * (1. - dx.abs()) - altitude) * height;
            if edge < -0.5 {
                continue;
            }
            // The sun-facing facets fan out from each summit, not from the baseline.
            let depth = sat(1. - altitude / h);
            let face = if x < 0.5 { dx } else { -dx };
            let tint = if face > 0.56 * depth {
                1.
            } else if face > 0.26 * depth {
                0.55
            } else if face > -0.43 * depth {
                0.12
            } else {
                0.
            };
            let rock = mix(shadow, light, tint * (1. - 0.56 * depth));
            let crest = smooth(1.35, 0., edge) * (0.12 + 0.54 * tint);
            sky = mix(sky, mix(rock, rim, crest), edge + 0.5);
        }
    }
    sky
}

fn skyline(w: usize, rows: usize, stars: &mut Vec<Star>) -> Vec<Cell> {
    let mut c = Canvas::new(w, rows, PALETTE);
    let height = (rows * 2) as f32;
    let cx = w as f32 * 0.5;
    let r = (height * 0.428).min(cx * 0.66).max(1.);
    let cy = height * 0.54 + (height * 0.428 - r) * 0.38;
    let dusk = Palette::new([0x09072c, 0x211057, 0x531179, 0x95166c, 0xec456d]);
    let sun = Palette::new([0xfffba8, 0xffdf56, 0xff9642, 0xff5368, 0xff2999]);
    let cuts = (r / 4.4).round().clamp(3., 6.);
    let pitch = 1.08 * r / cuts;
    for sy in 0..rows * 2 {
        let y = sy as f32 + 0.5;
        let dy = y - cy;
        let v = y / height;
        let base = dusk.at(v);
        let q = (dy / r + 1.) * 0.5;
        let gold = sun.at(q);
        // Quantize the cutouts to half blocks, widening the negative space downwards.
        let band = (dy + 0.12 * r) / pitch;
        let width = (pitch * (0.19 + 0.4 * band.floor() / (cuts - 1.)))
            .round()
            .max(1.);
        let gap = (0.0..cuts).contains(&band) && band.fract() * pitch < width;
        for x in 0..w {
            let dx = x as f32 + 0.5 - cx;
            let d = dx.hypot(dy);
            let halo = smooth(2.65, 0.68, d / r);
            let mut color = mix(base, 0xff464d, halo * (0.5 - 0.36 * smooth(0.5, 0.92, q)));
            let bloom = smooth(1.38, 1., d / r) * smooth(0.78, 0.07, q);
            color = mix(color, 0xffac48, bloom * 0.51);
            if gap {
                color = mix(color, 0x7c144e, 0.78 * smooth(1.26, 0.9, d / r));
            } else {
                let hot = mix(gold, 0xfffbc2, 0.17 * smooth(r, 0., dx.abs()));
                color = mix(color, hot, r + 0.5 - d);
            }
            if v > 0.52 {
                color = mountains(color, (x as f32 + 0.5) / w as f32, 1. - v, height);
            }
            c.half(x as i32, sy as i32, color);
        }
    }
    let mut rng = Rng::new(300);
    stars.clear();
    for _ in 0..w * rows / 42 {
        let x = rng.range(0., w as f32);
        let y = rng.range(0., height * 0.52);
        if (x - cx).hypot(y - cy) < r * 1.14 + 1. {
            continue;
        }
        let phase = rng.phase();
        let light = mix(0xc5c5ff, 0xffe8a2, rng.unit());
        if phase > 5.68 {
            c.glow(x, y, 3., 0xc870ff, 0.27);
        }
        stars.push(Star { x, y, phase, light });
    }
    c.cells
}

impl Scene {
    fn floor(&self, c: &mut Canvas) {
        let top = (self.horizon * 2) as f32;
        let height = (c.h * 2) as f32 - top;
        let cx = c.w as f32 * 0.5;
        let pitch = (cx * 0.245).max(8.);
        let offset = 0.18;
        let focal = (height * 0.17).sqrt().clamp(1.35, 2.75);
        let spacing = pitch / (1. + offset);
        let beam = (height * 0.58).min(cx * 0.5).max(1.);

        // Uniform motion in inverse depth gives the approaching bars their acceleration.
        for row in self.horizon..c.h {
            let y = (row - self.horizon) as f32 * 2. + 1.;
            let z = y / height;
            let depth = z + offset;
            let index = (focal / depth + self.travel).round() - self.travel;
            let dist = (focal / index - depth).abs() * height;
            let bar = smooth(2.8, 0., dist) * smooth(0.04, 0.46, z);
            let step = spacing * depth;
            let haze = smooth(0.43, 0., z);
            let base = mix(0x0a062b, 0x701274, haze);
            let shimmer = 0.72
                + 0.16 * (y * 1.9 - self.time * 3.8).sin()
                + 0.12 * (y * 0.66 - self.time * 2.3).sin();
            let width = beam * (0.67 + 0.41 * z) * shimmer;
            for x in 0..c.w {
                let dx = (x as f32 + 0.5 - cx).abs();
                let across = dx / step;
                let ray = (across - across.floor() - 0.5).abs() * step;
                let fringe = smooth(1.9, 0., ray) * smooth(0., 0.32, z);
                let mut color = mix(base, 0x6322b6, fringe * 0.51);
                color = mix(color, 0xeb167f, bar * 0.29);
                let shine = smooth(width * 1.9, 0., dx) * (0.18 + 0.46 * haze + 0.21 * bar);
                color = mix(color, 0xff326a, shine);
                let core = smooth(width * 0.62, 0., dx) * (haze + bar * 0.39);
                c.bg(x as i32, row as i32, mix(color, 0xff973e, core * shimmer));
            }
        }

        // Half a grid square on either side of the vanishing point leaves a central lane.
        let mut delta = spacing * 0.5;
        while delta * offset < cx {
            let end = (cx / delta).min(1. + offset);
            let y = top + (end - offset) * height;
            let col = mix(0x6630ac, 0xc376ff, smooth(offset, 0.98, end));
            for sign in [-1., 1.] {
                c.line(
                    cx + sign * delta * offset,
                    top,
                    cx + sign * delta * end,
                    y,
                    col,
                );
            }
            delta += spacing;
        }

        let mut index = (focal / (1. + offset) + self.travel).ceil() - self.travel;
        while index < focal / offset {
            let z = focal / index - offset;
            if z * height < 1. {
                break;
            }
            let y = top + z * height;
            let step = spacing * (offset + z);
            let color = mix(0x93124f, 0xff40c5, smooth(0., 0.52, z));
            let width = beam * (0.83 + 0.33 * (self.time * 2.5 - z * 12.).sin());
            for x in 0..c.w {
                let dx = (x as f32 + 0.5 - cx).abs();
                let crossing = ((dx / step).fract() - 0.5).abs() * step;
                let spark = smooth(1.3, 0., crossing) * smooth(0.18, 0.8, z);
                let pink = mix(color, 0xffb8fc, spark);
                let hot = mix(pink, 0xffdd87, smooth(width, 0., dx) * (1. - 0.5 * z));
                c.dot(x as f32, y, hot);
                c.dot(x as f32 + 0.5, y, hot);
            }
            index += 1.;
        }
        c.line(0., top, c.w as f32, top, 0xff53ba);
        c.line(cx - beam, top, cx + beam, top, 0xffdf83);
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            sky: vec![],
            horizon: 0,
            stars: vec![],
            time: 0.,
            travel: 0.,
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.horizon = (h as f32 * 0.64).round() as usize;
        self.sky = skyline(w, self.horizon, &mut self.stars);
    }

    fn update(&mut self, dt: f32) {
        self.time = (self.time + dt) % (std::f32::consts::TAU * 10.);
        self.travel = (self.travel + dt * 1.24).fract();
    }

    fn render(&self, c: &mut Canvas) {
        c.cells[..self.sky.len()].copy_from_slice(&self.sky);
        for star in &self.stars {
            let pulse = 0.68 + 0.29 * (self.time * 1.6 + star.phase).sin();
            let light = scale(star.light, pulse);
            if star.phase > 5.68 {
                c.ink(star.x as i32, (star.y * 0.5) as i32, '+', light);
            } else {
                c.dot(star.x, star.y, light);
            }
        }
        if self.horizon < c.h {
            self.floor(c);
        }
    }
}
