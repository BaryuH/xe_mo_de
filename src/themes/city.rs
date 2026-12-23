use crate::*;

pub const NAME: &str = "Phố đêm";
const INK: Color = 0x080b21;
const IRIS: Color = 0x463280;
const LILAC: Color = 0xb399ff;
const ROSE: Color = 0xff489c;
const ICE: Color = 0x61efff;
pub const PALETTE: [Color; 5] = [INK, IRIS, LILAC, ROSE, ICE];

pub struct Scene {
    time: f64,
}

fn sky(c: &mut Canvas, shore: i32) {
    let w = c.w as f32;
    for y in 0..shore {
        let v = y as f32 / shore as f32;
        for x in 0..c.w {
            let u = x as f32 / w;
            let cloud = noise2(u * 4.3, v * 9.0) + 0.4 * noise2(u * 9.0, v * 24.0);
            let haze = smooth(0.05, 1.08, v + cloud * 0.065);
            let glow = 1.0 - smooth(0.0, 0.42, (u - 0.48).abs());
            let dusk = mix(0x523d99, 0xfd679e, glow * v);
            let night = mix(INK, 0x222559, 0.32 + 0.18 * cloud + v * 0.55);
            c.bg(x as i32, y, mix(night, dusk, haze));
        }
    }
    // Harbour fog separates the two banks of distant, almost monochrome towers.
    let mut rng = Rng::new(0x405c17);
    for layer in 0..2 {
        let mut x = -2;
        while x < c.w as i32 {
            let wide = rng.range(2.0, 3.0 + shore as f32 * 0.19) as i32;
            let u = (x + wide / 2) as f32 / w;
            let skyline = 0.2 + 0.64 * (u - 0.48).abs();
            let height =
                (shore as f32 * (skyline + rng.range(-0.08, 0.2) - layer as f32 * 0.1)) as i32;
            let roof = shore - height;
            let tint = mix(
                0x354588,
                0xd466a2,
                1.0 - smooth(0.0, 0.45, (u - 0.48).abs()),
            );
            let glass = mix(tint, 0x101638, rng.range(0.22, 0.45) + layer as f32 * 0.32);
            for y in roof..shore {
                let wall = mix(glass, tint, 0.35 * (y - roof) as f32 / height as f32);
                for i in 0..wide {
                    let mut color = wall;
                    if i == 0 {
                        color = mix(wall, INK, 0.18);
                    }
                    c.bg(x + i, y, color);
                    if rng.unit() < 0.23 {
                        c.ink(
                            x + i,
                            y,
                            if layer == 0 { '.' } else { ':' },
                            mix(color, LILAC, rng.range(0.14, 0.55)),
                        );
                    }
                }
            }
            x += wide + (rng.unit() * 2.0) as i32;
        }
    }
}

fn beacon(c: &mut Canvas, x: f32, y: f32, t: f32) {
    let flash = smooth(0.3, 1.0, (t * 2.9 + x).sin());
    c.glow(x, y, 4.3, ROSE, 0.1 + flash * 0.38);
    c.dot(x, y, mix(ROSE, 0xffefcc, flash));
}

// Open lattice observation tower, with a pair of stacked, illuminated decks.
fn needle(c: &mut Canvas, shore: i32, t: f32) {
    let x = (c.w as f32 * 0.32).floor();
    let h = (shore * 2) as f32;
    let y = (h * 0.39).floor();
    let r = (0.08 * h).clamp(1.5, 5.0);
    for side in [-1.0, 1.0] {
        c.line(x, y, x + side * r, h - 1.0, 0x221b50);
        c.line(x, y, x + side * r * 0.5, h - 1.0, 0xcd73c3);
    }
    for i in 0..5 {
        let a = i as f32 / 5.0;
        let b = a + 0.2;
        let side = if i % 2 == 0 { r } else { -r };
        c.line(
            x + side * a,
            lerp(y, h, a),
            x - side * b,
            lerp(y, h, b),
            0x8e4a90,
        );
    }
    let top = (0.11 * h).floor();
    c.line(x, top, x, y, 0xe293cf);
    c.line(x - 0.5, y - r, x + 0.5, y - r, ICE);
    for (offset, size, color) in [(0, r, ROSE), (r as i32 + 1, r * 0.72, LILAC)] {
        let sy = y as i32 + offset;
        for dx in -(size as i32)..=size as i32 {
            c.half(x as i32 + dx, sy, color);
            c.half(x as i32 + dx, sy + 1, 0x301b47);
        }
        c.glow(x, sy as f32, r * 2.3, color, 0.34);
    }
    beacon(c, x, top, t);
}

