//! Bake the same cell stream as the interactive player, not a video of its pixels.
#[path = "wallpaper/font.rs"]
mod font;

use std::{
    collections::HashMap,
    env,
    error::Error,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{self, ExitCode},
};
use xemode::{Canvas, Spec, THEMES};

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;
const USAGE: &str = "xemode-wallpaper [--eco] <id> <output.png>";

// Texture contract with scripts/xemode.hlsl. Each scanline has three RGB planes:
// five rows of background, five of foreground, then their glyph tile coordinates.
// No alpha channel: Terminal's WIC loader premultiplies before uploading to t1.
const FPS: usize = 24;
const GROUP: usize = 16;
const FRAMES: usize = FPS * 10 + GROUP; // last 16 overlap the first 16
const GLYPH_ROWS: usize = 6;

fn rgb(color: u32) -> [u8; 3] {
    let [_, r, g, b] = color.to_be_bytes();
    [r, g, b]
}

fn encode(spec: &Spec, output: File, eco: bool) -> Result<()> {
    // Both layouts have the same aspect and time base. The shader recognizes
    // the compact layout by its 90 columns, including after a settings reload.
    let (cols, rows) = if eco { (90, 25) } else { (144, 40) };
    let plane = cols * 5;
    let width = plane * 3;
    let lines = rows / 5;
    let glyphs_across = width / font::W;
    let height = FRAMES * lines + GLYPH_ROWS * font::H;
    let mut encoder = png::Encoder::new(BufWriter::new(output), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.set_filter(png::Filter::Up);
    let mut writer = encoder.write_header()?;
    let mut stream = writer.stream_writer_with_size(64 * 1024)?;
    let mut scene = (spec.init)(cols, rows);
    let mut canvas = Canvas::new(cols, rows, spec.palette);
    let mut glyphs = Vec::new();
    let mut tiles = HashMap::new();
    let mut strip = vec![[0u8; 3]; width * lines * GROUP];

    // Interleave 16 consecutive instants vertically. PNG Up then subtracts the
    // same cells one tick apart, and only one strip needs to be resident.
    for _ in 0..FRAMES / GROUP {
        for tick in 0..GROUP {
            scene.update(1.0 / FPS as f32);
            canvas.reset();
            scene.render(&mut canvas);
            for (line, cells) in canvas.cells.chunks_exact(plane).enumerate() {
                let start = (line * GROUP + tick) * width;
                let (bg, rest) = strip[start..start + width].split_at_mut(plane);
                let (fg, indices) = rest.split_at_mut(plane);
                for (i, cell) in cells.iter().enumerate() {
                    // The spare blue byte distinguishes solids and upper halves.
                    // Neither needs a glyph lookup when baking or during playback.
                    let (base, ink, tile) = match cell.ch {
                        ' ' | '\u{2800}' => (cell.bg, 0, [0, 0, 255]),
                        '█' => (cell.fg, 0, [0, 0, 255]),
                        '▀' => (cell.bg, cell.fg, [0, 0, 128]),
                        '▄' => (cell.fg, cell.bg, [0, 0, 128]),
                        ch => {
                            let tile = *tiles.entry(ch).or_insert_with(|| {
                                let n = glyphs.len();
                                glyphs.push(ch);
                                [(n % glyphs_across) as u8, (n / glyphs_across) as u8, 0]
                            });
                            (cell.bg, cell.fg, tile)
                        }
                    };
                    bg[i] = rgb(base);
                    fg[i] = rgb(ink);
                    indices[i] = tile;
                }
            }
            if glyphs.len() > glyphs_across * GLYPH_ROWS {
                return Err("The scene exceeds the glyph atlas capacity".into());
            }
        }
        stream.write_all(strip.as_flattened())?;
    }

    let mut raster = font::Raster::new()?;
    let band = &mut strip[..width * font::H];
    for row in 0..GLYPH_ROWS {
        band.fill([0; 3]);
        for (col, &ch) in glyphs
            .iter()
            .skip(row * glyphs_across)
            .take(glyphs_across)
            .enumerate()
        {
            let mask = raster.mask(ch)?;
            for (pixels, coverage) in band.chunks_exact_mut(width).zip(mask.chunks_exact(font::W)) {
                for (pixel, &value) in pixels[col * font::W..].iter_mut().zip(coverage) {
                    pixel[0] = value;
                }
            }
        }
        stream.write_all(band.as_flattened())?;
    }
    stream.finish()?;
    writer.finish()?;
    Ok(())
}

// Publish only complete textures, including when regenerating a cached theme.
fn generate(spec: &Spec, output: &Path, eco: bool) -> Result<()> {
    let mut temp = output.as_os_str().to_owned();
    temp.push(format!(".{}.tmp", process::id()));
    let file = File::create_new(&temp)?;
    let result =
        encode(spec, file, eco).and_then(|()| fs::rename(&temp, output).map_err(Into::into));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1).peekable();
    let eco = args.next_if(|arg| arg == "--eco").is_some();
    let (Some(id), Some(path), None) = (
        args.next(),
        args.next().filter(|s| !s.is_empty()),
        args.next(),
    ) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let Some(spec) = THEMES.iter().find(|s| id == s.id) else {
        eprintln!(
            "Unknown theme '{}'. See xemode --list.",
            id.to_string_lossy()
        );
        return ExitCode::from(2);
    };
    let path = PathBuf::from(path);
    match generate(spec, &path, eco) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}
