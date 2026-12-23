use crate::{Canvas, Cell, Color};
use std::fmt::Write;

#[derive(Default)]
pub struct Diff {
    prev: Vec<Cell>,
    w: usize,
    buf: String,
    pub changed: usize,
}
fn rgb(buf: &mut String, code: u8, c: Color) {
    write!(
        buf,
        "\x1b[{code};2;{};{};{}m",
        c >> 16,
        (c >> 8) & 255,
        c & 255
    )
    .unwrap()
}
impl Diff {
    /// Only invalidated runs become VT output. Previous frame and bytes are reused.
    pub fn encode(&mut self, canvas: &Canvas) -> &str {
        if self.w != canvas.w || self.prev.len() != canvas.cells.len() {
            self.w = canvas.w;
            self.prev.clear();
            self.prev.resize(canvas.cells.len(), Cell::default());
        }
        let buf = &mut self.buf;
        buf.clear();
        self.changed = 0;
        let (mut fg, mut bg) = (u32::MAX, u32::MAX);
        let mut contiguous = false;
        for (i, (prev, new)) in self.prev.iter_mut().zip(&canvas.cells).enumerate() {
            if prev == new {
                contiguous = false;
                continue;
            }
            if self.changed == 0 {
                buf.push_str("\x1b[?2026h")
            }
            if !contiguous || i % self.w == 0 {
                write!(buf, "\x1b[{};{}H", i / self.w + 1, i % self.w + 1).unwrap()
            }
            if bg != new.bg {
                bg = new.bg;
                rgb(buf, 48, bg)
            }
            if new.ch != ' ' && fg != new.fg {
                fg = new.fg;
                rgb(buf, 38, fg)
            }
            buf.push(new.ch);
            contiguous = true;
            self.changed += 1;
            *prev = *new;
        }
        if self.changed > 0 {
            buf.push_str("\x1b[?2026l")
        }
        buf
    }
}
