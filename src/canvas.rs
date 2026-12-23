use crate::{lerp, sat};
pub type Color = u32;
#[inline]
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = (sat(t) * 256. + 0.5) as u32;
    let rb = ((a & 0xff00ff) * (256 - t) + (b & 0xff00ff) * t + 0x800080) >> 8;
    let g = ((a & 0xff00) * (256 - t) + (b & 0xff00) * t + 0x8000) >> 8;
    (rb & 0xff00ff) | (g & 0xff00)
}
pub fn scale(c: Color, t: f32) -> Color {
    mix(0, c, t)
}
pub struct Palette([Color; 1025]);
impl Palette {
    pub fn new(stops: [Color; 5]) -> Self {
        Self(std::array::from_fn(|i| {
            let j = (i / 256).min(3);
            let t = (i - j * 256) as f32 / 256.;
            mix(stops[j], stops[j + 1], lerp(t, t * t * (3. - 2. * t), 0.32))
        }))
    }
    #[inline]
    pub fn at(&self, t: f32) -> Color {
        self.0[(sat(t) * 1024. + 0.5) as usize]
    }
}
pub fn ramp(t: f32) -> char {
    const R: &[u8] = b" .:-=+*#%@";
    R[(sat(t) * 9. + 0.5) as usize] as char
}
pub fn shade(t: f32) -> char {
    [' ', '░', '▒', '▓', '█'][(sat(t) * 4. + 0.5) as usize]
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
}
impl Cell {
    pub fn solid(bg: Color) -> Self {
        Self { ch: ' ', fg: 0, bg }
    }
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
    pub pal: Palette,
}
impl Canvas {
    pub fn new(w: usize, h: usize, palette: [Color; 5]) -> Self {
        Self {
            w,
            h,
            cells: vec![Cell::solid(palette[0]); w * h],
            pal: Palette::new(palette),
        }
    }
    #[inline]
    pub fn p(&self, t: f32) -> Color {
        self.pal.at(t)
    }
    pub fn reset(&mut self) {
        let c = Cell::solid(self.p(0.));
        self.cells.fill(c)
    }
    pub fn fade(&mut self, k: f32) {
        if k >= 1. {
            return;
        }
        for c in &mut self.cells {
            c.fg = scale(c.fg, k);
            c.bg = scale(c.bg, k)
        }
    }
    #[inline]
    fn at_mut(&mut self, x: i32, y: i32) -> Option<&mut Cell> {
        if (x as usize) < self.w && (y as usize) < self.h {
            Some(&mut self.cells[y as usize * self.w + x as usize])
        } else {
            None
        }
    }
    pub fn bg(&mut self, x: i32, y: i32, bg: Color) {
        if let Some(c) = self.at_mut(x, y) {
            *c = Cell::solid(bg)
        }
    }
    pub fn put(&mut self, x: i32, y: i32, ch: char, fg: Color, bg: Color) {
        if let Some(c) = self.at_mut(x, y) {
            *c = Cell {
                ch,
                fg: if ch == ' ' { 0 } else { fg },
                bg,
            }
        }
    }
    pub fn ink(&mut self, x: i32, y: i32, ch: char, fg: Color) {
        if let Some(c) = self.at_mut(x, y) {
            c.ch = ch;
            c.fg = if ch == ' ' { 0 } else { fg }
        }
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, fg: Color) {
        for (i, ch) in s.chars().enumerate() {
            if ch != ' ' {
                self.ink(x + i as i32, y, ch, fg)
            }
        }
    }
    pub fn block(&mut self, x: i32, y: i32, top: Color, bottom: Color) {
        if top == bottom {
            self.bg(x, y, top)
        } else if top > bottom {
            self.put(x, y, '▀', top, bottom)
        } else {
            self.put(x, y, '▄', bottom, top)
        }
    }
    pub fn half(&mut self, x: i32, sy: i32, col: Color) {
        if sy < 0 {
            return;
        }
        let y = sy / 2;
        if let Some(c) = self.at_mut(x, y) {
            let (a, b) = match c.ch {
                '▀' => (c.fg, c.bg),
                '▄' => (c.bg, c.fg),
                _ => (c.bg, c.bg),
            };
            if sy % 2 == 0 {
                self.block(x, y, col, b)
            } else {
                self.block(x, y, a, col)
            }
        }
    }
    /// World space is square: width w, height 2*h. Two samples per world unit.
    pub fn dot(&mut self, x: f32, y: f32, col: Color) {
        const BITS: [u32; 8] = [1, 8, 2, 16, 4, 32, 64, 128];
        if x < 0. || y < 0. {
            return;
        }
        let sx = (x * 2.) as i32;
        let sy = (y * 2.) as i32;
        if let Some(c) = self.at_mut(sx / 2, sy / 4) {
            let bit = BITS[((sy & 3) * 2 + (sx & 1)) as usize];
            let prev = c.ch as u32;
            let mask = if prev & !255 == 0x2800 { prev } else { 0x2800 };
            c.ch = char::from_u32(mask | bit).unwrap();
            c.fg = col;
        }
    }
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, col: Color) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let n = (2. * dx.abs().max(dy.abs())).ceil().max(1.) as usize;
        for i in 0..=n {
            let f = i as f32 / n as f32;
            self.dot(x0 + dx * f, y0 + dy * f, col)
        }
    }
    pub fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, col: Color) {
        let n = (rx.max(ry) * 14.).ceil().max(10.) as usize;
        for i in 0..n {
            let (s, c) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
            self.dot(x + rx * c, y + ry * s, col)
        }
    }
    /// Compact radial light with smooth falloff, no frame-sized temporary texture.
    pub fn glow(&mut self, x: f32, y: f32, r: f32, col: Color, amount: f32) {
        if r <= 0. || amount <= 0. {
            return;
        }
        let inv = 1. / (r * r);
        for j in (((y - r) * 0.5) as usize)..((((y + r) * 0.5) as usize + 1).min(self.h)) {
            let dy = 2. * j as f32 + 1. - y;
            for i in ((x - r) as usize)..(((x + r) as usize + 1).min(self.w)) {
                let dx = i as f32 + 0.5 - x;
                let v = 1. - (dx * dx + dy * dy) * inv;
                if v > 0. {
                    let c = &mut self.cells[j * self.w + i];
                    let a = amount * v * v * v;
                    c.bg = mix(c.bg, col, a);
                    if matches!(c.ch, '▀' | '▄') {
                        c.fg = mix(c.fg, col, a)
                    }
                }
            }
        }
    }
}
