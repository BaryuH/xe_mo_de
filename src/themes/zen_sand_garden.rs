use crate::*;
use std::f32::consts::TAU;

pub const NAME: &str = "Vườn cát Thiền (Karesansui)";
pub const PALETTE: [Color; 5] = [0x171619, 0x392f2b, 0x725940, 0xb7976b, 0xf7e4bb];

struct Stone {
    x: f32,
    y: f32,
    radius: f32,
    height: f32,
    lean: f32,
    shoulder: f32,
}

// Back to front. Positions refer to the footprint, not the peak: the rake
// should turn around the buried part even when the crown leans far from it.
const STONES: [Stone; 3] = [
    Stone {
        x: -0.065,
        y: -0.025,
        radius: 0.148,
        height: 0.280,
        lean: -0.27,
        shoulder: 0.31,
    },
    Stone {
        x: -0.238,
        y: 0.061,
        radius: 0.080,
        height: 0.080,
        lean: 0.19,
        shoulder: -0.15,
    },
    Stone {
        x: 0.125,
        y: 0.096,
        radius: 0.121,
        height: 0.144,
        lean: 0.32,
        shoulder: -0.26,
    },
];

impl Stone {
    fn shadow(&self, x: f32, y: f32) -> f32 {
        let dx = x - self.x;
        let dy = (y - self.y) * 2.16;
        let contact = (dx * dx + dy * dy).sqrt() / self.radius;
        // Project onto a tapered penumbra, wider and softer near the tip.
        let t = sat((1.23 * dx + 0.94 * dy) / (2.395 * self.height));
        let u = dx - 1.23 * t * self.height;
        let v = dy - 0.94 * t * self.height;
        let d = (u * u + v * v).sqrt() / self.radius + 0.42 * t;
        let cast = smooth(1.28 + 0.39 * t, 0.64 - 0.32 * t, d);
        (1.0 - 0.43 * cast) * (1.0 - 0.70 * smooth(1.38, 0.69, contact))
    }

    fn basalt(&self, x: f32, y: f32) -> Option<f32> {
        let v = (self.y - y) / self.height;
        let u = (x - self.x) / self.radius - self.lean * v;
        if u.abs() > 1.14 || !(-0.43..1.2).contains(&v) {
            return None;
        }
        let n = noise2(25.0 * x, 21.0 * y);
        let u = u + 0.052 * n;
        let v = v + 0.032 * noise2(16.0 * x, 29.0 * y) + self.shoulder * u * v;
        let foot = 0.33 * self.radius / self.height;
        // Chip the flanks with inclined fracture planes. The closest plane
        // supplies the facet light; a shallow central cleave splits the face.
        let mut depth = 0.34 - 0.11 * v;
        let mut face = 0.32 - 0.18 * smooth(-0.14, 0.03, u + 0.54 * v - 0.21);
        for (distance, value) in [
            (1.0 + u - 0.35 * v, 0.57),
            (1.0 - u - 0.23 * v, 0.13),
            (1.06 + 0.72 * u - 0.91 * v, 0.71),
            (1.04 - 0.59 * u - 0.87 * v, 0.35),
            (1.00 + 0.08 * u - v, 0.82),
            (0.88 + 0.93 * u + 0.66 * v, 0.36),
            (0.82 - 0.91 * u + 0.56 * v, 0.07),
            (v + foot * (1.0 - 0.89 * u * u), 0.055),
        ] {
            if distance < 0.0 {
                return None;
            }
            if distance < depth {
                depth = distance;
                face = value;
            }
        }
        let vein = noise2(44.0 * (x + y * 0.45), 10.0 * y);
        let texture = 0.067 * n + 0.055 * vein + 0.054 * noise2(128.0 * x, 128.0 * y);
        let value = 0.74 * face + 0.24 * v - 0.12 * u + texture;
        Some(sat(value + 0.055) * smooth(-foot - 0.11, 0.13, v))
    }
}

fn join(a: f32, b: f32, width: f32) -> f32 {
    let overlap = (width - (a - b).abs()).max(0.0);
    a.min(b) - overlap * overlap * (0.25 / width)
}

fn rake(x: f32, y: f32) -> f32 {
    let [a, b, c] = STONES.each_ref().map(|s| {
        let dx = x - s.x;
        let dy = y - s.y;
        let v = 1.49 * (dy - 0.11 * dx + 0.072 * dx * dx);
        (dx * dx + v * v).sqrt() - s.radius
    });
    // Tight loops follow the individual islands. Successively wider passes
    // bridge the saddles and read as a single sweeping arc in the empty sand.
    let width = 0.052 + 0.219 * smooth(0.0, 0.36, a.min(b).min(c));
    join(join(a, b, width), c, width) + 0.004 * noise2(2.6 * x, 2.7 * y)
}

const DOTS: [u8; 8] = [1, 8, 2, 16, 4, 32, 64, 128];
fn braille(mask: u8) -> char {
    char::from_u32(0x2800 + u32::from(mask)).unwrap()
}

fn mineral(value: f32) -> Color {
    let slate = mix(0x101217, 0x49494a, 1.7 * value);
    mix(slate, 0xc5b798, smooth(0.43, 1.09, value))
}

enum Tile {
    Rock(Cell),
    Sand {
        tone: f32,
        phase: f32,
        dx: f32,
        dy: f32,
        fleck: char,
    },
}

