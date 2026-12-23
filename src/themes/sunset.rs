use crate::*;

pub const NAME: &str = "Hoàng hôn";
pub const PALETTE: [Color; 5] = [0x090f32, 0x303570, 0x9a467c, 0xff745b, 0xffebae];

struct Star {
    x: i32,
    y: i32,
    phase: f32,
    sky: Color,
}

pub struct Scene {
    sky: Vec<Cell>,
    stars: Vec<Star>,
    horizon: usize,
    radius: f32,
    time: f32,
}

const SUN_X: f32 = 0.56;

// Two overlapping headlands. The far shore catches the orange light, the
// nearer one is almost in silhouette. Leave the water under the sun open.
fn coast(u: f32, altitude: f32, height: f32, mut sky: Color) -> Color {
    let left = u < SUN_X;
    let x = if left { u } else { 1. - u };
    let seed = if left { 1.3 } else { 7.6 };
    for (reach, rise, shadow, rim) in [
        (if left { 0.39 } else { 0.26 }, 0.24, 0x50315c, 0xd8666e),
        (if left { 0.245 } else { 0.17 }, 0.35, 0x100f32, 0x68416e),
    ] {
        if x >= reach {
            continue;
        }
        let slope = 1. - x / reach;
        let ridge = 0.78
            + 0.24 * noise2(x * 9., seed + reach)
            + 0.09 * noise2(x * 36., seed)
            + 0.045 * noise2(x * 96., seed);
        let depth = (rise * slope.sqrt() * ridge - altitude) * height;
        let rock = mix(
            shadow,
            rim,
            0.48 * smooth(1.45, 0., depth) + 0.25 * (1. - slope),
        );
        sky = mix(sky, rock, depth + 0.5);
    }
    sky
}

fn skyline(w: usize, rows: usize, radius: f32, stars: &mut Vec<Star>) -> Vec<Cell> {
    let mut c = Canvas::new(w, rows, PALETTE);
    let h = (rows * 2) as f32;
    let cx = w as f32 * SUN_X;
    let cy = h - 0.86 * radius;
    let dusk = Palette::new([0x0d143c, 0x3d3270, 0x944678, 0xe66469, 0xffac71]);
    let disc = Palette::new([0xfff6cc, 0xffdf9e, 0xffb27b, 0xff835e, 0xff535b]);
    for sy in 0..rows * 2 {
        let y = sy as f32 + 0.5;
        let v = y / h;
        let dy = (y - cy) / radius;
        let base = dusk.at(v);
        let sun = disc.at((dy + 1.) * 0.54);
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let dx = (x as f32 + 0.5 - cx) / radius;
            let distance = (dx * dx + dy * dy).sqrt();
            let halo = smooth(3.25, 0.62, distance);
            let mut sky = mix(base, 0xff744c, halo * 0.64);
            sky = mix(sky, 0xffbd70, smooth(1.7, 0.85, distance) * 0.64);
            // Translucent, long wind-torn clouds with a lit lower edge.
            let cloud = noise2(3.8 * u, v * 8.7) + 0.32 * noise2(11. * u, v * 19.);
            let opacity = smooth(0.14, 0.7, cloud)
                * smooth(0.08, 0.32, v)
                * smooth(1., 0.8, v)
                * smooth(0.98, 2., distance);
            let ink = mix(0xff9b80, 0x572856, smooth(0.15, 0.65, cloud));
            sky = mix(sky, ink, 0.54 * opacity);
            sky = mix(sky, sun, radius * (1. - distance) + 0.5);
            if v > 0.55 {
                sky = coast(u, 1. - v, h, sky);
            }
            c.half(x as i32, sy as i32, sky);
        }
    }

    // Fine broken strokes of cirrus, and a few early stars in the blue.
    let mut rng = Rng::new(0x71e5_e9d2);
    stars.clear();
    for y in 0..rows {
        let v = (y as f32 + 0.5) / rows as f32;
        for x in 0..w {
            let cell = &mut c.cells[y * w + x];
            let u = (x as f32 + 0.5) / w as f32;
            let bg = if cell.ch == ' ' {
                cell.bg
            } else {
                mix(cell.bg, cell.fg, 0.5)
            };
            if v < 0.32 && rng.unit() < 0.043 {
                stars.push(Star {
                    x: x as i32,
                    y: y as i32,
                    phase: rng.phase(),
                    sky: bg,
                });
            } else if (0.23..0.71).contains(&v) && (u - SUN_X).abs() * w as f32 > 1.27 * radius {
                let streak = noise2(u * 5.3, 2.3 * y as f32);
                if streak > 0.48 {
                    let ch = if streak > 0.73 {
                        '─'
                    } else if streak > 0.57 {
                        '-'
                    } else {
                        '·'
                    };
                    *cell = Cell {
                        ch,
                        fg: mix(bg, 0xffba90, 0.39),
                        bg,
                    };
                }
            }
        }
    }
    c.cells
}

