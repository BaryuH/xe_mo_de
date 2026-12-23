use crate::*;

pub const NAME: &str = "Sao băng";
pub const PALETTE: [Color; 5] = [0x070920, 0x202656, 0x605696, 0xc69bff, 0xffefff];

struct Star {
    x: f32,
    y: f32,
    phase: f32,
    power: f32,
    tint: Color,
}

pub struct Scene {
    t: f32,
    shore: usize,
    moon: (f32, f32, f32),
    landscape: Vec<Color>,
    stars: Vec<Star>,
}

// Leave a low pass beneath the moon. Smaller spurs break up the snow line.
fn ridge(u: f32) -> f32 {
    const PEAKS: [f32; 21] = [
        0.57, 0.51, 0.58, 0.54, 0.445, 0.535, 0.50, 0.595, 0.62, 0.56, 0.51, 0.59, 0.57, 0.655,
        0.68, 0.705, 0.655, 0.61, 0.54, 0.585, 0.515,
    ];
    let x = sat(u) * 20.;
    let i = (x as usize).min(19);
    lerp(PEAKS[i], PEAKS[i + 1], x - i as f32)
        + 0.021 * noise2(38. * u, 8.)
        + 0.009 * noise2(96. * u, 7.)
}

fn mountain(u: f32, v: f32, crest: f32, slope: f32) -> Color {
    let depth = v - crest;
    let flute = noise2(u * 63. + v * 23., v * 12.) + 0.46 * noise2(u * 139., v * 45.);
    let sun = smooth(-0.55, 0.85, slope + flute * 0.68);
    let snow = smooth(0.63, 0.49, v + 0.049 * flute) * smooth(0.085, 0.0, depth + 0.028 * flute);
    let rock = mix(0x26254e, 0x645f9d, sun);
    let ice = mix(0x6865a0, 0xd1bcf1, sun);
    let haze = smooth(0.54, 0.79, v);
    mix(mix(rock, ice, snow), 0x8778af, haze * 0.76)
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            t: 0.,
            shore: 0,
            moon: (0., 0., 0.),
            landscape: Vec::new(),
            stars: Vec::new(),
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        let width = w as f32;
        let height = 2. * h as f32;
        self.shore = 2 * (h as f32 * 0.78).round() as usize;
        let r = (height * 0.113).min(width * 0.093).max(1.);
        self.moon = (width * 0.755, height * 0.23, r);
        self.landscape.resize(self.shore * w, 0);
        self.stars.clear();
        let mut rng = Rng::new(0x759ab27);
        for x in 0..w {
            let px = x as f32 + 0.5;
            let u = px / width;
            let dx = (px - self.moon.0) / r;
            let crest = ridge(u);
            let slope = (ridge(u + 0.009) - ridge(u - 0.009)) * 29. * (0.755 - u).signum();
            let flank = smooth(0.47, 0., u) + smooth(0.73, 1., u);
            let hills =
                0.755 - 0.138 * flank + noise2(u * 9., 1.3) * 0.05 + noise2(u * 36., 5.) * 0.011;
            let bank =
                0.805 - 0.12 * flank + 0.015 * noise2(u * 14., 4.) - flank * rng.range(0., 0.03);
            for sy in 0..self.shore {
                let py = sy as f32 + 0.5;
                let v = py / height;
                let col = if v >= bank {
                    mix(0x121633, 0x080c22, smooth(bank, 0.79, v))
                } else if v >= hills {
                    mix(0x191e43, 0x384178, smooth(hills, 0.79, v))
                } else if v >= crest {
                    mountain(u, v, crest, slope)
                } else {
                    let dy = (py - self.moon.1) / r;
                    let dist = dx.hypot(dy);
                    let twilight = smooth(0.05, 0.73, v);
                    let mut sky = mix(PALETTE[0], 0x36366f, twilight);
                    sky = mix(sky, 0xde90bf, 0.66 * smooth(0.37, 0.73, v));

                    // A diffuse, split ribbon, with clusters of very fine dust.
                    let gas = noise2(9. * u, 6. * v) + 0.42 * noise2(29. * u, 19. * v);
                    let band = (v + 1.23 * u - 0.583 + 0.065 * gas).abs();
                    let dust = smooth(0.245, 0., band)
                        * (0.74 + 0.26 * gas)
                        * (0.62 + 0.38 * smooth(0., 0.044, band));
                    sky = mix(sky, mix(0x747ad4, 0xc77cab, gas + 0.24), dust * 0.33);
                    if sy % 2 == 0 && py + 2. < crest * height && rng.unit() < 0.102 + dust * 0.42 {
                        let power = rng.unit();
                        self.stars.push(Star {
                            x: x as f32 + rng.unit(),
                            y: sy as f32 + rng.range(0., 2.),
                            phase: rng.phase(),
                            power: if v < 0.4 && rng.unit() > dust {
                                power
                            } else {
                                0.42 * power
                            },
                            tint: mix(0x9dcfff, 0xffd6f3, rng.unit()),
                        });
                    }

                    let halo = 0.17 * smooth(3.9, 0., dist) + 0.29 * smooth(1.78, 0.73, dist);
                    sky = mix(sky, 0xba85ff, halo);
                    let edge = 0.52 / r;
                    let disk = smooth(1. + edge, 1. - edge, dist);
                    let cut = (dx - 0.39).hypot(dy + 0.32);
                    let lit = smooth(0.925 - edge, 0.925 + edge, cut);
                    let pearl = mix(PALETTE[3], PALETTE[4], 0.28 + 0.47 * dist + 0.19 * dy);
                    let earthshine = mix(0x211c4a, 0x554585, dist * dist * 0.74);
                    mix(sky, mix(earthshine, pearl, lit), disk)
                };
                self.landscape[sy * w + x] = col;
            }
        }
    }

    fn update(&mut self, dt: f32) {
        self.t += dt;
    }

    fn render(&self, c: &mut Canvas) {
        let w = c.w as f32;
        let h = c.h as f32 * 2.;
        for y in 0..self.shore / 2 {
            let i = y * 2 * c.w;
            for x in 0..c.w {
                c.block(
                    x as i32,
                    y as i32,
                    self.landscape[i + x],
                    self.landscape[i + c.w + x],
                );
            }
        }
        let (mx, my, r) = self.moon;
        for star in &self.stars {
            let x = if star.power > 0.42 {
                (star.x - self.t * w * 0.0018).rem_euclid(w)
            } else {
                star.x
            };
            let y = star.y;
            if (x - mx).hypot(y - my) < r + 1.3 {
                continue;
            }
            let flicker = (star.phase + self.t * (1.3 + 0.67 * star.phase)).sin();
            let light = (0.21 + 0.68 * star.power) * (0.85 + 0.28 * flicker);
            let col = mix(0x32295c, star.tint, light);
            if star.power > 0.936 {
                c.glow(x, y, 2.7, star.tint, light * 0.14);
                c.ink(x as i32, (y * 0.5) as i32, '+', col);
            } else {
                c.dot(x, y, col);
            }
        }
        self.meteors(c, w, h);

        // Compress the inverted ridges vertically. Small changes in surface slope
        // break the moon path into fragments, broader towards the viewer.
        let water_height = h - self.shore as f32;
        let stride = c.w;
        let lake = |x: usize, row: usize| {
            let z = (row as f32 + 0.5) / water_height;
            let px = x as f32 + 0.5;
            let u = px / w;
            let a = noise2(12. * u - self.t * 0.28, row as f32 * 1.29 + self.t * 0.31);
            let b = (u * 41. + row as f32 * 8.32 + self.t * 1.18).sin();
            let ripple = 0.75 * a + 0.25 * b;
            let y = (self.shore as f32
                - 1.
                - (row as f32 * 1.31 + ripple * (1. + z) * h * 0.021).max(0.))
                as usize;
            let mirror = self.landscape[y * stride + x];
            let base = mix(0x090d2a, mirror, 0.52 - 0.31 * z + ripple * 0.1);
            let offset = (px - mx + r * (0.44 + z) * ripple).abs() / r;
            let beam = smooth(1.18 + z, 0., offset);
            let flash = smooth(0.34 + 0.31 * z, 0., offset) * smooth(-0.31, 0.48, a + b * 0.52);
            let violet = mix(base, 0x9872e1, beam * (0.34 + 0.2 * ripple));
            mix(violet, 0xffebff, flash * (0.96 - 0.37 * z))
        };
        for y in self.shore / 2..c.h {
            let row = y * 2 - self.shore;
            for x in 0..c.w {
                c.block(x as i32, y as i32, lake(x, row), lake(x, row + 1));
            }
        }
    }
}

