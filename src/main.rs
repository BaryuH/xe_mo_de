mod terminal;
use std::{
    env,
    io::{self, Write},
    process::{Command, ExitCode},
    thread,
    time::{Duration, Instant},
};
use xemode::{Canvas, Diff, THEMES, smooth};

const USAGE: &str = "Xemode - animated backgrounds for Windows Terminal

  xemode --help               Show this help
  xemode --list               Show theme numbers, IDs and names
  xemode-menu                 Pick a theme, turn it off or restore settings

Backgrounds (keep typing in your shell)
  xemode --theme <number|id>  Set a background, e.g. --theme 6 or --theme reef
  xemode --n                  Switch to the next theme

Performance (saved across restarts)
  xemode --eco                Lower memory use, 15 FPS previews
  xemode --quality            Full detail, 30 FPS previews (default)

Full-screen previews (Ctrl+C to exit, no background changes)
  xemode --preview <number|id>  Preview one theme
  xemode --cycle <seconds>      Switch themes at the given interval
  Add --fps <n> to either preview command to set the rate (15-60 FPS).";
#[derive(Debug, PartialEq)]
enum Mode {
    Help,
    List,
    Eco,
    Quality,
    Next,
    Background(usize),
    Preview(usize),
    Cycle(f64),
}
fn theme_index(input: &str) -> Result<usize, String> {
    if !input.is_empty() && input.bytes().all(|b| b.is_ascii_digit()) {
        return input
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=THEMES.len()).contains(n))
            .map(|n| n - 1)
            .ok_or_else(|| {
                format!(
                    "Choose a theme from 1 to {}. See xemode --list.",
                    THEMES.len()
                )
            });
    }
    THEMES
        .iter()
        .position(|spec| spec.id == input)
        .ok_or_else(|| format!("Unknown theme '{input}'. See xemode --list."))
}
fn parse(args: impl Iterator<Item = String>) -> Result<(Mode, Option<u32>), String> {
    let mut args = args;
    let mut mode = None;
    let mut fps = None;
    while let Some(key) = args.next() {
        match key.as_str() {
            "--help" if mode.is_none() => mode = Some(Mode::Help),
            "--list" if mode.is_none() => mode = Some(Mode::List),
            "--n" if mode.is_none() => mode = Some(Mode::Next),
            "--eco" if mode.is_none() => mode = Some(Mode::Eco),
            "--quality" if mode.is_none() => mode = Some(Mode::Quality),
            "--theme" | "--preview" if mode.is_none() => {
                let index = theme_index(&args.next().ok_or(USAGE)?)?;
                mode = Some(if key == "--theme" {
                    Mode::Background(index)
                } else {
                    Mode::Preview(index)
                });
            }
            "--cycle" if mode.is_none() => {
                let s = args
                    .next()
                    .and_then(|v| v.parse::<f64>().ok())
                    .filter(|v| v.is_finite() && *v > 0.)
                    .ok_or("--cycle needs a positive number of seconds")?;
                mode = Some(Mode::Cycle(s));
            }
            "--fps" if fps.is_none() => {
                fps = Some(
                    args.next()
                        .and_then(|v| v.parse::<i64>().ok())
                        .ok_or("--fps needs an integer")?
                        .clamp(15, 60) as u32,
                )
            }
            _ => return Err(USAGE.into()),
        }
    }
    if fps.is_some() && !matches!(mode, Some(Mode::Preview(_) | Mode::Cycle(_))) {
        return Err("--fps only applies to --preview and --cycle.".into());
    }
    Ok((mode.unwrap_or(Mode::Help), fps))
}