impl Scene {
    fn ocean(&self, c: &mut Canvas) {
        let t = self.time;
        let w = c.w as f32;
        let height = (c.h - self.horizon) as f32;
        let cx = SUN_X * w;
        for row in self.horizon..c.h {
            let y = (row - self.horizon) as f32 + 0.5;
            let z = y / height;
            // Log projection packs the wave fronts near the horizon. Their
            // phase advances continuously towards us, never snapping by row.
            let depth = (1. + 3.6 * z).ln() * height;
            let phase = depth * 1.27 - t * 1.24;
            let haze = smooth(0.54, 0., z);
            let sea = mix(0x090f32, 0x383469, (1. - z).powi(2));
            let sea = mix(sea, 0xce6276, haze * 0.72);
            let path = self.radius * (1.04 + z * 0.92);
            let wander = noise2(depth, t * 0.23) * path * (0.09 + z * 0.37);
            let gold = mix(0xffefbb, 0xff945c, z);
            for x in 0..c.w {
                let dx = x as f32 + 0.5 - cx;
                let u = dx / (6. + z * 14.);
                let swell = noise2(u * 0.57 - 0.08 * t, depth * 0.22 - 0.22 * t);
                let breaker = (phase + 1.6 * swell + 0.64 * (u * 2. + t * 0.5).sin()).sin();
                let chop = noise2(1.7 * u + 0.18 * t, depth * 1.14 - 0.38 * t);
                let wave = breaker * 0.68 + chop * 0.55;
                let crest = smooth(0.21, 0.95, wave);
                let trough = smooth(0.15, -0.82, wave);
                let shade = smooth(0.3, 0.5, (x as f32 / w - 0.5).abs()) * haze;
                let mut bg = mix(sea, 0x080c27, 0.53 * trough + 0.71 * shade);
                bg = mix(bg, 0x426698, crest * (0.55 - 0.29 * haze));

                // Each facet catches a different part of the disc. A dimmer
                // rose glow continues across the dark gaps in its reflection.
                let across = (dx - wander).abs() / path;
                let glow = smooth(2.45, 0., across) * (0.72 - 0.46 * z);
                let facet = 0.68 * wave + 0.6 * chop + 0.23 * swell;
                let beam = smooth(1.26, 0.12, across - 0.34 * chop);
                let flash = beam * smooth(-0.25 - 0.49 * haze, 0.63, facet + 0.25 * haze);
                bg = mix(bg, 0xf05665, glow * (0.82 - 0.54 * trough));
                bg = mix(bg, 0xff8650, flash * 0.88);
                let (ch, fg) = if flash > 0.16 {
                    let ch = if flash > 0.8 {
                        '━'
                    } else if chop > 0.32 {
                        '='
                    } else if flash > 0.42 {
                        '─'
                    } else {
                        '~'
                    };
                    (ch, mix(0xff8967, gold, flash * 1.4))
                } else if wave > 0.26 || chop > 0.42 {
                    let ch = if wave > 0.76 {
                        '≈'
                    } else if wave > 0.53 {
                        '~'
                    } else if chop > 0.48 {
                        '-'
                    } else {
                        '·'
                    };
                    let foam = mix(0x7b99cd, 0xffaca2, sat(glow * 1.75 + haze * 0.62));
                    (ch, mix(bg, foam, 0.37 + 0.46 * crest))
                } else if wave < -0.53 {
                    ('_', mix(bg, 0x6863aa, 0.39 * trough))
                } else {
                    (' ', 0)
                };
                c.put(x as i32, row as i32, ch, fg, bg);
            }
        }
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            sky: vec![],
            stars: vec![],
            horizon: 0,
            radius: 0.,
            time: 0.,
        };
        scene.resize(w, h);
        scene
    }
    fn resize(&mut self, w: usize, h: usize) {
        self.horizon = (h as f32 * 0.54).round() as usize;
        self.radius = (self.horizon as f32 * 0.55).min(w as f32 * 0.16).max(1.);
        self.sky = skyline(w, self.horizon, self.radius, &mut self.stars);
    }
    fn update(&mut self, dt: f32) {
        self.time += dt;
    }
    fn render(&self, c: &mut Canvas) {
        c.cells[..self.sky.len()].copy_from_slice(&self.sky);
        for star in &self.stars {
            let pulse = 0.63 + 0.28 * (self.time * 1.35 + star.phase).sin();
            let ch = if star.phase > 5.55 { '+' } else { '·' };
            c.put(star.x, star.y, ch, mix(star.sky, 0xffdfcb, pulse), star.sky);
        }
        self.ocean(c);
    }
}