struct Tower {
    x: i32,
    width: i32,
    roof: i32,
    neon: Color,
}

impl Tower {
    fn paint(&self, c: &mut Canvas, shore: i32, t: f32, rng: &mut Rng) {
        let Self {
            x,
            width,
            roof,
            neon,
        } = *self;
        let h = shore - roof;
        let side = (width / 4).max(1);
        let style = (rng.unit() * 3.0) as i32;
        let glass = mix(INK, neon, rng.range(0.05, 0.14));
        for j in 0..h {
            let y = roof + j;
            let tint = j as f32 / h as f32;
            let face = mix(glass, 0x412663, tint * tint * 0.41);
            let strip = rng.unit() < 0.21;
            for i in 0..width {
                let panel = if i < side { mix(INK, face, 0.35) } else { face };
                c.bg(x + i, y, panel);
                if i == side && h > 5 && j < h * 3 / 4 {
                    c.ink(x + i, y, '│', mix(neon, face, tint + 0.1));
                } else if i > side && (style == 1 || (i - side) % 2 == 1) {
                    let light = rng.unit();
                    let intensity = if light < 0.13 {
                        let phase = (t * 1.6 + rng.phase()).sin();
                        0.16 + 0.8 * smooth(-0.65, 0.65, phase)
                    } else if strip || light > 0.64 {
                        rng.range(0.35, 0.84)
                    } else {
                        0.1
                    };
                    let lamp = if light > 0.94 { 0xffc694 } else { neon };
                    let ch = match style {
                        0 => ':',
                        1 => '━',
                        _ => '▪',
                    };
                    c.ink(x + i, y, ch, mix(panel, lamp, intensity));
                }
            }
        }
        let middle = x + width / 2;
        let sy = roof * 2;
        if h * 2 > shore {
            // Setback crown above a long illuminated corner mullion.
            let cap = (h / 5).max(1);
            for j in 1..=cap {
                let inset = 1 + j * (width / 4) / cap;
                for i in inset..width - inset {
                    let color = if i == inset || i == width - inset - 1 {
                        neon
                    } else {
                        glass
                    };
                    c.block(x + i, roof - j, color, mix(color, INK, 0.42));
                }
            }
            let tip = (sy - cap * 2 - h / 3).max(1) as f32;
            c.line(
                middle as f32,
                tip,
                middle as f32,
                (sy - cap * 2) as f32,
                LILAC,
            );
            beacon(c, middle as f32, tip, t);
        } else if h >= 4 {
            c.half(middle, sy - 1, glass);
            c.half(middle - 1, sy - 1, glass);
        }
        for i in 0..width {
            c.half(x + i, sy, if i < side { scale(neon, 0.42) } else { neon });
        }
        c.glow(middle as f32, sy as f32, width as f32 * 0.85, neon, 0.23);
    }
}

fn skyline(c: &mut Canvas, shore: i32, t: f32) {
    let mut rng = Rng::new(0x6529c1a);
    let w = c.w as f32;
    let unit = w.min(shore as f32 * 6.0);
    for (u, height, span, neon) in [
        (0.02, 0.45, 0.085, LILAC),
        (0.14, 0.59, 0.085, ROSE),
        (0.22, 0.4, 0.063, ICE),
        (0.60, 0.36, 0.06, LILAC),
        (0.82, 0.51, 0.074, ROSE),
        (0.71, 0.68, 0.093, ICE),
        (0.96, 0.44, 0.095, LILAC),
    ] {
        let width = (unit * span).round().max(4.0) as i32;
        let x = (w * u) as i32 - width / 2;
        let roof = (shore as f32 * (1.0 - height)).round() as i32;
        Tower {
            x,
            width,
            roof,
            neon,
        }
        .paint(c, shore, t, &mut rng);
    }
    needle(c, shore, t);
    let mut x = -2;
    while x < c.w as i32 {
        let width = rng.range(4.0, 5.0 + unit * 0.053) as i32;
        let edge = (x as f32 / w - 0.46).abs();
        let height = rng.range(0.08, 0.23) + edge * 0.31;
        let roof = shore - (shore as f32 * height).round().max(1.0) as i32;
        let neon = [ICE, ROSE, LILAC, 0xff988d][(rng.unit() * 4.0) as usize];
        Tower {
            x,
            width,
            roof,
            neon,
        }
        .paint(c, shore, t, &mut rng);
        x += width + rng.range(1.0, 4.0) as i32;
    }
    for x in 0..c.w as i32 {
        let color = [ROSE, LILAC, ICE, 0xffb581][(x / 9 % 4) as usize];
        c.half(
            x,
            shore * 2 - 1,
            scale(color, if x % 3 == 0 { 0.92 } else { 0.28 }),
        );
    }
}