fn preview_fps(fps: Option<u32>) -> u32 {
    fps.unwrap_or_else(|| {
        if env::current_exe().is_ok_and(|p| p.with_file_name(xemode::ECO_MARKER).is_file()) {
            15
        } else {
            30
        }
    })
}
fn fade(elapsed: f64, period: f64) -> f32 {
    let edge = (period * 0.2).min(0.38);
    smooth(0., 1., (elapsed.min(period - elapsed) / edge) as f32)
}
fn play(start: usize, cycle: Option<f64>, fps: u32) -> io::Result<()> {
    let session = terminal::Session::enter()?;
    let mut out = io::stdout().lock();
    let mut diff = Diff::default();
    let mut id = start;
    let (mut w, mut h) = session.size()?;
    let mut art = (THEMES[id].init)(w, h);
    let mut c = Canvas::new(w, h, THEMES[id].palette);
    let mut last = Instant::now();
    let mut elapsed = 0.;
    let tick = Duration::from_secs_f64(1. / fps as f64);
    let mut next = last;
    while !terminal::interrupted() {
        let now = Instant::now();
        let mut dt = now.duration_since(last).as_secs_f64();
        last = now;
        elapsed += dt;
        let size = session.size()?;
        if let Some(period) = cycle
            && elapsed >= period
        {
            id = (id + ((elapsed / period).floor() % THEMES.len() as f64) as usize) % THEMES.len();
            elapsed %= period;
            dt = elapsed;
            (w, h) = size;
            art = (THEMES[id].init)(w, h);
            c = Canvas::new(w, h, THEMES[id].palette);
        } else if size != (w, h) {
            (w, h) = size;
            art.resize(w, h);
            c = Canvas::new(w, h, THEMES[id].palette)
        }
        art.update(dt as f32);
        c.reset();
        art.render(&mut c);
        if let Some(period) = cycle {
            c.fade(fade(elapsed, period))
        }
        let bytes = diff.encode(&c).as_bytes();
        if !bytes.is_empty() {
            out.write_all(bytes)?;
            out.flush()?;
        }
        next += tick;
        let now = Instant::now();
        if next > now {
            thread::park_timeout(next - now)
        } else {
            next = now
        }
    }
    Ok(())
}
fn apply_background(args: &[&str]) -> ExitCode {
    // Run the same installer-local settings writer as the menu. Never acquire
    // the screen buffer or start a renderer for a shell background.
    match env::current_exe().and_then(|path| {
        Command::new(path.with_file_name("xemode-settings.exe"))
            .args(args)
            .status()
    }) {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("Could not run xemode-settings.exe: {err}. Run Xemode Setup again.");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let (mode, fps) = match parse(env::args().skip(1)) {
        Ok(opts) => opts,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = match mode {
        Mode::Help => {
            println!("{USAGE}");
            Ok(())
        }
        Mode::List => {
            for (i, spec) in THEMES.iter().enumerate() {
                println!("{:>2}  {:<28}  {}", i + 1, spec.id, spec.name)
            }
            Ok(())
        }
        Mode::Background(index) => return apply_background(&["apply", THEMES[index].id]),
        Mode::Next => return apply_background(&["next"]),
        Mode::Eco => return apply_background(&["eco"]),
        Mode::Quality => return apply_background(&["quality"]),
        Mode::Preview(index) => play(index, None, preview_fps(fps)),
        Mode::Cycle(period) => play(0, Some(period), preview_fps(fps)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Open a Windows console with VT support: {e}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cli() {
        let parse = |s: &str| super::parse(s.split_whitespace().map(String::from));
        assert_eq!(parse("--help").unwrap(), (Mode::Help, None));
        assert_eq!(parse(""), parse("--help"));
        let reef = THEMES.iter().position(|s| s.id == "reef").unwrap();
        assert_eq!(parse("--theme 1"), parse("--theme reef"));
        assert_eq!(
            parse("--preview 06 --fps 45"),
            parse("--preview blossom --fps 45")
        );
        assert_eq!(parse("--theme 24"), parse("--theme cosmic_hourglass"));
        assert_eq!(parse("--n").unwrap(), (Mode::Next, None));
        assert_eq!(
            parse("--theme reef").unwrap(),
            (Mode::Background(reef), None)
        );
        assert_eq!(
            parse("--preview reef --fps 45").unwrap(),
            (Mode::Preview(reef), Some(45))
        );
        assert_eq!(parse("--cycle 2.5").unwrap(), (Mode::Cycle(2.5), None));
        assert_eq!(parse("--fps 8 --cycle 2").unwrap().1, Some(15));
        assert_eq!(parse("--cycle 1 --fps 120").unwrap().1, Some(60));
        for cmd in [
            "--cycle 0",
            "--help --n",
            "--theme 6 --help",
            "--help --fps 15",
            "--eco --quality",
            "--eco --fps 15",
            "--quality --n",
            "--cycle NaN",
            "--cycle -2",
            "--list --cycle 4",
            "--theme missing",
            "--theme 0",
            "--preview 25",
            "--theme -1",
            "--preview 10000000000000000000000",
            "--n --theme reef",
            "--n --fps 30",
            "--n 1",
            "--theme reef --fps 45",
            "--theme reef --preview city",
            "--preview missing",
            "--cycle 5 --fps x",
        ] {
            assert!(parse(cmd).is_err())
        }
        assert_eq!(fade(0., 4.), 0.);
        assert_eq!(fade(2., 4.), 1.);
        assert_eq!(fade(4., 4.), 0.);
    }
}
