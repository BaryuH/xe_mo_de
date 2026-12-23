use crate::*;

pub const NAME: &str = "Rừng đom đóm đêm hè";
pub const PALETTE: [Color; 5] = [0x040e17, 0x0b3034, 0x226362, 0x94d3b9, 0xffe883];

struct Fly {
    x: f32,
    y: f32,
    depth: f32,
    phase: f32,
    omega: f32,
}

pub struct Scene {
    time: f64,
    grove: Vec<Cell>,
    flies: Vec<Fly>,
}

fn bank(u: f32) -> f32 {
    0.927 - 0.205 * (2. * u - 1.).powi(2)
        + 0.037 * noise2(5.1 * u, 8.)
        + 0.012 * noise2(22. * u, 3.)
}

// Moonlight comes through a break in the canopy, catching the low vapour
// and a much narrower strip of damp grass on the other side of the glade.
fn clearing(c: &mut Canvas) {
    for j in 0..c.h {
        let v = (j as f32 + 0.5) / c.h as f32;
        for i in 0..c.w {
            let u = (i as f32 + 0.5) / c.w as f32;
            let opening = sat(1. - ((u - 0.55) * 1.86).powi(2) - ((v - 0.54) * 1.52).powi(2));
            let fog = noise2(3.5 * u, 5. * v) + 0.31 * noise2(9. * u, 17. * v);
            let ray = u + 0.29 * v;
            let shaft =
                smooth(0.11, 0., (ray - 0.67).abs()) + 0.71 * smooth(0.042, 0., (ray - 0.8).abs());
            let sky = mix(0x071322, 0x276373, opening.powi(2) * (0.92 + 0.12 * fog));
            let horizon = 0.68 + 0.045 * noise2(4. * u, 0.23) + 0.016 * noise2(14. * u, 1.);
            let veil = smooth(0.39, 0., (v - horizon + 0.119).abs());
            let glow = opening.powi(3) * (0.29 * veil + 0.17 * shaft + 0.07 * fog);
            let light = mix(sky, 0xa5e9ce, glow);
            let grass = mix(
                0x092028,
                0x408478,
                opening * smooth(0.92, horizon, v) * (0.81 + 0.14 * fog),
            );
            let floor = smooth(horizon - 0.028, horizon + 0.061, v);
            c.cells[j * c.w + i] = Cell::solid(mix(light, grass, floor));
        }
    }
}

// Broken clumps rather than a continuous ceiling. The leaf edges facing the
// glade take a little blue light; fine punctuation trails off into the air.
fn leaves(c: &mut Canvas, centre: (f32, f32), radii: (f32, f32), shade: Color, edge: Color) {
    let (x, y) = centre;
    let (rx, ry) = radii;
    let x0 = (x - rx * 1.4) as usize;
    let x1 = ((x + rx * 1.4).ceil() as usize).min(c.w);
    let y0 = ((y - ry * 1.4) * 0.5) as usize;
    let y1 = (((y + ry * 1.4) * 0.5).ceil() as usize).min(c.h);
    let side = if x < 0.55 * c.w as f32 { 1. } else { -1. };
    for j in y0..y1 {
        for i in x0..x1 {
            let (px, py) = (i as f32 + 0.5, j as f32 * 2. + 1.);
            let (dx, dy) = ((px - x) / rx, (py - y) / ry);
            let group = noise2(px * 0.14, py * 0.22);
            let grain = noise2(px * 0.67, py * 0.49);
            let mass = 1. - dx * dx - dy * dy + 0.59 * group + 0.37 * grain;
            if mass < -0.26 {
                continue;
            }
            let cell = &mut c.cells[j * c.w + i];
            let rim = smooth(0.93, 0.03, mass) * (0.56 + 0.26 * side * dx + 0.18 * dy);
            let tint = mix(shade, edge, rim + 0.19 * grain);
            if mass > 0. {
                cell.bg = mix(cell.bg, tint, smooth(-0.13, 0.4, mass));
            }
            cell.ch = match grain {
                g if g > 0.36 => {
                    if dx > 0. {
                        '/'
                    } else {
                        '\\'
                    }
                }
                g if g > 0.11 => '*',
                g if g > -0.15 => ':',
                g if g > -0.37 => '\'',
                _ => '.',
            };
            cell.fg = if mass < 0.09 {
                shade
            } else {
                mix(shade, edge, 0.31 + 0.49 * rim + 0.28 * group)
            };
        }
    }
}

