use crate::*;

pub const NAME: &str = "Tuyết rơi dưới đèn đường";
pub const PALETTE: [Color; 5] = [0x0D1117, 0x1F2937, 0x6B7280, 0xE5E7EB, 0xFDE68A];
const NIGHT: Color = PALETTE[0];
const BLUE: Color = PALETTE[1];
const SLATE: Color = PALETTE[2];
const SNOW: Color = PALETTE[3];
const GOLD: Color = PALETTE[4];

struct Lamp {
    x: i32,
    y: i32,
    r: i32,
    height: f32,
}

impl Lamp {
    // The same light field illuminates the architecture and the falling snow.
    fn light(&self, x: f32, y: f32) -> f32 {
        let dx = (x - self.x as f32).abs();
        let dy = y - self.y as f32;
        let r = self.r as f32;
        let halo = 1.0 / (1.0 + (dx * dx + dy * dy) / (4.2 * r * r));
        let spread = r * 1.35 + dy.max(0.0) * 0.48;
        let cone = smooth(0.0, r * 2.3, dy) * smooth(1.22, 0.32, dx / spread);
        halo + cone * (0.57 - 0.44 * dy / self.height)
    }

    fn draw(&self, c: &mut Canvas) {
        let Self { x, y, r, height } = *self;
        let iron = scale(NIGHT, 0.52);
        let brass = mix(BLUE, GOLD, 0.49);
        let frost = mix(SLATE, SNOW, 0.72);
        let foot = (height * 0.96) as i32;
        let shaft = (r - 1) / 4;
        let bar = y + 3 * r;
        let band = |c: &mut Canvas, row, radius: i32, color| {
            for i in -radius..=radius {
                c.half(x + i, row, color);
            }
        };

        // Fluted cast iron, widening into a stepped plinth.
        for row in y + r..=foot {
            let d = foot - row;
            let radius = if d < r {
                r
            } else if d < 3 * r {
                (r + 1) / 2
            } else {
                shaft
            };
            band(c, row, radius, iron);
            if radius > 0 {
                c.half(x - radius, row, mix(BLUE, brass, 0.36));
            }
        }
        for (row, radius) in [
            (foot - r, r),
            (foot - 3 * r, r * 2 / 3 + 1),
            (bar + r, shaft + 1),
        ] {
            band(c, row, radius, iron);
            band(c, row - 1, radius, mix(iron, brass, 0.54));
        }
        // Snow-capped ladder rest with two curled brackets underneath.
        if r >= 3 {
            for side in [-1.0, 1.0] {
                let mut prev = (x as f32 + 0.5, (bar + r + 1) as f32);
                for step in 0..=20 {
                    let a = step as f32 * 0.26;
                    let radius = r as f32 * (0.67 - 0.08 * a);
                    let next = (
                        x as f32 + 0.5 + side * (0.83 * r as f32 - radius * a.cos()),
                        bar as f32 + 0.65 * r as f32 - radius * a.sin(),
                    );
                    c.line(prev.0, prev.1, next.0, next.1, iron);
                    prev = next;
                }
            }
            band(c, bar - 1, r + 1, frost);
            band(c, bar, r + 2, iron);
        }

        // A finial, ridged bonnet and overhanging snowy cornice.
        band(c, y - 2 * r - 2, 0, iron);
        band(c, y - 2 * r - 1, r / 4, brass);
        for i in 0..r {
            let row = y - 2 * r + i;
            band(c, row, i + 1, iron);
            c.half(x - i - 1, row, frost);
            c.half(x - i, row, SLATE);
            c.half(x + i + 1, row, SLATE);
        }
        band(c, y - r - 1, r + 1, frost);
        band(c, y - r, r + 1, iron);
        let core = mix(GOLD, 0xFFFFFF, 0.78);
        for j in 1..2 * r {
            let row = y - r + j;
            let radius = r - (j - 1) / 5;
            band(c, row, radius, iron);
            for i in 1 - radius..radius {
                let edge = i.abs() as f32 / radius as f32;
                let pane = if r >= 4 && i.abs() == radius / 2 {
                    mix(iron, brass, 0.54)
                } else {
                    let heat = 1.0 - edge * edge - ((j - r) as f32 / r as f32).powi(2) * 0.54;
                    mix(mix(brass, GOLD, 0.74), core, heat)
                };
                c.half(x + i, row, pane);
            }
        }
        band(c, y + r, r, iron);
        for i in 1..=r {
            band(
                c,
                y + r + i,
                (r - i).max(shaft),
                if i == 1 { mix(iron, brass, 0.46) } else { iron },
            );
        }
        band(c, y + 2 * r, shaft + 1, iron);
        // Keep an unbroken silhouette even when two half-block trims share one cell.
        for row in y + r..=foot {
            c.half(x, row, iron);
            if shaft > 0 {
                c.half(
                    x - 1,
                    row,
                    mix(
                        iron,
                        brass,
                        0.21 + 0.24 * smooth(0., height, (foot - row) as f32),
                    ),
                );
            }
        }
    }
}