// Sample the painted skyline, breaking up its inverted image into drifting wavelets.
fn bay(c: &mut Canvas, shore: i32, time: f64) {
    let drift = (time * 0.85).rem_euclid(4096.0) as f32;
    for y in shore..c.h as i32 {
        let d = (y - shore) as f32;
        let depth = d / (c.h as i32 - shore) as f32;
        let water = mix(0x231c50, INK, depth);
        let row = (shore - 1 - (1.3 * d) as i32).max(0) as usize * c.w;
        for x in 0..c.w {
            let ripple = noise2(x as f32 * (0.24 - 0.13 * depth) - drift, y as f32 * 3.9);
            let sx =
                (x as i32 + (ripple * (1.5 + depth * 6.0)).round() as i32).clamp(0, c.w as i32 - 1);
            let image = c.cells[row + sx as usize];
            let light = if image.ch == ' ' {
                image.bg
            } else {
                mix(image.bg, image.fg, 0.81)
            };
            let strength = smooth(-0.29, 0.74, ripple) * (1.0 - 0.48 * depth);
            let ch = if ripple > 0.35 {
                '─'
            } else if ripple > -0.29 {
                '╌'
            } else {
                ' '
            };
            c.put(
                x as i32,
                y,
                ch,
                mix(water, light, strength),
                mix(water, light, 0.36 * strength),
            );
        }
    }
}

fn viaduct(c: &mut Canvas, rail: i32) {
    let deck = if c.h >= 24 { 2 } else { 1 };
    let span = (c.w as i32 / 5).clamp(12, 32);
    let foot = (span / 11).max(1);
    let mut x = span / 2;
    while x - span / 3 < c.w as i32 {
        for y in rail + deck..c.h as i32 {
            let j = y - rail - deck;
            let radius = foot + (span / 5 - j * 2).max(0);
            for i in -radius..=radius {
                let col = if i == -radius {
                    0x4c3478
                } else if i == radius {
                    0x233963
                } else {
                    0x070a1b
                };
                c.bg(x + i, y, col);
            }
        }
        x += span;
    }
    for x in 0..c.w as i32 {
        c.block(x, rail, 0x9570c9, 0x15122f);
        if deck > 1 {
            let lamp = x % 6 == 1;
            c.block(
                x,
                rail + 1,
                0x08091e,
                if lamp { 0xe479a7 } else { 0x452953 },
            );
        }
    }
}

// Both cabs slope down to a long, low nose. The windscreen follows the roof
// profile, while the waist stripe runs straight through the passenger cars.
fn cab(c: &mut Canvas, end: i32, direction: i32, rail: i32, rows: i32, length: i32) {
    let height = 2 * rows;
    let lamp = if direction > 0 { 0xe4ffff } else { 0xff355e };
    for i in 0..length {
        let x = end - direction * i;
        let u = i as f32 / length as f32;
        let roof = ((height - 2) as f32 * (1.0 - smooth(-0.13, 0.88, u))).round() as i32;
        for j in roof..height - 1 {
            let color = if i < 2 && j == roof {
                lamp
            } else if (0.26..0.75).contains(&u) && j < roof + 2 {
                if j == roof { 0x598abb } else { 0x0c2144 }
            } else if j == roof {
                0xffeffb
            } else if j == height - 2 {
                ROSE
            } else if j == 2 && u > 0.78 {
                0x193158
            } else {
                0xc9cef9
            };
            c.half(x, (rail - rows) * 2 + j, color);
        }
        if i > length / 3 {
            c.half(x, rail * 2 - 1, 0x3f305d);
        }
    }
    let y = rail as f32 * 2.0 - 1.5;
    c.glow(end as f32, y, 2.8, lamp, 0.8);
    c.glow(
        end as f32,
        y,
        8.0,
        if direction > 0 { ICE } else { ROSE },
        0.25,
    );
}