type Point = (f32, f32);

fn limb(c: &mut Canvas, a: Point, b: Point, radius: f32, ink: Color) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = (2. * dx.abs().max(dy.abs())).ceil().max(1.) as usize;
    for k in 0..=steps {
        let t = k as f32 / steps as f32;
        let x = a.0 + dx * t;
        let y = a.1 + dy * t;
        let r = radius * (1. - 0.61 * t);
        if r < 0.52 {
            c.dot(x, y, ink);
        } else {
            for j in (y - r).floor() as i32..=(y + r).floor() as i32 {
                for i in (x - r).floor() as i32..=(x + r).floor() as i32 {
                    if (i as f32 + 0.5 - x).powi(2) + (j as f32 + 0.5 - y).powi(2) <= r * r {
                        c.half(i, j, ink);
                    }
                }
            }
        }
    }
}

fn trees(c: &mut Canvas) {
    let (w, h) = (c.w as f32, c.h as f32 * 2.);
    let size = h.min(w * 0.8);
    let mut rng = Rng::new(862146);
    // Distant saplings have soft feet lost in the mist. Leave the brightest
    // air behind the fireflies empty, especially in a narrow terminal.
    for layer in 0..2 {
        let count = if layer == 0 {
            c.w / 7 + 2
        } else {
            c.w / 14 + 2
        };
        for k in 0..count {
            let u = (k as f32 + rng.range(0.13, 0.89)) / count as f32;
            let gap = (u - 0.55).abs();
            if gap < [0.076, 0.21][layer] {
                continue;
            }
            let lean = size * rng.range(-0.13, 0.13);
            let radius = (size * [0.012, 0.022][layer]).max(0.56) * rng.range(0.64, 1.45);
            let phase = rng.phase();
            for j in 0..c.h {
                let v = (j as f32 + 0.5) / c.h as f32;
                let haze = smooth([0.68, 0.8][layer], 0.29, v);
                if haze == 0. {
                    break;
                }
                let centre = w * u + (0.68 - v) * lean + radius * 0.38 * (v * 8. + phase).sin();
                let r = radius * (0.68 + 0.71 * v);
                for i in (centre - r - 0.5) as usize..((centre + r + 0.5).ceil() as usize).min(c.w)
                {
                    let alpha =
                        sat(r + 0.5 - (i as f32 + 0.5 - centre).abs()) * haze * [0.34, 0.77][layer];
                    let cell = &mut c.cells[j * c.w + i];
                    cell.bg = mix(cell.bg, 0x061724, alpha);
                }
            }
        }
    }
    // Hand-placed trunks frame the arch. Each trunk forks twice; an occasional
    // limb breaks out towards the centre instead of following the canopy.
    for (root, lean, girth) in [
        (0.252, -0.087, 0.028),
        (0.774, 0.064, 0.024),
        (0.047, 0.038, 0.041),
        (0.962, -0.056, 0.038),
        (0.133, 0.088, 0.064),
        (0.866, -0.06, 0.051),
    ] {
        let side = if root < 0.5 { 1. } else { -1. };
        let radius = (size * girth).max(0.63);
        let phase = rng.phase();
        let axis =
            |v: f32| w * root + size * lean * (1. - v) + radius * 0.39 * (v * 7. + phase).sin();
        let dark = if girth < 0.031 { 0x0b2430 } else { 0x040e17 };
        for j in 0..c.h {
            let v = (j as f32 + 0.5) / c.h as f32;
            let x = axis(v);
            let r = radius * (0.54 + 0.52 * v + 1.28 * smooth(0.67, 1., v));
            for i in (x - r - 0.5) as usize..((x + r + 0.5).ceil() as usize).min(c.w) {
                let dx = i as f32 + 0.5 - x;
                let coverage = sat(r + 0.5 - dx.abs());
                let grain = noise2(0.48 * dx, 5. * v + phase);
                let rim = smooth(0.07, 1.03, side * dx / r) * (0.61 + 0.31 * grain);
                let bark = mix(dark, 0x225053, 0.63 * rim + 0.11 * grain);
                let cell = &mut c.cells[j * c.w + i];
                cell.bg = mix(cell.bg, bark, coverage);
                cell.ch = if grain > 0.16 {
                    ':'
                } else if grain < -0.24 {
                    '\''
                } else {
                    '|'
                };
                cell.fg = mix(cell.bg, 0x43817a, coverage * (0.095 + 0.61 * rim));
            }
        }
        for k in 0..2 {
            let dir = if k == 0 { side } else { -side };
            let v = rng.range(0.29, 0.51);
            let a = (axis(v), h * v);
            let dx = dir * w * rng.range(0.098, 0.187);
            let dy = h * rng.range(0.141, 0.221);
            let b = (a.0 + dx * 0.41, a.1 - dy * 0.76);
            let tip = (a.0 + dx, a.1 - dy);
            let fork = (b.0 + dx * 0.18, b.1 - dy * 0.89);
            limb(c, a, b, radius * 0.61, dark);
            limb(c, b, tip, radius * 0.31, dark);
            limb(c, b, fork, radius * 0.23, dark);
            leaves(c, tip, (w * 0.088, h * 0.079), dark, 0x28554d);
            leaves(c, fork, (w * 0.12, h * 0.122), dark, 0x204a46);
        }
    }
    for k in 0..7 {
        let u = k as f32 / 6.;
        let v = -0.094 + 0.16 * (2. * u - 1.).abs() + rng.range(-0.038, 0.041);
        leaves(
            c,
            (u * w, v * h),
            (0.162 * w, 0.181 * h),
            0x04131a,
            0x174241,
        );
    }
}

