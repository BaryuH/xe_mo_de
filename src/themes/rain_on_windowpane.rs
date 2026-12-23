use crate::*;

pub const NAME: &str = "Mưa đêm trên cửa kính";
pub const PALETTE: [Color; 5] = [0x080f25, 0x213c58, 0xda5526, 0xffb231, 0xffdf9a];
const NIGHT: Color = PALETTE[0];
const INDIGO: Color = PALETTE[1];
const EMBER: Color = PALETTE[2];
const GOLD: Color = PALETTE[3];
const APRICOT: Color = PALETTE[4];
const GLASS: Color = 0x78bdde;
const ICE: Color = 0xe1faff;

// This image lives behind the glass. The drops sample it again through their lenses.
struct Street {
    w: usize,
    h: usize,
    pixels: Vec<Color>,
}

impl Street {
    fn new(w: usize, h: usize) -> Self {
        let mut street = Self {
            w,
            h,
            pixels: vec![NIGHT; w * h],
        };
        let mut rng = Rng::new(0x97c1_26ae_540b);
        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            let haze = smooth(0.51, 0., (v - 0.58).abs());
            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32;
                let edge = (u - 0.46).abs() + 0.63 * (v - 0.49).abs();
                let cloud = 0.11 * noise2(3.2 * u, v * 1.7);
                let sky = mix(NIGHT, INDIGO, 0.93 - edge + cloud);
                street.pixels[y * w + x] = mix(sky, 0xb75b3e, haze * (0.63 - edge));
            }
        }

        // Skyline behind the defocused lights. Keep the canyon at the end
        // of the avenue low and cool, framed by taller buildings on either side.
        let mut u = -0.03;
        while u < 1. {
            let span = rng.range(0.068, 0.142);
            let center: f32 = u + 0.5 * span;
            let roof = (0.49 - (center - 0.47).abs() * 0.75 + rng.range(-0.14, 0.11)).max(0.04);
            let shade = mix(NIGHT, INDIGO, rng.range(0.03, 0.46));
            let left = u * w as f32;
            let right = (u + span) * w as f32;
            let top = roof * h as f32;
            for y in (top - 2.) as usize..(0.68 * h as f32) as usize {
                let opacity =
                    smooth(-1.5, 1.5, y as f32 - top) * smooth(0.69, 0.41, y as f32 / h as f32);
                for x in (left - 1.) as usize..w.min((right + 2.) as usize) {
                    let edge = (x as f32 - left).min(right - x as f32);
                    let p = &mut street.pixels[y * w + x];
                    *p = mix(*p, shade, opacity * smooth(-1.5, 1., edge));
                }
            }
            let mut v = roof + 0.04;
            while v < 0.58 {
                for col in 0..3 {
                    if rng.unit() < 0.51 {
                        let lamp = if rng.unit() > 0.28 { GOLD } else { GLASS };
                        let window = u + (col as f32 + 0.6) * span / 3.2;
                        street.light(window, v, 0.016, lamp, rng.range(0.09, 0.36));
                    }
                }
                v += 0.062;
            }
            u += span + 0.012;
        }

        // Two strings of sodium lamps converge on the vanishing point.
        for i in (0..6).rev() {
            let depth = 0.62_f32.powi(i);
            let r = 0.011 + depth * 0.091;
            street.light(0.46 - depth * 0.335, 0.61 - depth * 0.32, r, GOLD, 0.9);
            street.light(
                0.46 + depth * 0.36,
                0.61 - depth * 0.39,
                r * 1.14,
                0xff8731,
                0.86,
            );
        }
        // Storefronts and paired headlights. The nearest pools of light
        // continue off frame; leave some quiet glass above and between them.
        for (u, v, r, color, power) in [
            (-0.035, 0.56, 0.15, EMBER, 0.87),
            (0.093, 0.57, 0.055, 0xff792a, 0.78),
            (0.214, 0.495, 0.081, EMBER, 0.73),
            (0.304, 0.62, 0.032, 0xff5322, 0.93),
            (0.35, 0.62, 0.03, 0xff6127, 0.84),
            (0.152, 0.694, 0.063, GOLD, 0.88),
            (0.242, 0.687, 0.057, 0xff902b, 0.91),
            (0.404, 0.65, 0.017, APRICOT, 0.83),
            (0.5, 0.652, 0.023, APRICOT, 0.91),
            (0.536, 0.652, 0.021, APRICOT, 0.87),
            (0.628, 0.568, 0.043, 0xff8224, 0.75),
            (0.691, 0.689, 0.069, APRICOT, 0.91),
            (0.802, 0.683, 0.072, GOLD, 0.94),
            (0.84, 0.51, 0.066, EMBER, 0.73),
            (0.942, 0.462, 0.097, GOLD, 0.83),
            (1.025, 0.66, 0.144, 0xff8028, 0.82),
        ] {
            street.light(u, v, r, color, power);
        }
        street
    }

    fn light(&mut self, u: f32, v: f32, size: f32, color: Color, power: f32) {
        let cx = u * self.w as f32;
        let cy = v * self.h as f32;
        let r = (size * (self.h as f32).min(self.w as f32 * 0.73)).max(0.75);
        let left = (cx - 4. * r) as usize;
        let right = self.w.min((cx + 4. * r).ceil() as usize);
        let road = self.h as f32 * (0.665 + 0.105 * (0.63 - v).abs());
        let reflected = power > 0.55;
        let glow = if reflected {
            mix(color, EMBER, 0.55)
        } else {
            color
        };
        let bottom = if reflected {
            self.h
        } else {
            self.h.min((cy + 4. * r).ceil() as usize)
        };
        for y in (cy - 4. * r) as usize..bottom {
            let dy = (y as f32 + 0.5 - cy) / r;
            let t = (y as f32 - road) / (self.h as f32 - road);
            let ripple = if reflected && t > 0. {
                noise2(cx, y as f32 * 0.24)
            } else {
                0.
            };
            let streak = if reflected && t > 0. {
                smooth(0., 0.13, t) * (1. - t * 0.89) * (0.51 + 0.18 * ripple)
            } else {
                0.
            };
            for x in left..right {
                let dx = (x as f32 + 0.5 - cx) / r;
                let d2 = dx * dx + dy * dy;
                // The raised rim is brighter than the defocused centre. The
                // halo and reflection stay orange even around a pale headlight.
                let disc = smooth(1.55, 0.71, d2) * (0.58 + d2 * 0.36);
                let halo = (1. / (1. + d2) - 1. / 17.).max(0.);
                let smear = streak / (1. + 2.6 * (dx + 0.21 * ripple).powi(2));
                let p = &mut self.pixels[y * self.w + x];
                *p = mix(*p, glow, power * (halo * 0.66 + smear));
                *p = mix(*p, color, power * (disc + 0.2 * halo));
            }
        }
    }

    fn sample(&self, x: f32, y: f32) -> Color {
        self.pixels[(y as usize).min(self.h - 1) * self.w + (x as usize).min(self.w - 1)]
    }
}