impl Tile {
    fn bake(x: f32, y: f32, unit: f32, pitch: f32, sky: f32, pal: &Palette, rng: &mut Rng) -> Self {
        let tone = STONES
            .iter()
            .fold(sky, |light, stone| light * stone.shadow(x, y));
        let mut mask = 0u8;
        let mut sum = 0.0;
        let mut values = [0.0; 8];
        for (i, &bit) in DOTS.iter().enumerate() {
            let sx = x + (0.5 * (i % 2) as f32 - 0.25) * unit;
            let sy = y + (0.5 * (i / 2) as f32 - 0.75) * unit;
            if let Some(v) = STONES.iter().rev().find_map(|s| s.basalt(sx, sy)) {
                mask |= bit;
                sum += v;
                values[i] = v;
            }
        }
        if mask != 0 {
            let count = mask.count_ones() as f32;
            let mean = sum / count;
            let stone = mineral(mean);
            if mask != 255 {
                return Self::Rock(Cell {
                    ch: braille(mask),
                    fg: stone,
                    bg: mix(pal.at(tone), stone, 0.082 * count),
                });
            }
            // Broken crystalline highlights and dark inclusions rather than
            // a uniform screen-door texture across every rock.
            let bright = rng.unit() < 0.57;
            let mut chips = 0;
            for (v, bit) in values.into_iter().zip(DOTS) {
                if (if bright { v - mean } else { mean - v }) > 0.052 {
                    chips |= bit;
                }
            }
            return Self::Rock(if chips == 0 {
                Cell::solid(stone)
            } else {
                Cell {
                    ch: braille(chips),
                    fg: mineral(mean + if bright { 0.25 } else { -0.27 }),
                    bg: stone,
                }
            });
        }
        // Linearize the continuous field over this cell. Each braille dot gets
        // its own crossing time without evaluating the terrain on every frame.
        let dx = (rake(x + 0.5 * unit, y) - rake(x - 0.5 * unit, y)) / pitch;
        let dy = (rake(x, y + unit) - rake(x, y - unit)) / (2.0 * pitch);
        let fleck = if rng.unit() < 0.36 {
            ['·', '.', '⠂', '⠄', '⠐'][(rng.unit() * 5.0) as usize]
        } else {
            ' '
        };
        Self::Sand {
            tone,
            phase: rake(x, y) / pitch,
            dx,
            dy,
            fleck,
        }
    }

    fn paint(&self, shift: f32, pal: &Palette) -> Cell {
        let (tone, phase, dx, dy, fleck) = match *self {
            Self::Rock(cell) => return cell,
            Self::Sand {
                tone,
                phase,
                dx,
                dy,
                fleck,
            } => (tone, phase, dx, dy, fleck),
        };
        let p = phase - shift;
        let d = p - p.round();
        let (s, c) = (d * TAU).sin_cos();
        let relief = (0.025 * s - 0.036 * c) * tone;
        let bg = pal.at(tone + relief);
        let mut mask = 0;
        for (i, &bit) in DOTS.iter().enumerate() {
            let offset = (0.5 * (i % 2) as f32 - 0.25) * dx + (0.5 * (i / 2) as f32 - 0.75) * dy;
            let v = d + offset;
            if (v - v.round()).abs() < 0.085 {
                mask |= bit;
            }
        }
        if mask != 0 {
            Cell {
                ch: braille(mask),
                fg: pal.at(tone * 0.79),
                bg,
            }
        } else if fleck != ' ' {
            Cell {
                ch: fleck,
                fg: pal.at(tone * 1.15),
                bg,
            }
        } else {
            Cell::solid(bg)
        }
    }
}

pub struct Scene {
    garden: Vec<Tile>,
    shift: f32,
}

impl Theme for Scene {
    fn init(w: usize, h: usize) -> Self {
        let mut scene = Self {
            garden: Vec::new(),
            shift: 0.0,
        };
        scene.resize(w, h);
        scene
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.garden.clear();
        self.garden.reserve(w * h);
        let width = w as f32;
        let height = (h * 2) as f32;
        let unit = 1.0 / height.min(0.76 * width).max(1.0);
        let pitch = (4.25 * unit).max(0.082);
        let pal = Palette::new(PALETTE);
        let mut rng = Rng::new(0xdea5_104e);
        for j in 0..h {
            let sy = 2.0 * j as f32 + 1.0;
            let y = (sy - 0.565 * height) * unit;
            for i in 0..w {
                let sx = i as f32 + 0.5;
                let x = (sx - 0.387 * width) * unit;
                let light = 0.78 - 0.15 * sx / width - 0.083 * sy / height
                    + 0.105 * (-2.5 * (x + 0.18).powi(2) - 3.0 * (y + 0.12).powi(2)).exp();
                let sky = light + 0.017 * noise2(x * 2.6, y * 2.6) + 0.028 * (rng.unit() - 0.5);
                self.garden
                    .push(Tile::bake(x, y, unit, pitch, sky, &pal, &mut rng));
            }
        }
    }

    fn update(&mut self, dt: f32) {
        self.shift = (self.shift + dt / 58.0).fract();
    }

    fn render(&self, c: &mut Canvas) {
        for (cell, tile) in c.cells.iter_mut().zip(&self.garden) {
            *cell = tile.paint(self.shift, &c.pal);
        }
    }
}
