mod terminal;
use ambient::{Canvas, Diff, THEMES, smooth};
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};

const USAGE: &str = "ambient --list | --theme <id> [--fps <n>] | --cycle <seconds> [--fps <n>]";
#[derive(Debug, PartialEq)]
enum Mode {
    List,
    Single(usize),
    Cycle(f64),
}
fn parse(args: impl Iterator<Item = String>) -> Result<(Mode, u32), String> {
    let mut args = args;
    let mut mode = None;
    let mut fps = None;
    while let Some(key) = args.next() {
        match key.as_str() {
            "--list" if mode.is_none() => mode = Some(Mode::List),
            "--theme" if mode.is_none() => {
                let id = args.next().ok_or(USAGE)?;
                mode = Some(Mode::Single(
                    THEMES
                        .iter()
                        .position(|s| s.id == id)
                        .ok_or_else(|| format!("Unknown theme '{id}'. See ambient --list."))?,
                ));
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
    if mode == Some(Mode::List) && fps.is_some() {
        return Err(USAGE.into());
    }
    Ok((mode.ok_or(USAGE)?, fps.unwrap_or(30)))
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
fn main() -> ExitCode {
    let (mode, fps) = match parse(env::args().skip(1)) {
        Ok(opts) => opts,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = match mode {
        Mode::List => {
            for spec in THEMES {
                println!("{:<28}  {}", spec.id, spec.name)
            }
            Ok(())
        }
        Mode::Single(index) => play(index, None, fps),
        Mode::Cycle(period) => play(0, Some(period), fps),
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
        assert_eq!(parse("--cycle 2.5").unwrap(), (Mode::Cycle(2.5), 30));
        assert_eq!(parse("--fps 8 --cycle 2").unwrap().1, 15);
        assert_eq!(parse("--cycle 1 --fps 120").unwrap().1, 60);
        for cmd in [
            "--cycle 0",
            "--cycle NaN",
            "--cycle -2",
            "--list --cycle 4",
            "--theme missing",
            "--cycle 5 --fps x",
        ] {
            assert!(parse(cmd).is_err())
        }
        assert_eq!(fade(0., 4.), 0.);
        assert_eq!(fade(2., 4.), 1.);
        assert_eq!(fade(4., 4.), 0.);
    }
}
