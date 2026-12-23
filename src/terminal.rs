//! Narrow Win32 console boundary. Do not change the caller's code pages permanently.
use std::{
    ffi::c_void,
    io::{self, Write},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};
type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Info {
    size: [i16; 2],
    cursor: [i16; 2],
    attr: u16,
    window: [i16; 4],
    maximum: [i16; 2],
}
#[repr(C)]
#[derive(Default)]
struct Cursor {
    size: u32,
    visible: i32,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetStdHandle(which: u32) -> Handle;
    fn GetConsoleMode(h: Handle, m: *mut u32) -> i32;
    fn SetConsoleMode(h: Handle, m: u32) -> i32;
    fn GetConsoleScreenBufferInfo(h: Handle, info: *mut Info) -> i32;
    fn GetConsoleCursorInfo(h: Handle, info: *mut Cursor) -> i32;
    fn SetConsoleCursorInfo(h: Handle, info: *const Cursor) -> i32;
    fn GetConsoleOutputCP() -> u32;
    fn SetConsoleOutputCP(code: u32) -> i32;
    fn SetConsoleCtrlHandler(cb: extern "system" fn(u32) -> i32, add: i32) -> i32;
}
static EXIT: AtomicBool = AtomicBool::new(false);
static RENDER: OnceLock<thread::Thread> = OnceLock::new();
extern "system" fn interrupt(event: u32) -> i32 {
    if event > 1 {
        return 0;
    }
    EXIT.store(true, Ordering::Release);
    if let Some(t) = RENDER.get() {
        t.unpark()
    }
    1
}
pub fn interrupted() -> bool {
    EXIT.load(Ordering::Acquire)
}
fn ok(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
pub struct Session {
    input: Handle,
    output: Handle,
    im: u32,
    om: u32,
    cp: u32,
    cursor: Cursor,
    active: bool,
}
impl Session {
    pub fn enter() -> io::Result<Self> {
        // SAFETY: standard handles are borrowed; all output pointers refer to initialized storage.
        unsafe {
            let input = GetStdHandle(-10i32 as u32);
            let output = GetStdHandle(-11i32 as u32);
            let (mut im, mut om, mut cursor) = (0, 0, Cursor::default());
            ok(GetConsoleMode(input, &mut im))?;
            ok(GetConsoleMode(output, &mut om))?;
            ok(GetConsoleCursorInfo(output, &mut cursor))?;
            let mut session = Self {
                input,
                output,
                im,
                om,
                cp: GetConsoleOutputCP(),
                cursor,
                active: false,
            };
            RENDER.get_or_init(thread::current);
            ok(SetConsoleCtrlHandler(interrupt, 1))?;
            ok(SetConsoleMode(input, im | 1))?;
            ok(SetConsoleMode(output, om | 1 | 4))?;
            ok(SetConsoleOutputCP(65001))?;
            session.active = true;
            let mut out = io::stdout().lock();
            out.write_all(b"\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[0m")?;
            out.flush()?;
            // ConPTY can forward DECTCEM while leaving the console API flag visible.
            let hidden = Cursor {
                size: session.cursor.size,
                visible: 0,
            };
            ok(SetConsoleCursorInfo(output, &hidden))?;
            Ok(session)
        }
    }
    pub fn size(&self) -> io::Result<(usize, usize)> {
        let mut info = Info::default();
        unsafe {
            ok(GetConsoleScreenBufferInfo(self.output, &mut info))?;
        }
        let [x, y, r, b] = info.window;
        Ok((((r - x) as usize + 1).max(1), ((b - y) as usize + 1).max(1)))
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.active {
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[?2026l\x1b[0m\x1b[?7h\x1b[?25h\x1b[?1049l");
            let _ = out.flush();
        }
        unsafe {
            SetConsoleCursorInfo(self.output, &self.cursor);
            SetConsoleOutputCP(self.cp);
            SetConsoleMode(self.output, self.om);
            SetConsoleMode(self.input, self.im);
            SetConsoleCtrlHandler(interrupt, 0);
        }
    }
}