fn undergrowth(c: &mut Canvas) {
    let (w, h) = (c.w as f32, c.h as f32 * 2.);
    let mut rng = Rng::new(472639);
    for i in 0..c.w {
        let u = (i as f32 + 0.5) / w;
        let foot = bank(u);
        for j in (foot * c.h as f32) as usize..c.h {
            let v = (j as f32 + 0.5) / c.h as f32;
            let n = noise2(i as f32 * 0.29, v * 28.);
            let moss = smooth(foot + 0.132, foot, v) * (0.63 + 0.36 * n);
            let bg = mix(0x030e14, 0x16403a, moss);
            let fg = mix(0x0a2021, 0x498269, moss + 0.19 * n);
            c.put(
                i as i32,
                j as i32,
                ramp(0.18 + 0.32 * moss + 0.13 * n),
                fg,
                bg,
            );
        }
        if rng.unit() < 0.57 {
            let y = foot * h;
            let length = h * rng.range(0.016, 0.066);
            c.line(
                i as f32,
                y,
                i as f32 + rng.range(-1.6, 1.6),
                y - length,
                0x215548,
            );
        }
    }
    // Paired leaflets on curving fern stems at the edge of the clearing.
    for u in [0.023, 0.126, 0.228, 0.799, 0.922, 0.983] {
        let foot = (bank(u) + 0.071) * h;
        for dir in [-1., 1.] {
            let len = rng.range(0.117, 0.22) * h.min(w);
            let mut last = (u * w, foot);
            for k in 1..=6 {
                let a = k as f32 / 6.;
                let x = u * w + dir * len * 0.82 * a * a;
                let y = foot - len * (1.6 * a - 0.68 * a * a);
                let color = mix(0x0b302e, 0x49896c, 0.74 * a);
                c.line(last.0, last.1, x, y, color);
                for side in [-1., 1.] {
                    let reach = len * (1.2 - a) * 0.28;
                    c.line(
                        x,
                        y,
                        x + dir * reach * (0.49 + side),
                        y - reach * (1. - side * a),
                        color,
                    );
                }
                last = (x, y);
            }
        }
    }
}

fn mist(c: &mut Canvas, time: f32) {
    for j in c.h / 3..c.h {
        let v = (j as f32 + 0.5) / c.h as f32;
        for i in 0..c.w {
            let cell = &mut c.cells[j * c.w + i];
            // The dark foreground screens the backlit mist.
            let transmission = smooth(19., 71., ((cell.bg >> 8) & 255) as f32);
            if transmission == 0. {
                continue;
            }
            let u = (i as f32 + 0.5) / c.w as f32;
            let curl = noise2(3. * u - time * 0.055, 10. * v);
            let high = 0.565 + 0.054 * (7. * u - time * 0.17).cos();
            let low = 0.736 + 0.043 * (11. * u + time * 0.23).sin();
            let wisp = 0.14 * smooth(0.157, 0., (v - high + 0.033 * curl).abs())
                + 0.22 * smooth(0.099, 0., (v - low + 0.024 * curl).abs());
            let alpha = transmission * wisp * (0.76 + 0.59 * curl);
            cell.bg = mix(cell.bg, 0x99e3ce, alpha);
            if cell.ch != ' ' {
                cell.fg = mix(cell.fg, 0x99e3ce, alpha);
            }
        }
    }
}

