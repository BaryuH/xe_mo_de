use crate::*;
use std::f32::consts::{PI, TAU};

pub const NAME: &str = "Đồng hồ cát tinh vân (Kiêm Pomodoro)";
pub const PALETTE: [Color; 5] = [0x0D1117, 0x1F2933, 0x64748B, 0xE2B714, 0xFEF9C3];
// The simulation lattice is independent of terminal size. A diagonal step falls
// 1/120 of the bulb height per 0.62/52 horizontally (about 35 degrees).
const SIDE: usize = 52;
const N: usize = 2 * SIDE + 1;
const L: usize = 120;
const ROWS: usize = 2 * L + 1;
const STEP: f64 = 1. / 192.;
const TURN: f64 = 2.4;
fn radius(y: f32) -> f32 {
    0.62 * smooth(0., 0.99, y) + 0.012 * (1. - y)
}
fn width(j: usize) -> usize {
    (radius(j.abs_diff(L) as f32 / L as f32) * SIDE as f32 / 0.62).floor() as usize
}

pub struct Scene {
    background: Vec<Cell>,
    stars: Vec<(f32, f32, f32)>,
    sand: Vec<u8>,
    widths: [usize; ROWS],
    total: usize,
    passed: usize,
    age: f64,
    lag: f64,
    rest: bool,
    flip: bool,
    odd: bool,
}
impl Scene {
    fn period(&self) -> f64 {
        if self.rest { 300. } else { 1500. }
    }
    fn tick(&mut self) {
        self.age += STEP;
        let period = self.period();
        if self.age >= period + TURN {
            // Rotate the actual grain distribution into the next interval.
            self.sand.reverse();
            self.rest = !self.rest;
            self.age -= period + TURN;
            self.passed = 0;
            self.flip = false;
        }
        if self.age >= period + 0.68 {
            self.flip = true;
            return;
        }
        let quota = (self.total as f64 * self.age / period).ceil() as usize;
        self.odd = !self.odd;
        for j in (0..ROWS - 1).rev() {
            if j == L && self.passed >= quota {
                continue;
            }
            let w = self.widths[j];
            let below = self.widths[j + 1];
            // Alternating diagonal preference cancels lattice drift. Bottom-up
            // visits allow any grain to move at most one step this tick.
            for i in SIDE - w..=SIDE + w {
                let k = j * N + i;
                if self.sand[k] == 0 {
                    continue;
                }
                let mut to = None;
                if i.abs_diff(SIDE) <= below && self.sand[k + N] == 0 {
                    to = Some(k + N)
                } else {
                    let left =
                        i > SIDE - below && i - 1 <= SIDE + below && self.sand[k + N - 1] == 0;
                    let right =
                        i < SIDE + below && i + 1 >= SIDE - below && self.sand[k + N + 1] == 0;
                    if left && (!right || self.odd) {
                        to = Some(k + N - 1)
                    } else if right {
                        to = Some(k + N + 1)
                    }
                }
                if let Some(dst) = to {
                    self.sand[dst] = self.sand[k];
                    self.sand[k] = 0;
                    if j == L {
                        self.passed += 1;
                        if self.passed >= quota {
                            break;
                        }
                    }
                }
            }
        }
    }
}
impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut sand = vec![0; N * ROWS];
        let widths = std::array::from_fn(width);
        let mut total = 0;
        let mut rng = Rng::new(72674);
        for j in L / 5..=L {
            let r = widths[j];
            for i in SIDE - r..=SIDE + r {
                sand[j * N + i] = 1 + (rng.unit() * 242.) as u8;
                total += 1;
            }
        }
        let mut s = Self {
            background: vec![],
            stars: vec![],
            sand,
            widths,
            total,
            passed: 0,
            age: 0.,
            lag: 0.,
            rest: false,
            flip: false,
            odd: false,
        };
        s.resize(w, h);
        s
    }
    fn resize(&mut self, w: usize, h: usize) {
        let mut c = Canvas::new(w, h, PALETTE);
        let mut rng = Rng::new(612376);
        self.stars.clear();
        for j in 0..h {
            for i in 0..w {
                let u = i as f32 / w as f32;
                let v = j as f32 / h as f32;
                let d = v - 0.71 + u * 0.56 + 0.17 * noise2(u * 3., v * 2.);
                let n = 0.18 + 0.09 * noise2(u * 5., v * 4.) + 0.05 * noise2(u * 19., v * 8.);
                c.bg(i as i32, j as i32, c.p(0.025 + n * (-14. * d * d).exp()));
            }
        }
        for _ in 0..(w * h / 34).max(12) {
            self.stars.push((
                rng.range(0., w as f32),
                rng.range(0., h as f32 * 2.),
                rng.phase(),
            ))
        }
        self.background = c.cells;
    }
    fn update(&mut self, dt: f32) {
        self.lag += dt as f64;
        while self.lag >= STEP {
            self.tick();
            self.lag -= STEP;
        }
    }
    fn render(&self, c: &mut Canvas) {
        c.cells.copy_from_slice(&self.background);
        let t = self.age as f32;
        let cx = c.w as f32 * 0.50;
        let cy = c.h as f32;
        let size = (cy * 0.78).min(cx * 0.77);
        let turn = if self.flip {
            smooth(0.68, TURN as f32, (self.age - self.period()) as f32)
        } else {
            0.
        };
        let (sin, cos) = (turn * PI).sin_cos();
        let point = |x: f32, y: f32| {
            (
                cx + size * (x * cos - y * sin),
                cy + size * (x * sin + y * cos),
            )
        };
        for &(x, y, phase) in &self.stars {
            let x = x + (phase * 0.62 + 1.) * (t * 0.185 + phase).sin();
            let y = y + 0.94 * (t * 0.092 + phase).cos();
            if (x - cx).abs() < size * 0.72 && (y - cy).abs() < size * 1.1 {
                continue;
            }
            let lum = 0.42 + 0.19 * (t * (0.51 + phase * 0.18) + phase).cos();
            if phase > TAU - 0.34 {
                c.ink(x as i32, (y * 0.5) as i32, '+', c.p(lum + 0.17))
            } else {
                c.dot(x, y, c.p(lum))
            }
        }
        c.glow(
            cx,
            cy,
            size * 0.52,
            c.p(0.69),
            0.15 + 0.05 * (t * 2.9).sin(),
        );
        // A moving specular thread marks the stream even on a 15-row display.
        let apex = (L + 2..2 * L)
            .rev()
            .take_while(|&j| self.sand[j * N + SIDE] != 0)
            .last()
            .unwrap_or(2 * L);
        let pile_top = apex as f32 / L as f32 - 1.;
        if !self.flip && self.passed < self.total {
            let y1 = cy + pile_top * size;
            c.line(cx, cy, cx, y1, c.p(0.44 + 0.046 * (3. * t).sin()));
            c.glow(
                cx,
                y1,
                size * 0.24,
                c.p(0.88),
                0.23 + 0.061 * (5. * t).sin(),
            );
        }
        for j in 0..ROWS {
            let v = j as f32 / L as f32 - 1.;
            let r = self.widths[j];
            let base = j * N;
            for i in SIDE - r..=SIDE + r {
                let grain = self.sand[base + i];
                if grain == 0 {
                    continue;
                }
                let u = (i as f32 - SIDE as f32) * 0.62 / SIDE as f32;
                let (x, y) = point(u, v);
                let glitter = grain as f32 / 255.;
                let falling = j > L && j < 2 * L && self.sand[base + i + N] == 0;
                let surface = j == 0 || self.sand[base + i - N] == 0;
                let k = if falling {
                    let tail = (y - size * 0.082).max(cy);
                    c.line(x, tail, x, y, c.p(0.86));
                    c.glow(x, y, 1.9, c.p(0.86), 0.34);
                    1.
                } else if surface {
                    0.88 + 0.12 * glitter
                } else {
                    0.67 + 0.14 * glitter - 0.12 * u + 0.046 * (j as f32 * 0.15 + t * 0.91).sin()
                };
                c.dot(x, y, c.p(k));
            }
        }
        for side in [-1., 1.] {
            for k in 0..=(size * 4.) as i32 {
                let v = k as f32 / (2. * size) - 1.;
                let u = side * (radius(v.abs()) + 0.046);
                let (x, y) = point(u, v);
                let light = 0.62
                    + 0.26
                        * (v * 4.1 + 0.54 * side + 0.16 * (t * 0.64).sin())
                            .sin()
                            .powi(4);
                c.dot(x, y, c.p(light));
                if v.abs() > 0.46 && v.abs() < 0.83 {
                    let (x, y) = point(u - 0.074 * side, v);
                    c.dot(x, y, c.p(0.43));
                }
            }
            let (a, b) = point(-0.78, 1.04 * side);
            let (x, y) = point(0.78, 1.04 * side);
            c.line(a, b, x, y, c.p(0.87));
            let (a, b) = point(-0.73, 1.10 * side);
            let (x, y) = point(0.73, 1.10 * side);
            c.line(a, b, x, y, c.p(0.57));
            for end in [-1., 1.] {
                let (x, y) = point(end * 0.76, 1.04 * side);
                c.glow(x, y, 2.1, c.p(0.86), 0.38);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sand_survives_both_turns_and_resize() {
        let mut s = Scene::init(40, 15);
        for period in [1500., 300.] {
            assert_eq!(s.period(), period);
            // Start with a settled lower chamber to exercise the turn itself.
            if s.sand[..L * N].iter().any(|v| *v != 0) {
                s.sand.reverse()
            }
            s.passed = s.total;
            s.age = period - 0.05;
            s.update(1.0);
            assert!(s.flip);
            s.resize(180, 50);
            s.update(1.6);
            assert!(!s.flip);
            assert_eq!(s.sand.iter().filter(|&&v| v != 0).count(), s.total);
            assert!(s.sand[..L * N].iter().filter(|&&v| v != 0).count() > s.total / 2);
        }
    }
}