impl Scene {
    fn meteors(&self, c: &mut Canvas, w: f32, h: f32) {
        // Start time, duration, endpoints and peak brilliance. The close pair
        // follows a shared radiant, with a fainter fragment arriving late.
        for (start, duration, x0, y0, x1, y1, power) in [
            (0., 1.38, 0.59, -0.03, 0.237, 0.395, 1.),
            (1.82, 1.08, 0.4, 0.09, 0.13, 0.303, 0.74),
            (3.19, 1.52, 0.67, 0.01, 0.395, 0.431, 0.94),
            (3.52, 0.97, 0.578, 0.07, 0.39, 0.346, 0.55),
            (5.31, 1.15, 1.025, 0.02, 0.866, 0.416, 0.83),
            (6.86, 1.59, 0.502, -0.02, 0.048, 0.384, 1.),
            (8.97, 1.24, 0.63, 0.153, 0.325, 0.367, 0.78),
        ] {
            let p = (self.t + 0.83 - start).rem_euclid(10.7) / duration;
            let tail = 0.29 + 0.21 * power;
            if p > 1. + tail {
                continue;
            }
            let dx = (x1 - x0) * w;
            let dy = (y1 - y0) * h;
            let length = dx.hypot(dy);
            let steps = (length * tail * 2.7).ceil().max(1.) as usize;
            let tint = mix(0xc198ff, 0x85dcff, 0.5 + 0.5 * start.sin());
            let intensity = |q: f32| power * smooth(0., 0.135, q) * smooth(1., 0.71, q);
            let x = x0 * w + dx * p;
            let y = y0 * h + dy * p;
            c.glow(x, y, (h * 0.083).max(3.), tint, 0.39 * intensity(p));
            for i in (0..=steps).rev() {
                let age = i as f32 / steps as f32;
                let q = p - age * tail;
                let brightness = intensity(q) * (1. - age).powi(2);
                if brightness < 0.029 {
                    continue;
                }
                let sx = x0 * w + dx * q;
                let sy = y0 * h + dy * q;
                if age > 0.15 && power > 0.8 {
                    let drift = age * (1.7 + 0.84 * (q * 33. + p * 4.).sin());
                    c.dot(sx, sy + drift, mix(0x403568, tint, brightness * 0.55));
                }
                let hue = mix(tint, 0xfff7ff, smooth(0.42, 0., age));
                c.dot(sx, sy, mix(0x302e62, hue, brightness));
            }
            let flare = intensity(p);
            if flare > 0.32 {
                let size = flare * (h * 0.017).clamp(0.68, 1.45);
                let ice = mix(tint, 0xffffff, flare);
                c.line(x - size, y, x + size, y, ice);
                c.line(x, y - size, x, y + size, ice);
                c.glow(x, y, 2.2, 0xffedff, 0.52 * flare);
            }
        }
    }
}
