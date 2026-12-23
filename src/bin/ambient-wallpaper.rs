//! Bake the same cell stream as the interactive player, not a video of its pixels.
#[path = "wallpaper/font.rs"]
mod font;

use ambient::{Canvas, Spec, THEMES};
use std::{
    collections::HashMap,
    env,
    error::Error,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::{self, ExitCode},
};

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;
const USAGE: &str = "ambient-wallpaper <id> <output.png>";

// Texture contract with scripts/ambient.hlsl. Each scanline has three RGB planes:
// five rows of background, five of foreground, then their glyph tile coordinates.
// No alpha channel: Terminal's WIC loader premultiplies before uploading to t1.
const COLS: usize = 104;
const ROWS: usize = 30;
const FPS: usize = 24;
const GROUP: usize = 16;
const FRAMES: usize = FPS * 10 + GROUP; // last 16 overlap the first 16
const PLANE: usize = COLS * 5;
const WIDTH: usize = PLANE * 3;
const LINES: usize = ROWS / 5;
const GLYPHS_ACROSS: usize = WIDTH / font::W;
const GLYPH_ROWS: usize = 6;
const HEIGHT: usize = FRAMES * LINES + GLYPH_ROWS * font::H;

fn rgb(color: u32) -> [u8; 3] {
    let [_, r, g, b] = color.to_be_bytes();
    [r, g, b]
}

fn encode(spec: &Spec, output: File) -> Result<()> {
    let mut encoder = png::Encoder::new(BufWriter::new(output), WIDTH as u32, HEIGHT as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.set_filter(png::Filter::Up);
    let mut writer = encoder.write_header()?;
    let mut stream = writer.stream_writer_with_size(64 * 1024)?;
    let mut scene = (spec.init)(COLS, ROWS);
    let mut canvas = Canvas::new(COLS, ROWS, spec.palette);
    let mut glyphs = Vec::new();
    let mut tiles = HashMap::new();
    let mut strip = vec![[0u8; 3]; WIDTH * LINES * GROUP];

    // Interleave 16 consecutive instants vertically. PNG Up then subtracts the
    // same cells one tick apart, and only one strip needs to be resident.
    for _ in 0..FRAMES / GROUP {
        for tick in 0..GROUP {
            scene.update(1.0 / FPS as f32);
            canvas.reset();
            scene.render(&mut canvas);
            for (line, cells) in canvas.cells.chunks_exact(PLANE).enumerate() {
                let start = (line * GROUP + tick) * WIDTH;
                let (bg, rest) = strip[start..start + WIDTH].split_at_mut(PLANE);
                let (fg, indices) = rest.split_at_mut(PLANE);
                for (i, cell) in cells.iter().enumerate() {
                    bg[i] = rgb(cell.bg);
                    fg[i] = rgb(cell.fg);
                    indices[i] = *tiles.entry(cell.ch).or_insert_with(|| {
                        let n = glyphs.len();
                        glyphs.push(cell.ch);
                        [(n % GLYPHS_ACROSS) as u8, (n / GLYPHS_ACROSS) as u8, 0]
                    });
                }
            }
            if glyphs.len() > GLYPHS_ACROSS * GLYPH_ROWS {
                return Err("The scene exceeds the glyph atlas capacity".into());
            }
        }
        stream.write_all(strip.as_flattened())?;
    }

    let mut raster = font::Raster::new()?;
    let band = &mut strip[..WIDTH * font::H];
    for row in 0..GLYPH_ROWS {
        band.fill([0; 3]);
        for (col, &ch) in glyphs
            .iter()
            .skip(row * GLYPHS_ACROSS)
            .take(GLYPHS_ACROSS)
            .enumerate()
        {
            let mask = raster.mask(ch)?;
            for (pixels, coverage) in band.chunks_exact_mut(WIDTH).zip(mask.chunks_exact(font::W)) {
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
fn generate(spec: &Spec, output: &Path) -> Result<()> {
    let mut temp = output.as_os_str().to_owned();
    temp.push(format!(".{}.tmp", process::id()));
    let file = File::create_new(&temp)?;
    let result = encode(spec, file).and_then(|()| fs::rename(&temp, output).map_err(Into::into));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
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
            "Unknown theme '{}'. See ambient --list.",
            id.to_string_lossy()
        );
        return ExitCode::from(2);
    };
    let path = PathBuf::from(path);
    match generate(spec, &path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}