impl Fly {
    fn light(&self, c: &mut Canvas, time: f32) {
        let t = time * self.omega;
        let z = self.depth;
        let a = self.phase;
        let (w, h) = (c.w as f32, c.h as f32 * 2.);
        let u = self.x + (0.023 + 0.044 * z) * (t + a).sin() + 0.019 * (1.72 * t - a).cos();
        let v = self.y + (0.032 + 0.057 * z) * (1.29 * t - a).sin() + 0.021 * (2.14 * t + a).cos();
        let (x, y) = (u * w, v * h);
        let phase = 3.81 * t + 2.13 * a + 0.58 * (1.4 * t - a).cos();
        let pulse = (0.5 + 0.5 * phase.sin()).powi(2);
        let power = (0.13 + 0.87 * pulse) * (0.61 + 0.39 * z);
        let radius = 2.5 + h.min(w * 0.84) * (0.029 + 0.092 * z * z);
        let tint = mix(0xe8ff9e, 0xffe481, z);
        let x0 = (x - radius) as usize;
        let x1 = ((x + radius).ceil() as usize).min(c.w);
        let y0 = ((y - radius) * 0.5) as usize;
        let y1 = (((y + radius) * 0.5).ceil() as usize).min(c.h);
        for j in y0..y1 {
            let dy = j as f32 * 2. + 1. - y;
            for i in x0..x1 {
                let dx = i as f32 + 0.5 - x;
                let d2 = dx * dx + dy * dy;
                let falloff = 1. - d2 / (radius * radius);
                if falloff <= 0. {
                    continue;
                }
                let cell = &mut c.cells[j * c.w + i];
                // Light spills over several cells but has a single moving core.
                let bloom = power * falloff.powi(3);
                let hot = bloom / (1. + d2 * 0.79);
                cell.bg = mix(cell.bg, 0xffb63c, bloom * 0.23);
                cell.bg = mix(cell.bg, tint, hot * 0.56);
                if cell.ch != ' ' {
                    cell.fg = mix(cell.fg, tint, 0.43 * bloom + 0.22 * hot);
                }
            }
        }
        if x >= 0. && y >= 0. && x < w && y < h {
            let cell = &mut c.cells[(y as usize / 2) * c.w + x as usize];
            let pin = mix(cell.bg, 0xffffd4, power.sqrt());
            cell.ch = ' ';
            c.dot(x, y, pin);
            if z > 0.6 && power > 0.24 {
                c.dot(x + 0.43, y, pin);
                c.dot(x, y + 0.42, pin);
            }
        }
        // Light grazing the bank pools on the moss below a low-flying insect.
        let foot = bank(u) * h;
        let bounce = smooth(radius * 1.4, 0., (foot - y).abs());
        c.glow(x, foot, radius * 0.69, 0xc7bd53, 0.21 * bounce * power);
    }
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut s = Self {
            time: 0.,
            grove: Vec::new(),
            flies: Vec::new(),
        };
        s.resize(w, h);
        s
    }

    fn resize(&mut self, w: usize, h: usize) {
        let mut c = Canvas::new(w, h, PALETTE);
        if w != 0 && h != 0 {
            clearing(&mut c);
            trees(&mut c);
            undergrowth(&mut c);
        }
        self.grove = c.cells;
        let mut rng = Rng::new(462943);
        self.flies.clear();
        let count = (w * h / 134).clamp(10, 42);
        for k in 0..count {
            self.flies.push(Fly {
                x: 0.084 + 0.832 * (k as f32 + rng.unit()) / count as f32,
                y: 0.206 + 0.626 * rng.unit().sqrt(),
                depth: rng.range(0.17, 1.),
                phase: rng.phase(),
                omega: rng.range(0.24, 0.54),
            });
        }
        self.flies
            .sort_unstable_by(|a, b| a.depth.total_cmp(&b.depth));
    }

    fn update(&mut self, dt: f32) {
        self.time += f64::from(dt);
    }

    fn render(&self, c: &mut Canvas) {
        c.cells.copy_from_slice(&self.grove);
        let t = self.time as f32;
        mist(c, t);
        for fly in &self.flies {
            fly.light(c, t);
        }
    }
}
