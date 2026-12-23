use crate::*;

pub const NAME: &str = "Cực quang Bắc Cực";
pub const PALETTE: [Color; 5] = [0x050816, 0x0B3954, 0x00F5D4, 0x72EFDD, 0x9B5DE5];

pub struct Scene {
    time: f64,
    width: usize,
    sky: Vec<Cell>,
    light: Vec<Light>,
    mountains: Vec<(i32, i32, Color)>,
}

// Keep the light linear until *all* the overlapping folds have been exposed.
// Repeatedly tinting 8-bit cells makes even a slow pan sparkle at the seams.
#[derive(Clone, Copy, Default)]
struct Light {
    veil: f32,
    violet: f32,
    hem: [f32; 8],
    lip_violet: f32,
    lip_weight: f32,
    lip_peak: f32,
}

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
        let snowline = summit - (summit - 0.105) * if lit { 0.37 } else { 0.18 }
            + 0.021 * noise2(61. * u, 3.1);
        let distant = 0.115 + 0.04 * noise2(8. * u, 1.4) + 0.014 * crag;
        let foothills = 0.045
            + 0.26 * (u - 0.48).abs()
            + 0.026 * noise2(7. * u, 6.3)
            + 0.012 * noise2(32. * u, 4.);
        let rows = (2 * h) as f32;
        for y in ((1. - height.max(foothills).max(distant)) * rows) as usize..2 * h {
            let altitude = 1. - (y as f32 + 0.5) / rows;
            let color = if altitude < foothills {
                0x020512
            } else if altitude > height && altitude < distant {
                0x1d4059
            } else if altitude > snowline && summit > 0.14 {
                let ridge = noise2(39. * (u + altitude * 0.46), 8. * altitude);
                mix(
                    0x12213e,
                    0x8db6cd,
                    (if lit { 0.55 } else { 0.17 }) + 0.22 * ridge,
                )
            } else if lit {
                0x10243c
            } else {
                0x080f24
            };
            rock.push((x as i32, y as i32, color));
        }
    }
    rock
}

fn night(w: usize, h: usize) -> Vec<Cell> {
    let mut rng = Rng::new(0xb0ea_11a5);
    let mut sky = Vec::with_capacity(w * h);
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        let dusk = smooth(0.05, 0.89, v);
        let blue = mix(PALETTE[0], 0x17365c, dusk * dusk);
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let horizon = smooth(0.57, 0.9, v) * (1. - 2.7 * (u - 0.5).powi(2));
            let mut cell = Cell::solid(mix(blue, 0x477f94, horizon));
            if v < 0.78 && rng.unit() < 0.023 {
                let mag = rng.unit();
                cell.ch = if mag > 0.94 {
                    '+'
                } else if mag > 0.43 {
                    '·'
                } else {
                    '.'
                };
                cell.fg = mix(0x556385, 0xd6efff, mag * mag);
            }
            sky.push(cell);
        }
    }
    sky
}

// Quadratic B-spline. Three adjacent columns always receive a combined
// weight of one, even when a ray reverses direction at a fold.
fn footprint(d: f32) -> f32 {
    if d < 0.5 {
        0.75 - d * d
    } else {
        0.5 * (1.5 - d).powi(2)
    }
}

impl Scene {
    fn expose(&mut self) {
        if self.light.is_empty() {
            return;
        }
        self.light.fill(Light::default());
        self.curtain(true);
        self.curtain(false);
    }