const BIN: usize = 4;
const EMPTY: usize = usize::MAX;

#[derive(Clone, Copy)]
struct Drop {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    mass: f32,
    phase: f32,
    opacity: f32,
    next: usize,
}

impl Drop {
    // Projected area is proportional to water mass until the contact patch saturates.
    fn radius(self) -> f32 {
        self.mass.sqrt().min(BIN as f32 * 0.5)
    }

    fn absorb(&mut self, other: Self) {
        if other.mass > self.mass {
            self.phase = other.phase;
        }
        self.mass += other.mass;
        let f = other.mass / self.mass;
        self.x = lerp(self.x, other.x, f);
        self.y = lerp(self.y, other.y, f);
        self.vx = lerp(self.vx, other.vx, f);
        self.vy = lerp(self.vy, other.vy, f);
        self.opacity = self.opacity.max(other.opacity);
        if self.mass >= 1. {
            self.vy += 3.5;
        }
    }

    fn draw(self, c: &mut Canvas, street: &Street) {
        let r = self.radius();
        let local = street.sample(self.x, self.y);
        let light = mix(mix(GLASS, ICE, 0.37), local, 0.21);
        if r < 0.81 {
            let ch = if r > 0.61 {
                '°'
            } else if r > 0.46 {
                ':'
            } else if self.y % 2. < 1. {
                '·'
            } else {
                '.'
            };
            // The cool point is on the glass. Don't cut a dark cell-sized
            // rectangle into a defocused lamp for a sub-cell bead.
            let bg = mix(local, NIGHT, self.opacity * r * 0.24);
            c.put(
                self.x as i32,
                (self.y * 0.5) as i32,
                ch,
                mix(bg, mix(light, ICE, 0.45), self.opacity * (0.21 + r)),
                bg,
            );
            return;
        }

        // A falling lens stretches behind the heavy end. Invert the street image
        // across the curved face and concentrate light in a crescent at its foot.
        let speed = sat(self.vy / 33.);
        let ry = r * (1. + speed * 0.77);
        let cy = self.y + r - ry;
        for sy in (cy - ry - 0.5) as i32..=(cy + ry + 0.5) as i32 {
            let v = (sy as f32 + 0.5 - cy) / ry;
            let rx = r * (1. + speed * v * 0.29);
            let cx = self.x + v * self.vx * 0.052;
            for sx in (cx - rx - 0.5) as i32..=(cx + rx + 0.5) as i32 {
                let u = (sx as f32 + 0.5 - cx) / rx;
                let d2 = u * u + v * v;
                let coverage = sat(0.5 + (1. - d2.sqrt()) * r) * self.opacity;
                if coverage <= 0. {
                    continue;
                }
                let far = street.sample(
                    self.x - u * street.w as f32 * 0.21,
                    self.y - v * street.h as f32 * 0.35,
                );
                let lens = mix(NIGHT, far, 0.16 + 0.77 * sat(1. - d2));
                let glint = sat(1. - 3.4 * ((u + 0.38).powi(2) + (v + 0.39).powi(2)));
                let rim = smooth(0.05, 0.68, v) * (1. - 0.45 * u.abs());
                let water = mix(mix(lens, light, rim), ICE, glint);
                c.half(
                    sx,
                    sy,
                    mix(street.sample(sx as f32, sy as f32), water, coverage),
                );
            }
        }
    }
}