fn express(c: &mut Canvas, rail: i32, time: f64) {
    let w = c.w as i32;
    let rows = if c.h >= 34 { 4 } else { 3 };
    let nose = (rows * 3).min((w / 6).max(3));
    let car = (w / 8).clamp(10, 20);
    let count = ((w * 3 / 5 - 2 * nose) / car).max(1);
    let length = 2 * nose + car * count;
    let period = w + length / 3;
    let front = ((time * w as f64 * 0.175 + 0.81 * w as f64) % period as f64) as f32;
    let top = rail - rows;
    for position in [front - period as f32, front, front + period as f32] {
        let head = position.floor() as i32;
        let tail = head - length + 1;
        if head < -16 || tail >= w + 8 {
            continue;
        }
        // The beam skims the wet track before the nose comes into view.
        for i in 1..=15 {
            let x = head + i;
            if x >= 0 && x < w && rail < c.h as i32 {
                let falloff = 1.0 - smooth(0.0, 15.0, x as f32 - position);
                c.half(x, rail * 2, mix(0x9570c9, 0xc5ffff, falloff));
            }
        }
        c.glow(position + 4.0, rail as f32 * 2.0, 10.0, ICE, 0.15);
        cab(c, head, 1, rail, rows, nose);
        cab(c, tail, -1, rail, rows, nose);
        for i in 0..count * car {
            let x = tail + nose + i;
            if x < 0 || x >= w {
                continue;
            }
            let k = i % car;
            let seam = k == 0 && i != 0;
            if seam {
                for y in top..rail {
                    c.put(x, y, '│', 0x595881, 0x1d1c38);
                }
                continue;
            }
            c.block(x, top, 0xffefff, 0xb6b7e9);
            let window = (2..car - 1).contains(&k) && (k - 2) % 3 != 2;
            if window {
                let light = if (i / car) % 2 == 0 {
                    0xffedb2
                } else {
                    0xc6ffff
                };
                c.block(x, top + 1, light, mix(light, 0x6286cd, 0.56));
            } else {
                c.bg(x, top + 1, 0x122245);
            }
            if rows == 4 {
                c.block(x, top + 2, 0xcddcff, 0xf8d6eb);
            }
            let bogie = k == 2 || k == car - 2;
            c.block(x, rail - 1, ROSE, if bogie { INK } else { 0x483762 });
        }
    }
}

fn rain(c: &mut Canvas, time: f64, far: bool) {
    let mut rng = Rng::new(if far { 0x23544d } else { 0xbebc405 });
    let h = 2.0 * c.h as f64 + 6.0;
    let w = c.w as f64 + 2.0;
    for _ in 0..c.w * c.h / if far { 44 } else { 120 } {
        let speed = rng.range(0.7, 1.3) * if far { 19.0 } else { 39.0 };
        let length = speed * 0.076;
        let dy = time * speed as f64;
        let y = ((h * rng.unit() as f64 + dy) % h) as f32 - 2.0;
        let x = (w * rng.unit() as f64 - dy * 0.26).rem_euclid(w) as f32 - 1.0;
        let color = mix(0x646eb7, ICE, rng.range(0.03, 0.39));
        if far {
            c.line(x, y, x + length * 0.26, y - length, scale(color, 0.61));
        } else {
            // Preserve the bright windows and carriage silhouette under near streaks.
            for j in 0..(length * 2.0) as i32 {
                let a = j as f32 * 0.5;
                let (px, py) = (x + a * 0.26, y - a);
                if px < 0.0 || py < 0.0 || px >= c.w as f32 || py >= 2.0 * c.h as f32 {
                    continue;
                }
                let cell = c.cells[py as usize / 2 * c.w + px as usize];
                if cell.ch == ' ' || cell.ch as u32 & !255 == 0x2800 {
                    c.dot(px, py, color);
                }
            }
        }
    }
}

impl Theme for Scene {
    fn init(_: usize, _: usize) -> Self {
        Self { time: 0.0 }
    }
    fn resize(&mut self, _: usize, _: usize) {}
    fn update(&mut self, dt: f32) {
        self.time += dt as f64;
    }
    fn render(&self, c: &mut Canvas) {
        if c.w == 0 || c.h == 0 {
            return;
        }
        let shore = (c.h as f32 * 0.6).round() as i32;
        let rail = (c.h as f32 * 0.76).round() as i32;
        let t = (self.time % (std::f64::consts::TAU * 10.0)) as f32;
        sky(c, shore);
        rain(c, self.time, true);
        skyline(c, shore, t);
        bay(c, shore, self.time);
        viaduct(c, rail);
        express(c, rail, self.time);
        rain(c, self.time, false);
    }
}
