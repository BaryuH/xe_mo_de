use crate::*;

pub const NAME: &str = "Cực quang Bắc Cực";
pub const PALETTE: [Color; 5] = [0x050816, 0x0B3954, 0x00F5D4, 0x72EFDD, 0x9B5DE5];

pub struct Scene {
    time: f32,
    stars: Vec<(i32, i32, char, Color)>,
    mountains: Vec<(i32, i32, Color)>,
}

// Height above the horizon, with a different pitch for each massif.
const PEAKS: [(f32, f32, f32); 8] = [
    (0.01, 0.216, 1.0),
    (0.143, 0.295, 1.28),
    (0.224, 0.237, 1.53),
    (0.343, 0.178, 0.87),
    (0.56, 0.153, 0.94),
    (0.721, 0.221, 1.14),
    (0.828, 0.314, 1.41),
    (0.954, 0.258, 1.03),
];

fn landscape(w: usize, h: usize) -> Vec<(i32, i32, Color)> {
    let mut rock = Vec::with_capacity(w * h / 2);
    let ice = mix(PALETTE[3], PALETTE[4], 0.38);
    for x in 0..w {
        let u = (x as f32 + 0.5) / w as f32;
        let mut height = 0.102;
        let mut summit = height;
        let mut lit = false;
        for (center, peak, pitch) in PEAKS {
            let slope = peak - pitch * (u - center).abs();
            if slope > height {
                height = slope;
                summit = peak;
                lit = u < center;
            }
        }
        let crag = noise2(46. * u, 2.3);
        height += 0.019 * noise2(14. * u, 1.8) + 0.011 * crag;
        let snowline =
            summit - (summit - 0.105) * if lit { 0.37 } else { 0.2 } + 0.017 * noise2(61. * u, 3.1);
        let face = mix(PALETTE[0], PALETTE[1], if lit { 0.52 } else { 0.23 });
        let snow = mix(face, ice, (if lit { 0.76 } else { 0.41 }) + 0.14 * crag);
        let foothills = 0.045
            + 0.25 * (u - 0.48).abs()
            + 0.028 * noise2(7. * u, 6.3)
            + 0.009 * noise2(32. * u, 4.);
        let rows = (2 * h) as f32;
        for y in ((1. - height.max(foothills)) * rows) as usize..2 * h {
            let altitude = 1. - (y as f32 + 0.5) / rows;
            let color = if altitude < foothills {
                0x030611
            } else if altitude > snowline && summit > 0.14 {
                snow
            } else {
                face
            };
            rock.push((x as i32, y as i32, color));
        }
    }
    rock
}

// Trace the sheet in its own coordinates: projected x reverses at a fold,
// so several translucent vertical rays can meet above the same sky column.
fn curtain(c: &mut Canvas, time: f32, distant: bool) {
    let w = c.w as f32;
    let h = c.h as f32;
    let t = if distant { -0.74 * time + 17. } else { time };
    let samples = 3 * c.w as i32;
    let margin = samples / 10 + 1;
    let mut last = None;
    for i in -margin..=samples + margin {
        let u = i as f32 / samples as f32;
        let swell = (6.1 * u + 0.27 * t).sin();
        let phase = 16.5 * u - 0.33 * t + 0.7 * swell - 0.5;
        let x = w * (u + 0.078 * phase.sin());
        let wave = 0.092 * (6. * u - 0.2 * t).sin()
            + 0.05 * (phase + 1.).cos()
            + 0.017 * (28. * u + 0.22 * t).sin()
            + 0.013 * noise2(5. * u, 0.09 * t);
        let hem = if distant {
            0.395 + 0.78 * wave
        } else {
            0.5 + wave
        };
        let y = hem * 2. * h;
        let Some((px, py)) = last.replace((x, y)) else {
            continue;
        };
        if x < -1. || x > w + 1. {
            continue;
        }

        let billow = noise2(4.7 * u, 0.1 * t + 5.);
        let length = (0.35 + 0.07 * swell + 0.093 * billow) * if distant { 0.7 } else { 1. };
        let plum = smooth(0.15, 1., (8.3 * u + 0.19 * t - 0.65).sin() + 0.36 * billow);
        let violet = if distant {
            0.57 + 0.43 * plum
        } else {
            0.94 * plum
        };
        let base = mix(PALETTE[2], PALETTE[4], violet);
        let edge = mix(PALETTE[3], PALETTE[4], violet);
        let pulse = 0.85 + 0.18 * billow + 0.12 * (phase + 0.6).cos();
        // Spread each ray over adjacent columns. Partial compensation for
        // foreshortening keeps a tight turn luminous without burning it out.
        let exposure = (0.36 + 1.84 * (x - px).abs()) * pulse * if distant { 0.14 } else { 0.27 };
        let left = (x - 0.5).floor();
        let fraction = x - 0.5 - left;
        let start = ((hem - length) * h) as usize;
        let end = (((hem + 0.055) * h).ceil() as usize).min(c.h);
        for row in start..end {
            let dy = hem - (row as f32 + 0.5) / h;
            let rise = sat(dy / length);
            let fade = (1. - rise).powi(2) * smooth(-0.055, 0., dy);
            let ray = noise3(37. * u, 1.6 * dy, 0.13 * t);
            let light = exposure * fade * (1. + 0.78 * ray);
            let tint = mix(base, PALETTE[4], smooth(0.08, 0.8, rise));
            for (col, weight) in [(left as i32, 1. - fraction), (left as i32 + 1, fraction)] {
                if (col as usize) < c.w {
                    let cell = &mut c.cells[row * c.w + col as usize];
                    let alpha = light * weight;
                    cell.bg = mix(cell.bg, tint, alpha);
                    if cell.ch != ' ' {
                        cell.fg = mix(cell.fg, tint, alpha);
                    }
                }
            }
        }
        let brilliance = pulse * if distant { 0.58 } else { 1.14 };
        c.line(px, py, x, y, scale(edge, brilliance));
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut rng = Rng::new(0xb0ea_11a5);
        let stars = (0..w * h / 62 + w / 10)
            .map(|_| {
                let x = (rng.unit() * w as f32) as i32;
                let y = (rng.unit() * 0.88 * h as f32) as i32;
                let mag = rng.unit();
                let ch = if mag > 0.966 {
                    '+'
                } else if mag > 0.48 {
                    '·'
                } else {
                    '.'
                };
                let color = mix(PALETTE[3], PALETTE[4], rng.range(0.1, 0.68));
                (x, y, ch, scale(color, 0.33 + 0.67 * mag))
            })
            .collect();
        Self {
            time: 0.,
            stars,
            mountains: landscape(w, h),
        }
    }

    fn resize(&mut self, w: usize, h: usize) {
        *self = Self {
            time: self.time,
            ..Self::init(w, h)
        };
    }

    fn update(&mut self, dt: f32) {
        self.time += dt;
    }

    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        for (y, row) in c.cells.chunks_exact_mut(c.w).enumerate() {
            let dusk = smooth(0.1, 0.91, y as f32 / c.h as f32);
            row.fill(Cell::solid(mix(PALETTE[0], PALETTE[1], dusk * dusk)));
        }
        for &(x, y, ch, color) in &self.stars {
            c.ink(x, y, ch, color);
        }
        curtain(c, self.time, true);
        curtain(c, self.time, false);
        for &(x, y, color) in &self.mountains {
            c.half(x, y, color);
        }
    }
}