pub struct Scene {
    street: Street,
    drops: Vec<Drop>,
    bins: Vec<usize>,
    wet: Vec<f32>,
    rng: Rng,
    arrivals: f32,
    time: f32,
}

impl Scene {
    fn spawn(&mut self, runner: bool, initial: bool) {
        if self.drops.len() == self.drops.capacity() {
            return;
        }
        let x = self.rng.unit() * self.street.w as f32;
        let y = if !initial && runner && self.rng.unit() < 0.68 {
            0.
        } else {
            self.rng.unit() * self.street.h as f32
        };
        let r = if runner {
            self.rng.range(1.03, 1.55)
        } else {
            0.23 + 0.69 * self.rng.unit().powi(2)
        };
        self.drops.push(Drop {
            x,
            y,
            vx: 0.,
            vy: 0.,
            mass: r * r,
            phase: self.rng.phase(),
            opacity: if initial { 1. } else { 0. },
            next: EMPTY,
        });
    }

    fn step(&mut self, dt: f32) {
        self.time += dt;
        self.arrivals += dt * (3. + self.wet.len() as f32 * 0.0028);
        while self.arrivals >= 1. {
            self.arrivals -= 1.;
            let runner = self.rng.unit() < 0.155;
            // Reserve space for runoff even during a long spell of pinned beads.
            if runner || self.drops.len() < self.drops.capacity() * 9 / 10 {
                self.spawn(runner, false);
            }
        }
        let w = self.street.w;
        let h = self.street.h;
        for d in &mut self.drops {
            d.opacity = (d.opacity + dt * 6.).min(1.);
            // Static friction has a higher threshold than sliding friction.
            if d.vy == 0. && d.mass < 1. {
                continue;
            }
            let roughness = noise2(d.x * 0.24, d.y * 0.18 + d.phase);
            let pull = 0.76 + roughness * 0.58 + 0.16 * (self.time * 2.1 + d.phase).sin();
            let gravity = (h as f32 * 0.16 + 5.) * d.radius() * pull.max(0.09);
            d.vy = lerp(d.vy, gravity.min(35.), 5. * dt);
            let slope = 0.39 * noise2(d.y * 0.13, d.phase) + 0.19 * noise2(d.y * 0.41, d.x * 0.28);
            d.vx = lerp(d.vx, slope * d.vy, dt * 12.);
            let dy = d.vy * dt;
            d.x = (d.x + d.vx * dt).clamp(0., w as f32 - 0.01);
            d.y += dy;
            if d.y < h as f32 {
                let row = d.y as usize / 2 * w;
                let center = d.x - 0.5;
                let left = center.floor() as i32;
                for x in [left, left + 1] {
                    if (x as usize) < w {
                        let track = &mut self.wet[row + x as usize];
                        let coverage = 1. - (center - x as f32).abs();
                        *track = track.max(coverage * (0.54 + 0.23 * d.radius()));
                    }
                }
            }
            d.mass -= dy * 0.0035;
            if d.mass < 0.78 {
                d.vy = 0.;
                d.vx = 0.;
            }
        }
        self.drops.retain(|d| d.y < h as f32);
        self.merge();
        if !self.drops.iter().any(|d| d.vy > 0.) {
            self.spawn(true, false);
        }
    }