// Work in half-cell rows so the rooflines and glass panes stay crisp.
fn backdrop(w: usize, h: usize, lamp: &Lamp) -> Vec<Cell> {
    let mut c = Canvas::new(w, h, PALETTE);
    let mut rng = Rng::new(0x8C0E_B7D1);
    let height = lamp.height;
    for row in 0..2 * h as i32 {
        let v = row as f32 / height;
        let sky = mix(
            mix(NIGHT, BLUE, smooth(0.0, 0.6, v)),
            SLATE,
            0.64 * smooth(0.18, 0.86, v),
        );
        for x in 0..w as i32 {
            c.half(x, row, sky);
        }
    }
    // Distant slate roofs recede into haze behind a darker row of townhouses.
    for near in [false, true] {
        let size = (height * if near { 0.22 } else { 0.13 }).round().max(5.0) as i32;
        let mut left = -size / 2;
        while left < w as i32 {
            let width = (size as f32 * rng.range(0.91, 1.34)) as i32;
            let eaves = (height
                * if near {
                    rng.range(0.68, 0.85)
                } else {
                    rng.range(0.52, 0.71)
                }) as i32;
            let rise = rng.range(0.17, 0.47) * width as f32;
            let wall = if near {
                mix(NIGHT, BLUE, rng.range(0.24, 0.84))
            } else {
                mix(BLUE, SLATE, rng.range(0.10, 0.28))
            };
            let roof = scale(wall, 0.84);
            for i in 0..width {
                let x = left + i;
                let pitch = 1.0 - ((2 * i + 1 - width) as f32 / width as f32).abs();
                let chimney = (width / 4..width / 4 + (width / 9).max(1)).contains(&i);
                let top = eaves - (rise * if chimney { 1.1 } else { pitch }) as i32;
                for row in top..height as i32 {
                    let color = if row == top {
                        mix(roof, SLATE, 0.55)
                    } else if row <= eaves {
                        roof
                    } else {
                        wall
                    };
                    c.half(x, row, color);
                }
            }
            let step = (size / 4).max(3);
            for sill in ((eaves + 3)..height as i32).step_by((step + 1) as usize) {
                for i in (1..width - 1).step_by(step as usize) {
                    let light = if rng.unit() < 0.21 {
                        mix(wall, GOLD, rng.range(0.18, 0.47))
                    } else {
                        roof
                    };
                    for j in 0..step / 2 {
                        c.half(left + i, sill - j, light);
                    }
                }
            }
            left += width;
        }
    }
    for (idx, cell) in c.cells.iter_mut().enumerate() {
        let x = (idx % w) as f32;
        let y = (idx / w * 2) as f32;
        let (top, bottom) = halves(*cell);
        let tint = |color, sy| mix(color, GOLD, lamp.light(x, sy) * 0.57);
        *cell = Cell {
            ch: '▀',
            fg: tint(top, y),
            bg: tint(bottom, y + 1.0),
        };
    }
    lamp.draw(&mut c);
    c.cells
}

fn halves(cell: Cell) -> (Color, Color) {
    match cell.ch {
        '▀' => (cell.fg, cell.bg),
        '▄' => (cell.bg, cell.fg),
        _ => (cell.bg, cell.bg),
    }
}

struct Flake {
    x: f32,
    y: f32,
    depth: f32,
    speed: f32,
    phase: f32,
}

impl Flake {
    fn new(rng: &mut Rng, w: usize, height: f32) -> Self {
        let depth = rng.unit();
        Self {
            x: rng.range(0.0, w as f32),
            y: -1.0,
            depth,
            speed: height.clamp(40.0, 105.0) * (0.052 + 0.103 * depth) * rng.range(0.77, 1.22),
            phase: rng.phase(),
        }
    }
}

struct Drift {
    base: f32,
    loose: f32,
}

