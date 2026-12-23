use crate::*;

pub const NAME: &str = "Mưa đêm trên cửa kính";
pub const PALETTE: [Color; 5] = [0x0B132B, 0x1C2541, 0x5BC0BE, 0xE0FBFC, 0xFFD166];
const NIGHT: Color = PALETTE[0];
const INDIGO: Color = PALETTE[1];
const JADE: Color = PALETTE[2];
const ICE: Color = PALETTE[3];
const GOLD: Color = PALETTE[4];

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
            let v = y as f32 / h as f32;
            for x in 0..w {
                let u = x as f32 / w as f32;
                let edge = (u - 0.47).abs() * 1.35 + (v - 0.53).abs();
                let haze = smooth(0.36, 0., (v - 0.57).abs());
                let buildings = noise2(u * 11., v * 1.8) * smooth(0.69, 0.47, v);
                let sky = mix(NIGHT, INDIGO, 0.95 - edge * 0.85 + buildings * 0.32);
                let color = mix(sky, JADE, haze * (0.165 - edge * 0.13));
                street.pixels[y * w + x] = mix(color, ICE, rng.unit() * 0.009);
            }
        }

        // Distant windows, two receding rows of lamps and headlights on wet asphalt.
        for _ in 0..(w / 3 + 8) {
            let x = rng.unit();
            let y = rng.range(0.18, 0.64);
            let color = if rng.unit() > 0.72 { GOLD } else { JADE };
            street.light(x, y, rng.range(0.009, 0.038), color, rng.range(0.045, 0.21));
        }
        for i in (0..6).rev() {
            let depth = 0.61_f32.powi(i);
            let r = 0.012 + depth * 0.076;
            street.light(0.435 - depth * 0.31, 0.63 - depth * 0.29, r, GOLD, 0.65);
            street.light(
                0.45 + depth * 0.36,
                0.63 - depth * 0.38,
                r * 1.15,
                JADE,
                0.57,
            );
        }
        for (u, v, r, color, intensity) in [
            (0.02, 0.55, 0.114, JADE, 0.41),
            (0.175, 0.66, 0.043, GOLD, 0.74),
            (0.242, 0.66, 0.04, GOLD, 0.67),
            (0.394, 0.64, 0.019, ICE, 0.44),
            (0.55, 0.65, 0.024, GOLD, 0.72),
            (0.58, 0.65, 0.022, GOLD, 0.64),
            (0.702, 0.697, 0.058, ICE, 0.69),
            (0.807, 0.69, 0.063, ICE, 0.75),
            (0.89, 0.465, 0.074, JADE, 0.73),
            (0.962, 0.43, 0.083, JADE, 0.45),
            (1.02, 0.61, 0.12, GOLD, 0.55),
        ] {
            street.light(u, v, r, color, intensity);
        }
        street
    }

    fn light(&mut self, u: f32, v: f32, size: f32, color: Color, power: f32) {
        let cx = u * self.w as f32;
        let cy = v * self.h as f32;
        let r = (size * (self.h as f32).min(self.w as f32 * 0.73)).max(0.75);
        let left = (cx - 4. * r) as usize;
        let right = self.w.min((cx + 4. * r).ceil() as usize);
        let road = self.h as f32 * 0.73;
        let reflected = power > 0.25;
        let bottom = if reflected {
            self.h
        } else {
            self.h.min((cy + 4. * r).ceil() as usize)
        };
        for y in (cy - 4. * r) as usize..bottom {
            let dy = (y as f32 + 0.5 - cy) / r;
            let t = (y as f32 - road) / (self.h as f32 - road);
            let streak = if reflected && t > 0. {
                smooth(0., 0.1, t) * (1. - t) * (0.26 + 0.09 * noise2(cx, y as f32 * 0.45))
            } else {
                0.
            };
            for x in left..right {
                let dx = (x as f32 + 0.5 - cx) / r;
                let d2 = dx * dx + dy * dy;
                // Slightly raised aperture rim inside the soft circle of confusion.
                let disc = smooth(1.63, 0.52, d2) * (0.64 + d2 * 0.25);
                let halo = (1. / (1. + d2) - 1. / 17.).max(0.);
                let alpha = power * (disc + halo * 0.36 + streak / (1. + dx * dx * 2.));
                let p = &mut self.pixels[y * self.w + x];
                *p = mix(*p, color, alpha);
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
        let light = mix(mix(JADE, ICE, 0.66), local, 0.37);
        if r < 0.81 {
            let ch = if r > 0.57 {
                ':'
            } else if self.y % 2. < 1. {
                '·'
            } else {
                '.'
            };
            let bg = mix(local, NIGHT, self.opacity * r * 0.59);
            c.put(
                self.x as i32,
                (self.y * 0.5) as i32,
                ch,
                mix(bg, light, self.opacity * (0.16 + r)),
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
                let lens = mix(NIGHT, far, 0.25 + 0.65 * sat(1. - d2));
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
        self.arrivals += dt * (3.5 + self.wet.len() as f32 * 0.0032);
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
            let pull = 0.78 + roughness * 0.62 + 0.18 * (self.time * 3. + d.phase).sin();
            let gravity = (h as f32 * 0.21 + 6.) * d.radius() * pull.max(0.09);
            d.vy = lerp(d.vy, gravity.min(45.), 7. * dt);
            let slope = 0.51 * noise2(d.y * 0.13, d.phase) + 0.27 * noise2(d.y * 0.41, d.x * 0.28);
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
                let bg = mix(mix(top, bottom, 0.5), NIGHT, water * 0.44);
                let fg = mix(bg, ICE, water * 0.35);
                let ch = if water > 0.67 {
                    '│'
                } else {
                    ramp(0.07 + water * 0.29)
                };
                c.put(x as i32, y as i32, ch, fg, bg);
            }
        }
        for &drop in &self.drops {
            drop.draw(c, &self.street);
        }
    }
}