    fn merge(&mut self) {
        // Linked lists in four-unit bins: a contacting pair is at most one bin apart.
        let cols = self.street.w.div_ceil(BIN);
        let rows = self.street.h.div_ceil(BIN);
        self.bins.fill(EMPTY);
        for i in 0..self.drops.len() {
            let mut d = self.drops[i];
            let bx = d.x as usize / BIN;
            let by = d.y as usize / BIN;
            for y in by.saturating_sub(1)..=(by + 1).min(rows - 1) {
                for x in bx.saturating_sub(1)..=(bx + 1).min(cols - 1) {
                    let mut j = self.bins[y * cols + x];
                    while j != EMPTY {
                        let other = self.drops[j];
                        if other.mass > 0.
                            && (other.x - d.x).powi(2) + (other.y - d.y).powi(2)
                                < (d.radius() + other.radius()).powi(2)
                        {
                            d.absorb(other);
                            self.drops[j].mass = 0.;
                        }
                        j = other.next;
                    }
                }
            }
            let bin = d.y as usize / BIN * cols + d.x as usize / BIN;
            d.next = self.bins[bin];
            self.bins[bin] = i;
            self.drops[i] = d;
        }
        self.drops.retain(|d| d.mass > 0.);
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        let area = w * h;
        let mut scene = Self {
            street: Street::new(w, h * 2),
            drops: Vec::with_capacity(16 + area / 8),
            bins: vec![EMPTY; w.div_ceil(BIN) * (h * 2).div_ceil(BIN)],
            wet: vec![0.; area],
            rng: Rng::new(0x75a7_c0de_58a2),
            arrivals: 0.,
            time: 0.,
        };
        for _ in 0..area / 14 {
            scene.spawn(false, true);
        }
        for _ in 0..2 + w / 24 {
            scene.spawn(true, true);
        }
        scene.update(0.65);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        *self = Self::init(w, h);
    }

    fn update(&mut self, dt: f32) {
        for water in &mut self.wet {
            *water = (*water - dt * 0.19).max(0.);
        }
        let steps = (dt * 60.).ceil() as usize;
        for _ in 0..steps {
            self.step(dt / steps as f32);
        }
    }

    fn render(&self, c: &mut Canvas) {
        let w = self.street.w;
        for (i, &water) in self.wet.iter().enumerate() {
            let x = i % w;
            let y = i / w;
            let top = self.street.pixels[2 * y * w + x];
            let bottom = self.street.pixels[(2 * y + 1) * w + x];
            if water < 0.06 {
                c.block(x as i32, y as i32, top, bottom);
            } else {
                let bg = mix(mix(top, bottom, 0.5), NIGHT, water * 0.28);
                let fg = mix(bg, GLASS, water * 0.58);
                let ch = if water > 0.66 {
                    '│'
                } else if water > 0.39 {
                    '╎'
                } else if water > 0.22 {
                    ':'
                } else {
                    '·'
                };
                c.put(x as i32, y as i32, ch, fg, bg);
            }
        }
        for &drop in &self.drops {
            drop.draw(c, &self.street);
        }
    }
}