pub struct Scene {
    lamp: Lamp,
    street: Vec<Cell>,
    flakes: Vec<Flake>,
    drifts: Vec<Drift>,
    rng: Rng,
    time: f32,
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let height = (2 * h) as f32;
        let lamp = Lamp {
            x: (w as f32 * 0.64) as i32,
            y: (height * 0.27) as i32,
            r: (height * 0.069)
                .round()
                .clamp(1.0, (w as f32 * 0.16).max(1.0)) as i32,
            height,
        };
        let street = backdrop(w, h, &lamp);
        let mut rng = Rng::new(0x2791_3C55_407A);
        let drifts: Vec<_> = (0..w)
            .map(|x| {
                let u = x as f32 / height.max(1.0);
                let base = height * (0.074 + 0.022 * (u * 9.2).cos() + 0.009 * (u * 23.0).sin());
                Drift { base, loose: 0.0 }
            })
            .collect();
        let flakes = (0..(w * h).div_ceil(21))
            .map(|_| {
                let mut f = Flake::new(&mut rng, w, height);
                f.y = rng.range(0.0, height - drifts[f.x as usize].base);
                f
            })
            .collect();
        Self {
            lamp,
            street,
            flakes,
            drifts,
            rng,
            time: 0.0,
        }
    }

    fn resize(&mut self, w: usize, h: usize) {
        *self = Self::init(w, h);
    }

    fn update(&mut self, dt: f32) {
        self.time += dt;
        let w = self.drifts.len();
        let height = self.lamp.height;
        let breeze = 0.15 + 0.28 * (self.time * 0.48).sin();
        for f in &mut self.flakes {
            f.phase += dt * (1.28 + 1.57 * f.depth);
            let (s, c) = f.phase.sin_cos();
            f.x = (f.x + dt * f.speed * (breeze + 0.39 * s)).rem_euclid(w as f32);
            let i = (f.x as usize).min(w - 1);
            f.y += dt * f.speed * (1.0 + 0.13 * c);
            let drift = &mut self.drifts[i];
            let surface = height - drift.base - drift.loose;
            if f.y >= surface {
                // Compaction limits long-running growth, never resetting the bank.
                let room = sat(1.0 - drift.loose / (0.11 * height));
                drift.loose += (0.17 + f.depth * 0.4) * room;
                *f = Flake::new(&mut self.rng, w, height);
            }
        }
        // Transfer powder down local slopes, conserving mass between neighbours.
        let flux = (dt * 2.4).min(0.45);
        let packing = (-0.013 * dt).exp();
        let mut carry = 0.0;
        for i in 0..w {
            let next = self.drifts[(i + 1).min(w - 1)].loose;
            let snow = &mut self.drifts[i].loose;
            let transfer = (*snow - next) * flux;
            *snow = (*snow + carry - transfer) * packing;
            carry = transfer;
        }
    }

    fn render(&self, c: &mut Canvas) {
        c.cells.copy_from_slice(&self.street);
        let height = self.lamp.height;
        let lantern_x = self.lamp.x as f32;
        let lantern_y = self.lamp.y as f32;
        let radius = self.lamp.r as f32;
        // Wind carries a thin veil of scattered light behind the faster snow.
        for layer in 0..3 {
            let z = layer as f32;
            let phase = self.time * (0.32 + 0.10 * z) + z * 2.45;
            let y = lantern_y + height * (0.13 + 0.16 * z);
            let x = lantern_x + height * (0.069 + z * 0.031) * phase.sin();
            c.glow(
                x,
                y,
                radius * (2.6 + z * 0.69),
                GOLD,
                0.085 + 0.025 * phase.cos(),
            );
        }
        for (x, drift) in self.drifts.iter().enumerate() {
            let surface = height - drift.base - drift.loose;
            let dx = (x as f32 - self.lamp.x as f32).abs() / height.max(1.0);
            let pool = smooth(0.4, 0.0, dx) * smooth(0.0, 0.049, dx);
            let snow = |row: f32, under| {
                let depth = row - surface;
                let shade = smooth(-0.4, height * 0.12, depth);
                let blue = mix(mix(SLATE, SNOW, 0.71), BLUE, shade * 0.8);
                let lit = mix(blue, GOLD, pool * (0.68 - shade * 0.6));
                mix(under, lit, depth + 1.0)
            };
            for row in (surface as usize / 2)..c.h {
                let (a, b) = halves(c.cells[row * c.w + x]);
                let y = (2 * row) as f32;
                c.block(x as i32, row as i32, snow(y, a), snow(y + 1.0, b));
            }
        }
        for f in &self.flakes {
            if f.y < 0.0 {
                continue;
            }
            let x = (f.x as usize).min(c.w - 1);
            let row = (f.y * 0.5) as usize;
            let dx = (x as i32 - self.lamp.x).abs();
            let dy = f.y - self.lamp.y as f32;
            let r = self.lamp.r;
            if (dx <= r / 5 && dy >= r as f32)
                || (f.depth < 0.8 && dx <= r + 1 && dy.abs() <= (2 * r + 1) as f32)
            {
                continue;
            }
            let light = self.lamp.light(f.x, f.y);
            let shimmer = 0.06 * f.phase.sin();
            if f.depth > 0.77 && light > 0.18 {
                c.glow(f.x, f.y, 1.35 + 1.72 * f.depth, GOLD, light * 0.19);
            }
            let cold = mix(SLATE, SNOW, f.depth * 0.86 + shimmer);
            let fg = mix(cold, mix(SNOW, GOLD, 0.54), light * 1.55);
            let ch = if f.depth > 0.79 {
                '*'
            } else if f.depth > 0.48 {
                '+'
            } else {
                '.'
            };
            let (a, b) = halves(c.cells[row * c.w + x]);
            c.put(x as i32, row as i32, ch, fg, mix(a, b, 0.5));
        }
    }
}
