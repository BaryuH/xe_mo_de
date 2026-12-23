//! Fixed terminal geometry for graphics, GDI grayscale outlines for text.
use std::{
    ffi::{c_char, c_void},
    io, ptr,
};

pub const W: usize = 12;
pub const H: usize = 24;
type Mask = [u8; W * H];

fn graphics(ch: char) -> Option<Mask> {
    match ch {
        ' ' => Some([0; W * H]),
        '█' => Some([255; W * H]),
        '▀' | '▄' | '▌' | '▐' | '░' | '▒' | '▓' | '─' | '│' => {
            Some(std::array::from_fn(|i| {
                let (x, y) = (i % W, i / W);
                let on = match ch {
                    '▀' => y < H / 2,
                    '▄' => y >= H / 2,
                    '▌' => x < W / 2,
                    '▐' => x >= W / 2,
                    '─' => (11..13).contains(&y),
                    '│' => (5..7).contains(&x),
                    _ => {
                        let rank = [[0, 2], [3, 1]][y / 3 % 2][x / 3 % 2];
                        rank < ch as u32 - '░' as u32 + 1
                    }
                };
                if on { 255 } else { 0 }
            }))
        }
        '\u{2800}'..='\u{28ff}' => {
            // Match Canvas::dot's two-by-four lattice, including dots 7 and 8.
            const BITS: [[u8; 2]; 4] = [[1, 8], [2, 16], [4, 32], [64, 128]];
            Some(std::array::from_fn(|i| {
                let (x, y) = (i % W, i / W);
                if ch as u8 & BITS[y / 6][x / 6] == 0 {
                    return 0;
                }
                let dx = (x % 6) as f32 - 2.5;
                let dy = (y % 6) as f32 - 2.5;
                ((2.65 - (dx * dx + dy * dy).sqrt()) * 255.) as u8
            }))
        }
        _ => None,
    }
}

type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Metrics {
    width: u32,
    height: u32,
    origin: [i32; 2],
    advance: [i16; 2],
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn DeleteDC(dc: Handle) -> i32;
    fn CreateFontA(
        height: i32,
        width: i32,
        angle: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        precision: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        name: *const c_char,
    ) -> Handle;
    fn SelectObject(dc: Handle, object: Handle) -> Handle;
    fn DeleteObject(object: Handle) -> i32;
    fn GetGlyphIndicesW(
        dc: Handle,
        text: *const u16,
        count: i32,
        indices: *mut u16,
        flags: u32,
    ) -> u32;
    fn GetGlyphOutlineW(
        dc: Handle,
        index: u32,
        format: u32,
        metrics: *mut Metrics,
        size: u32,
        buffer: *mut u8,
        transform: *const [i32; 4],
    ) -> u32;
}

pub struct Raster {
    dc: Handle,
    fonts: [Handle; 2],
}
impl Raster {
    pub fn new() -> io::Result<Self> {
        // SAFETY: the DC is private; both face names are NUL-terminated ASCII.
        unsafe {
            let dc = CreateCompatibleDC(ptr::null_mut());
            if dc.is_null() {
                return Err(io::Error::other("CreateCompatibleDC"));
            }
            let fonts = [(-20, c"Consolas"), (-18, c"Segoe UI Symbol")].map(|(height, face)| {
                CreateFontA(height, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr())
            });
            Ok(Self { dc, fonts })
        }
    }

    pub fn mask(&mut self, ch: char) -> io::Result<Mask> {
        if let Some(mask) = graphics(ch) {
            return Ok(mask);
        }
        let code = u16::try_from(ch as u32)
            .map_err(|_| io::Error::other(format!("Glyph outside BMP: {ch}")))?;
        for &font in &self.fonts {
            let mut index = 0;
            let mut gm = Metrics::default();
            let mut bitmap = [0u8; 32 * 32];
            // MAT2 identity in Windows little-endian 16.16 FIXED format.
            const IDENTITY: [i32; 4] = [65536, 0, 0, 65536];
            const GGO_GRAY8_BITMAP: u32 = 6;
            const GGO_GLYPH_INDEX: u32 = 0x80;
            // SAFETY: one UTF-16 unit in, one glyph index out. The DC retains
            // only the selected font, which stays alive until after DeleteDC.
            unsafe {
                if font.is_null() || SelectObject(self.dc, font).is_null() {
                    continue;
                }
                if GetGlyphIndicesW(self.dc, &code, 1, &mut index, 1) != 1 || index == 0xffff {
                    continue;
                }
                if GetGlyphOutlineW(
                    self.dc,
                    index.into(),
                    GGO_GRAY8_BITMAP | GGO_GLYPH_INDEX,
                    &mut gm,
                    bitmap.len() as u32,
                    bitmap.as_mut_ptr(),
                    &IDENTITY,
                ) == u32::MAX
                {
                    continue;
                }
            }
            // GGO_GRAY8_BITMAP uses 65 levels and DWORD-aligned scanlines.
            let (w, h) = (gm.width as usize, gm.height as usize);
            let stride = w.next_multiple_of(4);
            let left = (W as i32 - i32::from(gm.advance[0])) / 2 + gm.origin[0];
            let top = 18 - gm.origin[1];
            let mut mask = [0; W * H];
            for y in 0..h {
                for x in 0..w {
                    let col = (left + x as i32) as usize;
                    let row = (top + y as i32) as usize;
                    if col < W && row < H {
                        mask[row * W + col] = bitmap[y * stride + x].saturating_mul(4);
                    }
                }
            }
            return Ok(mask);
        }
        Err(io::Error::other(format!("Cannot draw glyph '{ch}'")))
    }
}
impl Drop for Raster {
    fn drop(&mut self) {
        // SAFETY: destroying our DC deselects its font before the handles are freed.
        unsafe {
            DeleteDC(self.dc);
            for font in self.fonts {
                if !font.is_null() {
                    DeleteObject(font);
                }
            }
        }
    }
}