    fn curtain(&mut self, distant: bool) {
        let w = self.width;
        let h = self.light.len() / w;
        let t = if distant {
            18. - 0.74 * self.time
        } else {
            self.time
        };
        // Work in material coordinates, rather than selecting one height per
        // screen column. A sheet can curl back and glow through itself.
        let samples = 4 * w as i32;
        let margin = samples / 10 + 1;
        let mut previous = None;
        for i in -margin..=samples + margin {
            let u = i as f32 / samples as f32;
            let wave = |freq: f32, speed: f64, offset: f32| {
                ((freq * u + offset) as f64 + speed * t).sin() as f32
            };
            let swell = wave(6.6, 0.14, 0.23);
            let phase = (16.8 * u + 0.55 * swell - 0.51) as f64 - 0.184 * t;
            let (s, c) = phase.sin_cos();
            let x = (u + 0.079 * s as f32) * w as f32;
            if x < -1. || x > w as f32 + 1. {
                previous = None;
                continue;
            }
            let slope = (1. + 1.33 * c as f32).abs();
            let hem = (if distant { 0.344 } else { 0.516 })
                + 0.091 * swell
                + 0.059 * s as f32
                + 0.036 * c as f32
                + 0.018 * wave(27., -0.13, 1.);
            let y = hem * h as f32;
            let billow = noise2(5.1 * u + 3., (0.059 * t) as f32);
            let strand = noise2(34. * u + (0.13 * t) as f32, (0.10 * t) as f32);
            let length = (0.385 + 0.064 * swell + 0.109 * billow + 0.067 * strand)
                * if distant { 0.76 } else { 1. };
            let lilac = smooth(0.03, 1.1, wave(9.3, -0.18, -1.) + 0.45 * billow);
            let violet = if distant {
                0.63 + 0.34 * lilac
            } else {
                0.76 * lilac
            };
            let pulse = 0.81 + 0.28 * billow + 0.11 * wave(35., 0.31, 0.3);
            let power = pulse
                * (1. + 0.8 * strand)
                * (0.54 + 0.46 * slope)
                * if distant { 0.102 } else { 0.258 };
            let edge = pulse * if distant { 0.56 } else { 1.16 };
            // Distance to the continuous lip, not the nearest sampled point:
            // stretching a fold must not open gaps or pulse at the sample pitch.
            if let Some((px, py)) = previous.replace((x, 2. * y)) {
                let dx = x - px;
                let dy = 2. * y - py;
                let inv = 1. / (dx * dx + dy * dy).max(1e-8);
                let sx0 = ((x.min(px) - 0.7) * 2.) as usize;
                let sx1 = (((x.max(px) + 0.7) * 2.).ceil() as usize).min(2 * w);
                let sy0 = ((py.min(y * 2.) - 0.7) * 2.) as usize;
                let sy1 = (((py.max(y * 2.) + 0.7) * 2.).ceil() as usize).min(4 * h);
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        let a = sx as f32 * 0.5 + 0.25 - px;
                        let b = sy as f32 * 0.5 + 0.25 - py;
                        let along = sat((a * dx + b * dy) * inv);
                        let d2 = (a - along * dx).powi(2) + (b - along * dy).powi(2);
                        let weight = edge * (1. - 2.1 * d2).max(0.).powi(2);
                        let light = &mut self.light[sy / 4 * w + sx / 2];
                        let dot = &mut light.hem[2 * (sy % 4) + sx % 2];
                        *dot = dot.max(weight);
                        light.lip_peak = light.lip_peak.max(weight);
                        light.lip_violet += weight * violet;
                        light.lip_weight += weight;
                    }
                }
            }
            let start = ((hem - length) * h as f32 - 1.) as usize;
            let end = (((hem + 0.07) * h as f32 + 1.) as usize).min(h);
            let center = x.floor() as i32;
            for col in center - 1..=center + 1 {
                if col < 0 || col as usize >= w {
                    continue;
                }
                let dx = col as f32 + 0.5 - x;
                let weight = footprint(dx.abs());
                for row in start..end {
                    let dy = y - row as f32 - 0.5;
                    let rise = (dy / h as f32) / length;
                    let air = smooth(-0.07 * h as f32, 0.16, dy) * (1. - smooth(0.04, 1., rise))
                        / (1. + 2.7 * rise.max(0.));
                    let exposure = power * weight * air;
                    let light = &mut self.light[row * w + col as usize];
                    light.veil += exposure;
                    light.violet += exposure * lerp(violet, 1., smooth(0.06, 0.83, rise));
                }
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            time: 0.,
            width: w,
            sky: night(w, h),
            light: vec![Light::default(); w * h],
            mountains: landscape(w, h),
        };
        scene.expose();
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.width = w;
        self.sky = night(w, h);
        self.light.resize(w * h, Light::default());
        self.mountains = landscape(w, h);
        self.expose();
    }

    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
        self.expose();
    }

    fn render(&self, c: &mut Canvas) {
        const BITS: [u32; 8] = [1, 8, 2, 16, 4, 32, 64, 128];
        const WISPS: [char; 11] = ['┊', '⠇', '╎', '⡀', '⠘', '┆', ':', '⢸', '⠆', '╎', '⠂'];
        for (i, ((cell, &sky), light)) in c
            .cells
            .iter_mut()
            .zip(&self.sky)
            .zip(&self.light)
            .enumerate()
        {
            *cell = sky;
            let peak = light.lip_peak;
            if light.veil < 0.004 && peak < 0.01 {
                continue;
            }
            let violet = (light.violet + light.lip_violet) / (light.veil + light.lip_weight);
            let tint = mix(0x15ebba, 0xad6df2, violet);
            let pearl = mix(0x94ffe2, 0xe9c0ff, violet);
            let energy = 1. - (-light.veil).exp();
            cell.bg = mix(sky.bg, tint, 0.75 * energy + 0.09 * peak);
            if peak > 0.027 {
                let mut mask = 0x2800;
                for (&dot, bit) in light.hem.iter().zip(BITS) {
                    if dot >= peak * 0.39 {
                        mask |= bit;
                    }
                }
                cell.ch = char::from_u32(mask).unwrap();
                cell.fg = mix(cell.bg, pearl, lerp(0.49 * energy, 1., peak.sqrt()));
            } else if sky.ch == ' ' {
                // Filament glyphs are stationary; the light travels through
                // them continuously instead of re-rolling a dither each frame.
                let x = i % self.width;
                cell.ch = WISPS[(x + (x / 7) * 3) % WISPS.len()];
                cell.fg = mix(cell.bg, pearl, 0.64 * energy);
            } else {
                cell.fg = mix(sky.fg, pearl, energy);
            }
        }
        for &(x, y, color) in &self.mountains {
            c.half(x, y, color);
        }
    }
}
