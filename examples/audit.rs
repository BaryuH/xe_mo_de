//! Reproducible, display-independent timing of simulation + rasterization + ANSI diff.
use ambient::{Canvas, Diff, Spec, THEMES};
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    time::{Duration, Instant},
};
const FRAMES: usize = 180;
fn snapshot(dir: &Path, spec: &Spec, c: &Canvas, frame: usize) -> io::Result<()> {
    let stem = dir.join(format!("{}-{}x{}-{:03}", spec.id, c.w, c.h, frame));
    let mut plain = String::with_capacity(c.cells.len() * 3);
    for row in c.cells.chunks_exact(c.w) {
        plain.extend(row.iter().map(|p| p.ch));
        plain.push('\n');
    }
    fs::write(stem.with_extension("txt"), plain)?;
    let mut ansi = Diff::default();
    let mut file = io::BufWriter::new(fs::File::create(stem.with_extension("ansi"))?);
    file.write_all(ansi.encode(c).as_bytes())?;
    file.write_all(b"\x1b[0m")?;
    file.flush()
}
fn main() -> io::Result<()> {
    assert_eq!(THEMES.len(), 24);
    let root = env::temp_dir().join(format!("ambient-audit-{}", std::process::id()));
    fs::create_dir(&root)?;
    println!("{}", root.display());
    let mut csv = String::from(
        "id,width,height,frames,mean_ms,mean_change_pct,max_change_pct,static_frames,mean_bytes\n",
    );
    let mut issues = Vec::new();
    for s in THEMES {
        print!("{:<27}", s.id);
        for (w, h) in [(40, 15), (80, 24), (160, 45)] {
            let mut theme = (s.init)(w, h);
            let mut c = Canvas::new(w, h, s.palette);
            let mut diff = Diff::default();
            let mut duration = Duration::ZERO;
            let mut changed = 0;
            let mut max_delta = 0;
            let mut still = 0;
            let mut bytes = 0;
            for frame in 1..=FRAMES {
                let start = Instant::now();
                theme.update(1. / 30.);
                c.reset();
                theme.render(&mut c);
                bytes += std::hint::black_box(diff.encode(&c)).len();
                duration += start.elapsed();
                assert_eq!(c.cells.len(), w * h);
                assert!(diff.changed <= w * h);
                assert!(
                    c.cells
                        .iter()
                        .all(|p| p.fg <= 0xffffff && p.bg <= 0xffffff && !p.ch.is_control()),
                    "{} @ {w}x{h} frame {frame}",
                    s.id
                );
                if frame > 1 {
                    changed += diff.changed;
                    max_delta = max_delta.max(diff.changed);
                    still += usize::from(diff.changed == 0);
                }
                if matches!(frame, 1 | 90 | 180) {
                    snapshot(&root, s, &c, frame)?;
                }
            }
            let mean = duration.as_secs_f64() * 1000. / FRAMES as f64;
            let ratio = 100. * changed as f64 / ((FRAMES - 1) * w * h) as f64;
            let peak = 100. * max_delta as f64 / (w * h) as f64;
            if mean >= 12. || ratio < 0.01 || ratio > 85. || still >= FRAMES / 3 {
                issues.push((s.id, w, h, mean, ratio, still));
            }
            print!(" {:5.2}ms {:5.2}% ({still:3})", mean, ratio);
            csv.push_str(&format!(
                "{},{w},{h},{FRAMES},{mean:.4},{ratio:.4},{peak:.4},{still},{}\n",
                s.id,
                bytes / FRAMES
            ));
        }
        println!();
    }
    fs::write(root.join("audit.csv"), csv)?;
    println!(
        "{} frames, {} snapshot pairs, issues: {issues:?}",
        FRAMES * 3 * THEMES.len(),
        THEMES.len() * 9
    );
    assert!(issues.is_empty(), "above limits");
    Ok(())
}
