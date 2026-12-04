//! The terminal itself: its size, its modes, its background colour, and putting everything
//! back on Ctrl-C. Calls libc directly, to stay dependency-free, and shells out to `stty` on
//! the few systems whose termios layout it doesn't know.

use std::io::{self, IsTerminal, Read, Write};
use std::time::{Duration, Instant};

/// The width tinsel lays text out in: the terminal's, capped at 76 columns so lines stay
/// readable. What [`markdown`](fn@crate::markdown), cards and messages wrap to.
pub fn content_width() -> usize {
    width().min(76)
}

/// Columns in the terminal tinsel draws on (stdout, or the [`Target`](crate::Target)), falling
/// back to `$COLUMNS`, then 80. For the width of a piece of text, see
/// [`text::width`](crate::text::width).
pub fn width() -> usize {
    measured_or(ioctl_size().map(|(cols, _)| cols), "COLUMNS", 80)
}

/// Rows in the terminal tinsel draws on, falling back to `$LINES`, then 24.
/// Whether a switch like `TINSEL_NO_FOCUS` is on: set to anything, as long as it isn't
/// empty, the way `NO_COLOR` is read.
#[cfg(feature = "live")]
pub(crate) fn env_flag(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty())
}

pub(crate) fn height() -> usize {
    measured_or(ioctl_size().map(|(_, rows)| rows), "LINES", 24)
}

/// What the terminal measured, or else what the environment variable `var` says, or else
/// `default`.
fn measured_or(measured: Option<usize>, var: &str, default: usize) -> usize {
    measured
        .or_else(|| std::env::var(var).ok()?.parse().ok())
        .filter(|&n| n > 0)
        .unwrap_or(default)
}

/// Whether both ends are a terminal: stdout to draw a full-screen app on, and someone typing.
pub(crate) fn interactive() -> bool {
    if let Some(terminal) = crate::output::pretended_terminal() {
        return terminal;
    }
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// Whether the stream tinsel draws on (stdout, or the [`Target`](crate::Target)) and stdin
/// are both a terminal, so the terminal can be asked something and answer.
fn can_ask() -> bool {
    if let Some(terminal) = crate::output::pretended_terminal() {
        return terminal;
    }
    io::stdin().is_terminal() && crate::output::is_terminal()
}

/// The settings of the terminal on stdin, changed straight through termios on the systems
/// whose layout of it tinsel knows: macOS, and Linux but for MIPS, PowerPC, SPARC and the
/// like, where its numbers differ. Starting `stty` instead would bring process spawning into
/// every program and take a few milliseconds each time.
#[cfg(any(
    target_os = "macos",
    all(
        target_os = "linux",
        any(
            target_arch = "x86",
            target_arch = "x86_64",
            target_arch = "arm",
            target_arch = "aarch64",
            target_arch = "riscv64"
        )
    )
))]
mod tty {
    use std::io;

    #[cfg(target_os = "macos")]
    mod sys {
        pub type Flag = std::ffi::c_ulong;
        pub const VMIN: usize = 16;
        pub const VTIME: usize = 17;
        pub const ISIG: Flag = 0x80;
        pub const ICANON: Flag = 0x100;
        pub const ECHO: Flag = 0x8;
        pub const IEXTEN: Flag = 0x400;
        pub const ICRNL: Flag = 0x100;
        pub const IXON: Flag = 0x200;

        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct Termios {
            pub iflag: Flag,
            pub oflag: Flag,
            pub cflag: Flag,
            pub lflag: Flag,
            pub cc: [u8; 20],
            pub ispeed: Flag,
            pub ospeed: Flag,
        }

        const _: () = assert!(size_of::<Termios>() == 72);
    }

    #[cfg(target_os = "linux")]
    mod sys {
        pub type Flag = u32;
        pub const VMIN: usize = 6;
        pub const VTIME: usize = 5;
        pub const ISIG: Flag = 0o1;
        pub const ICANON: Flag = 0o2;
        pub const ECHO: Flag = 0o10;
        pub const IEXTEN: Flag = 0o100000;
        pub const ICRNL: Flag = 0o400;
        pub const IXON: Flag = 0o2000;

        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct Termios {
            pub iflag: Flag,
            pub oflag: Flag,
            pub cflag: Flag,
            pub lflag: Flag,
            pub line: u8,
            pub cc: [u8; 32],
            pub ispeed: u32,
            pub ospeed: u32,
        }

        const _: () = assert!(size_of::<Termios>() == 60);
    }

    use sys::*;

    /// The terminal's settings, as they were, to put back.
    #[derive(Clone, Copy)]
    pub(crate) struct Saved(Termios);

    pub(crate) fn save() -> io::Result<Saved> {
        save_on(0)
    }

    pub(crate) fn restore(saved: &Saved) {
        let _ = set(0, &saved.0);
    }

    /// Character-at-a-time input with no echo, reads giving up after 0.1s. `raw` also lets
    /// Ctrl-C, Ctrl-S, Ctrl-Q, Ctrl-V and Ctrl-O through as bytes, and Return come as `\r`.
    pub(crate) fn enter(from: &Saved, raw: bool) -> io::Result<()> {
        set(0, &changed(from.0, raw))
    }

    pub(super) fn save_on(fd: i32) -> io::Result<Saved> {
        let mut termios = std::mem::MaybeUninit::<Termios>::uninit();
        // SAFETY: Termios is laid out as this system's struct termios, which tcgetattr fills
        // in whole when it succeeds
        if unsafe { super::tcgetattr(fd, termios.as_mut_ptr().cast()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: filled in by tcgetattr above
        Ok(Saved(unsafe { termios.assume_init() }))
    }

    pub(super) fn changed(mut t: Termios, raw: bool) -> Termios {
        t.lflag &= !(ICANON | ECHO);
        if raw {
            t.lflag &= !(ISIG | IEXTEN);
            t.iflag &= !(IXON | ICRNL);
        }
        t.cc[VMIN] = 0;
        t.cc[VTIME] = 1;
        t
    }

    pub(super) fn set(fd: i32, t: &Termios) -> io::Result<()> {
        // SAFETY: a whole struct termios, laid out as this system's
        if unsafe { super::tcsetattr(fd, super::TCSANOW, (t as *const Termios).cast()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    impl Saved {
        #[cfg(test)]
        pub(super) fn termios(&self) -> Termios {
            self.0
        }
    }
}

/// [`tty`] through `stty`, where tinsel doesn't know the termios layout.
#[cfg(all(
    not(windows),
    not(any(
        target_os = "macos",
        all(
            target_os = "linux",
            any(
                target_arch = "x86",
                target_arch = "x86_64",
                target_arch = "arm",
                target_arch = "aarch64",
                target_arch = "riscv64"
            )
        )
    ))
))]
mod tty {
    use std::io;

    /// The terminal's settings, as `stty -g` gives them.
    pub(crate) struct Saved(String);

    /// The `stty` settings for raw mode. Beyond echo, line buffering and signals, flow control
    /// (`ixon`: Ctrl-S and Ctrl-Q) and the extended keys (`iexten`: Ctrl-V and Ctrl-O) are
    /// turned off, so those keys arrive too and Ctrl-S can't freeze the screen. `icrnl` goes as
    /// well, so Return comes as the `\r` it is (both `\r` and `\n` read as Enter).
    pub(super) const RAW: &[&str] = &[
        "-icanon", "-echo", "-isig", "-ixon", "-iexten", "-icrnl", "min", "0", "time", "1",
    ];
    const CBREAK: &[&str] = &["-icanon", "-echo", "min", "0", "time", "1"];

    pub(crate) fn save() -> io::Result<Saved> {
        stty(&["-g"]).map(Saved)
    }

    pub(crate) fn restore(saved: &Saved) {
        let _ = stty(&[&saved.0]);
    }

    pub(crate) fn enter(_: &Saved, raw: bool) -> io::Result<()> {
        stty(if raw { RAW } else { CBREAK }).map(drop)
    }

    /// Run `stty` against the terminal on stdin.
    pub(super) fn stty(args: &[&str]) -> io::Result<String> {
        use std::process::{Command, Stdio};
        let out = Command::new("stty")
            .args(args)
            .stdin(Stdio::inherit())
            .stderr(Stdio::null())
            .output()?;
        if !out.status.success() {
            return Err(io::Error::other("stty couldn't configure the terminal"));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
}

/// Character-at-a-time input with no echo, read with [`read_some`], for listening to the
/// terminal while something's drawn. Unlike [`RawMode`], Ctrl-C still interrupts. Several can
/// be held at once, by overlapping displays: the first changes the terminal and the last to be
/// dropped puts it back as it was before the first, whichever order they end in.
pub(crate) struct Cbreak(());

/// The terminal's settings before cbreak, for whichever [`Cbreak`] is dropped last.
#[cfg(not(windows))]
static CBREAK: Holders<Option<tty::Saved>> = Holders::new(None);
#[cfg(windows)]
static CBREAK: Holders<Option<win::Saved>> = Holders::new(None);

impl Cbreak {
    pub(crate) fn enter() -> io::Result<Cbreak> {
        CBREAK.try_hold(|saved| {
            #[cfg(not(windows))]
            {
                let before = tty::save()?;
                tty::enter(&before, false)?;
                *saved = Some(before);
            }
            #[cfg(windows)]
            {
                *saved = Some(win::enter(false)?);
            }
            Ok(())
        })?;
        Ok(Cbreak(()))
    }
}

impl Drop for Cbreak {
    fn drop(&mut self) {
        CBREAK.let_go(|saved| {
            let Some(saved) = saved.take() else { return };
            #[cfg(not(windows))]
            tty::restore(&saved);
            #[cfg(windows)]
            win::leave_raw(&saved);
        });
    }
}

/// Something process-wide that overlapping displays share, such as the terminal's settings or
/// the Ctrl-C handler: set up by the first to hold it and undone by the last to let go, in
/// whatever order they finish.
pub(crate) struct Holders<T> {
    held: std::sync::Mutex<(usize, T)>,
}

impl<T> Holders<T> {
    pub(crate) const fn new(state: T) -> Holders<T> {
        Holders {
            held: std::sync::Mutex::new((0, state)),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, (usize, T)> {
        self.held.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Hold it, running `first` if no one else does yet.
    pub(crate) fn hold(&self, first: impl FnOnce(&mut T)) {
        let _ = self.try_hold(|state| {
            first(state);
            Ok(())
        });
    }

    /// [`hold`](Holders::hold), unless `first` fails, which leaves it unheld.
    pub(crate) fn try_hold(&self, first: impl FnOnce(&mut T) -> io::Result<()>) -> io::Result<()> {
        let mut held = self.lock();
        if held.0 == 0 {
            first(&mut held.1)?;
        }
        held.0 += 1;
        Ok(())
    }

    /// Let go of it, running `last` if no one else holds it now. Letting go of what isn't held
    /// does nothing.
    pub(crate) fn let_go(&self, last: impl FnOnce(&mut T)) {
        let mut held = self.lock();
        if held.0 == 0 {
            return;
        }
        held.0 -= 1;
        if held.0 == 0 {
            last(&mut held.1);
        }
    }
}

/// Whatever's been typed, up to `buf`'s length, waiting at most 0.1s for it: 0 if nothing
/// came. For use in [`Cbreak`] or [`RawMode`].
pub(crate) fn read_some(buf: &mut [u8]) -> io::Result<usize> {
    #[cfg(windows)]
    if !win::key_waiting(100) {
        return Ok(0);
    }
    io::stdin().lock().read(buf)
}

/// [`read_some`], telling a terminal that's quiet from one that's gone. A quiet one gives
/// nothing after waiting 0.1s; one that's hung up (its window closed) gives nothing at once,
/// every time, which read on regardless would spin a core.
#[derive(Default)]
pub(crate) struct Keyboard {
    instant_nothings: u32,
}

impl Keyboard {
    pub(crate) fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let asked = Instant::now();
        let n = match read_some(buf) {
            // a signal (the window resizing, say) cut the wait short
            Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(0),
            read => read?,
        };
        self.saw(n, asked.elapsed())?;
        Ok(n)
    }

    fn saw(&mut self, n: usize, took: Duration) -> io::Result<()> {
        // only Unix reads wait; on Windows nothing can come back at once, from mouse events
        let instant = n == 0 && took < Duration::from_millis(20) && cfg!(unix);
        self.instant_nothings = if instant { self.instant_nothings + 1 } else { 0 };
        if self.instant_nothings >= 10 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the terminal closed"));
        }
        Ok(())
    }
}

/// Stdin read through [`read_some`], so reads give up after 0.1s everywhere.
#[cfg(feature = "live")]
pub(crate) struct TimedStdin;

#[cfg(feature = "live")]
impl Read for TimedStdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        read_some(buf)
    }
}

/// Whether the terminal answers questions and reports focus (OSC 11, mode 1004). On Unix,
/// most do, and the rest are waited for briefly. On Windows only Windows Terminal does, and
/// the console it replaced would make every program wait for answers that never come.
pub(crate) fn answers_queries() -> bool {
    !cfg!(windows) || std::env::var_os("WT_SESSION").is_some()
}

/// Single keypresses for prompts: no echo, no line buffering, Ctrl-C delivered as a byte (so
/// the terminal is always put back before leaving), and reads that give up after 0.1s so a
/// lone Esc can be told apart from the start of an arrow key. Undone when dropped.
pub(crate) struct RawMode {
    #[cfg(not(windows))]
    saved: tty::Saved,
    #[cfg(windows)]
    saved: win::Saved,
}

impl RawMode {
    pub(crate) fn enter() -> io::Result<RawMode> {
        #[cfg(not(windows))]
        {
            let saved = tty::save()?;
            tty::enter(&saved, true)?;
            Ok(RawMode { saved })
        }
        #[cfg(windows)]
        {
            Ok(RawMode {
                saved: win::enter(true)?,
            })
        }
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        #[cfg(not(windows))]
        tty::restore(&self.saved);
        #[cfg(windows)]
        win::leave_raw(&self.saved);
    }
}

/// Set when the window changes size, until [`resized`] is asked.
static RESIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Note each change of window size (SIGWINCH), for [`resized`] to report, rather than
/// waiting for the next look at the size. Returns the previous handler, to put back with
/// [`unwatch_resize`]. A handler someone else set is left in place, and then nothing is noted.
#[cfg(unix)]
pub(crate) fn watch_resize() -> Option<usize> {
    // SAFETY: on_resize only stores to an atomic, which is async-signal-safe
    let prev = unsafe { take_signal(SIGWINCH, on_resize, |prev| prev != SIG_DFL && prev != SIG_IGN) }?;
    Some(prev.handler())
}

#[cfg(unix)]
pub(crate) fn unwatch_resize(prev: Option<usize>) {
    if let Some(prev) = prev {
        // SAFETY: prev came from signal() itself, so it is a valid handler value
        unsafe { signal(SIGWINCH, prev) };
    }
}

#[cfg(unix)]
extern "C" fn on_resize(_: i32) {
    RESIZED.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Windows has no signal for it, so the size is only ever looked at.
#[cfg(not(unix))]
pub(crate) fn watch_resize() -> Option<usize> {
    None
}

#[cfg(not(unix))]
pub(crate) fn unwatch_resize(_: Option<usize>) {}

/// Whether the window has changed size since this was last asked.
pub(crate) fn resized() -> bool {
    RESIZED.swap(false, std::sync::atomic::Ordering::SeqCst)
}

/// One byte from the keyboard while in [`RawMode`], or `None` if nothing came within 0.1s.
pub(crate) fn read_byte() -> io::Result<Option<u8>> {
    let mut b = [0u8; 1];
    Ok((read_some(&mut b)? == 1).then_some(b[0]))
}

/// Ask the terminal for its background colour (OSC 11). Most modern terminals answer within
/// a few milliseconds; ones that don't are given 150ms.
pub(crate) fn query_background() -> Option<(u8, u8, u8)> {
    if !can_ask() || !answers_queries() {
        return None;
    }
    let cbreak = Cbreak::enter().ok()?;
    // asked on the stream tinsel draws on: with TINSEL_TARGET=stderr, stdout may be a pipe
    let mut out = crate::output::writer();
    let _ = out.write_all(b"\x1b]11;?\x1b\\");
    let _ = out.flush();
    let deadline = Instant::now() + Duration::from_millis(150);
    let mut reply = Vec::new();
    while Instant::now() < deadline {
        let mut b = [0u8; 64];
        let n = read_some(&mut b).unwrap_or(0);
        reply.extend_from_slice(&b[..n]);
        // the reply ends with BEL or ST (ESC \)
        if reply.ends_with(b"\x07") || reply.ends_with(b"\x1b\\") {
            break;
        }
    }
    drop(cbreak);
    parse_osc_color(&String::from_utf8_lossy(&reply))
}

/// `rgb:RRRR/GGGG/BBBB` (1-4 hex digits a channel) out of an OSC colour reply.
fn parse_osc_color(reply: &str) -> Option<(u8, u8, u8)> {
    let rgb = &reply[reply.find("rgb:")? + 4..];
    let mut channels = rgb.split('/').map(|c| {
        let hex: String = c.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        // more than four digits isn't a colour any terminal sends, and would overflow
        if hex.len() > 4 {
            return None;
        }
        let v = u64::from_str_radix(&hex, 16).ok()?;
        let max = (1u64 << (4 * hex.len())) - 1;
        Some((v * 255 / max) as u8)
    });
    Some((channels.next()??, channels.next()??, channels.next()??))
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
unsafe extern "C" {
    fn ioctl(fd: i32, request: std::ffi::c_ulong, ...) -> i32;
}

/// The terminal's columns and rows, if it could be asked: for [`doctor`](crate::doctor).
pub(crate) fn measured_size() -> Option<(usize, usize)> {
    ioctl_size()
}

/// Columns and rows of the terminal on stderr, where questions are drawn, which may be a
/// terminal while stdout is a pipe. Falls back as [`width`] and [`height`] do.
pub(crate) fn stderr_size() -> (usize, usize) {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let measured = ioctl_size_on(2).map(|(cols, rows, _)| (cols, rows)).or_else(ioctl_size);
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let measured = ioctl_size();
    (
        measured_or(measured.map(|(cols, _)| cols), "COLUMNS", 80),
        measured_or(measured.map(|(_, rows)| rows), "LINES", 24),
    )
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn ioctl_size() -> Option<(usize, usize)> {
    ioctl_size_on(crate::output::fd()).map(|(cols, rows, _)| (cols, rows))
}

/// The program's own name, used when nothing else is given.
pub(crate) fn program_name() -> String {
    let exe = std::env::current_exe().ok();
    let name = exe.as_deref().and_then(std::path::Path::file_stem);
    name.map_or("tinsel".into(), |s| s.to_string_lossy().into_owned())
}

/// How big one cell of the terminal is in pixels, where it says.
#[cfg(all(feature = "image", any(target_os = "macos", target_os = "linux")))]
pub(crate) fn cell_pixels() -> Option<(u32, u32)> {
    let (cols, rows, (x, y)) = ioctl_size_on(crate::output::fd())?;
    if cols == 0 || rows == 0 {
        return None;
    }
    // a terminal that gives fewer pixels than cells hasn't really said
    let cell = (u32::from(x) / cols as u32, u32::from(y) / rows as u32);
    (cell.0 > 0 && cell.1 > 0).then_some(cell)
}

#[cfg(all(feature = "image", not(any(target_os = "macos", target_os = "linux"))))]
pub(crate) fn cell_pixels() -> Option<(u32, u32)> {
    None
}

/// The size of the terminal open as `fd`, in cells, and in pixels where it says.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn ioctl_size_on(fd: i32) -> Option<(usize, usize, (u16, u16))> {
    #[repr(C)]
    #[allow(dead_code)]
    struct WinSize {
        rows: u16,
        cols: u16,
        xpixel: u16,
        ypixel: u16,
    }

    #[cfg(target_os = "macos")]
    const TIOCGWINSZ: std::ffi::c_ulong = 0x4008_7468;
    #[cfg(target_os = "linux")]
    const TIOCGWINSZ: std::ffi::c_ulong = 0x5413;

    let mut ws = WinSize {
        rows: 0,
        cols: 0,
        xpixel: 0,
        ypixel: 0,
    };
    // SAFETY: TIOCGWINSZ writes exactly one winsize struct through the pointer.
    let ok = unsafe { ioctl(fd, TIOCGWINSZ, &mut ws as *mut WinSize) } == 0;
    (ok && ws.cols > 0).then_some((ws.cols as usize, ws.rows as usize, (ws.xpixel, ws.ypixel)))
}

#[cfg(windows)]
fn ioctl_size() -> Option<(usize, usize)> {
    win::size()
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn ioctl_size() -> Option<(usize, usize)> {
    None
}

/// How far local time is ahead of UTC at `secs` since the epoch, in seconds, from the C
/// library's idea of the time zone. 0 where that can't be found.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn utc_offset_secs(secs: i64) -> i64 {
    #[repr(C)]
    struct Tm {
        fields: [i32; 9],
        gmtoff: std::ffi::c_long,
        zone: *const std::ffi::c_char,
    }
    unsafe extern "C" {
        fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm;
    }
    let mut tm = Tm {
        fields: [0; 9],
        gmtoff: 0,
        zone: std::ptr::null(),
    };
    // SAFETY: localtime_r fills one struct tm, whose leading fields have this layout on both
    // platforms; it returns null on failure, leaving gmtoff at 0.
    unsafe { localtime_r(&secs, &mut tm) };
    // c_long is 32 bits on some targets
    #[allow(clippy::unnecessary_cast)]
    let offset = tm.gmtoff as i64;
    offset
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(crate) fn utc_offset_secs(_: i64) -> i64 {
    0
}

/// Turn on escape-code handling for output in older Windows consoles. Elsewhere, and in
/// Windows Terminal, it's always on.
pub(crate) fn enable_escapes() {
    #[cfg(windows)]
    win::enable_escapes();
}

/// The Windows console API, for what Unix does with `stty` and `ioctl`.
#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::io;

    type Handle = *mut c_void;

    const STD_INPUT_HANDLE: u32 = -10i32 as u32;
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;
    const ENABLE_PROCESSED_INPUT: u32 = 0x0001;
    const ENABLE_LINE_INPUT: u32 = 0x0002;
    const ENABLE_ECHO_INPUT: u32 = 0x0004;
    const ENABLE_VIRTUAL_TERMINAL_INPUT: u32 = 0x0200;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    const WAIT_OBJECT_0: u32 = 0;
    const KEY_EVENT: u16 = 1;
    const CTRL_BREAK_EVENT: u32 = 1;
    const UTF8: u32 = 65001;

    #[repr(C)]
    #[derive(Default)]
    struct Coord {
        x: i16,
        y: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct ScreenBufferInfo {
        size: Coord,
        cursor: Coord,
        attributes: u16,
        left: i16,
        top: i16,
        right: i16,
        bottom: i16,
        max_size: Coord,
    }

    /// INPUT_RECORD, with its union read as a KEY_EVENT_RECORD (the largest member, 16 bytes).
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct InputRecord {
        kind: u16,
        _pad: u16,
        key_down: i32,
        repeat: u16,
        virtual_key: u16,
        scan_code: u16,
        ch: u16,
        control_state: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(which: u32) -> Handle;
        fn GetConsoleMode(h: Handle, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: Handle, mode: u32) -> i32;
        fn GetConsoleCP() -> u32;
        fn SetConsoleCP(cp: u32) -> i32;
        fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
        fn PeekConsoleInputW(h: Handle, buf: *mut InputRecord, len: u32, read: *mut u32) -> i32;
        fn ReadConsoleInputW(h: Handle, buf: *mut InputRecord, len: u32, read: *mut u32) -> i32;
        fn GetConsoleScreenBufferInfo(h: Handle, info: *mut ScreenBufferInfo) -> i32;
        fn WriteConsoleInputW(h: Handle, buf: *const InputRecord, len: u32, written: *mut u32) -> i32;
        fn WriteFile(h: Handle, buf: *const u8, len: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
        fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }

    pub(super) struct Saved {
        input: u32,
        error: u32,
        code_page: u32,
    }

    fn mode(h: Handle) -> io::Result<u32> {
        let mut m = 0;
        // SAFETY: GetConsoleMode writes one u32 through the pointer.
        if unsafe { GetConsoleMode(h, &mut m) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(m)
    }

    /// Keys a character at a time, unechoed, as escape sequences. `raw` also turns Ctrl-C
    /// into a key rather than an interruption.
    pub(super) fn enter(raw: bool) -> io::Result<Saved> {
        let mut off = ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT;
        if raw {
            off |= ENABLE_PROCESSED_INPUT;
        }
        // SAFETY: these calls only read and set console flags on standard handles.
        unsafe {
            let (input, error) = (GetStdHandle(STD_INPUT_HANDLE), GetStdHandle(STD_ERROR_HANDLE));
            let saved = Saved {
                input: mode(input)?,
                error: mode(error).unwrap_or(0),
                code_page: GetConsoleCP(),
            };
            let raw = (saved.input & !off) | ENABLE_VIRTUAL_TERMINAL_INPUT;
            if SetConsoleMode(input, raw) == 0 {
                return Err(io::Error::last_os_error());
            }
            SetConsoleMode(error, saved.error | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            SetConsoleCP(UTF8);
            Ok(saved)
        }
    }

    pub(super) fn leave_raw(saved: &Saved) {
        // SAFETY: as above, restoring values read earlier.
        unsafe {
            SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), saved.input);
            SetConsoleMode(GetStdHandle(STD_ERROR_HANDLE), saved.error);
            SetConsoleCP(saved.code_page);
        }
    }

    /// Wait up to `ms` for a keypress that will produce a character, throwing away events that
    /// won't (key releases, focus and mouse events), which would otherwise leave a read blocked.
    pub(super) fn key_waiting(ms: u32) -> bool {
        // SAFETY: the record buffer is one element long, matching the length passed.
        unsafe {
            let input = GetStdHandle(STD_INPUT_HANDLE);
            if WaitForSingleObject(input, ms) != WAIT_OBJECT_0 {
                return false;
            }
            loop {
                let mut rec = InputRecord::default();
                let mut n = 0;
                if PeekConsoleInputW(input, &mut rec, 1, &mut n) == 0 || n == 0 {
                    return false;
                }
                if rec.kind == KEY_EVENT && rec.key_down != 0 && rec.ch != 0 {
                    return true;
                }
                ReadConsoleInputW(input, &mut rec, 1, &mut n);
            }
        }
    }

    pub(super) fn size() -> Option<(usize, usize)> {
        let mut info = ScreenBufferInfo::default();
        let which = if crate::output::fd() == 2 {
            STD_ERROR_HANDLE
        } else {
            STD_OUTPUT_HANDLE
        };
        // SAFETY: GetConsoleScreenBufferInfo fills one struct through the pointer.
        let ok = unsafe { GetConsoleScreenBufferInfo(GetStdHandle(which), &mut info) } != 0;
        let w = (info.right - info.left + 1) as usize;
        let h = (info.bottom - info.top + 1) as usize;
        (ok && w > 0).then_some((w, h))
    }

    /// The console's input mode, to put back after a Ctrl-C.
    pub(super) fn input_mode() -> Option<u32> {
        // SAFETY: as above.
        mode(unsafe { GetStdHandle(STD_INPUT_HANDLE) }).ok()
    }

    pub(super) fn set_input_mode(m: u32) {
        // SAFETY: as above, with a mode read earlier.
        unsafe { SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), m) };
    }

    /// Write straight to stdout (`fd` 1) or stderr (2), past std's lock on them, which a
    /// thread drawing a frame may be holding when Ctrl-C comes.
    pub(super) fn write_raw(fd: i32, bytes: &[u8]) {
        let which = if fd == 2 { STD_ERROR_HANDLE } else { STD_OUTPUT_HANDLE };
        let mut n = 0;
        // SAFETY: WriteFile reads `bytes.len()` bytes from the pointer and writes one u32.
        unsafe {
            WriteFile(
                GetStdHandle(which),
                bytes.as_ptr(),
                bytes.len() as u32,
                &mut n,
                std::ptr::null_mut(),
            )
        };
    }

    /// Called on a thread of its own when Ctrl-C or Ctrl-Break is pressed. Anything else
    /// (the window closing, logging off) is left to the next handler.
    pub(super) unsafe extern "system" fn on_ctrl(kind: u32) -> i32 {
        if kind > CTRL_BREAK_EVENT {
            return 0;
        }
        super::interrupted()
    }

    /// Start or stop handling Ctrl-C. Handlers stack, so each start is undone by one stop.
    pub(super) fn handle_ctrl_c(on: bool) -> bool {
        // SAFETY: on_ctrl has the signature the console calls handlers with.
        unsafe { SetConsoleCtrlHandler(Some(on_ctrl), i32::from(on)) != 0 }
    }

    /// Ctrl-C and Ctrl-Break taken and dropped, so this process lives through them.
    unsafe extern "system" fn swallow(kind: u32) -> i32 {
        i32::from(kind <= CTRL_BREAK_EVENT)
    }

    /// Start or stop living through Ctrl-C. Unlike ignoring it, which commands started
    /// meanwhile inherit, a handler isn't passed on, so they can still be stopped with it.
    pub(super) fn pass_ctrl_c(on: bool) -> bool {
        // SAFETY: swallow has the signature the console calls handlers with.
        unsafe { SetConsoleCtrlHandler(Some(swallow), i32::from(on)) != 0 }
    }

    /// Type `text` into the console's input, as key presses. Escape sequences are left out:
    /// the shell reads keys, not sequences, and would take their Esc as a press of Esc.
    pub(super) fn push_back(text: &str) {
        let text = crate::text::strip_ansi(text);
        let records: Vec<InputRecord> = text
            .chars()
            .filter(|&c| c == '\r' || !c.is_control())
            .collect::<String>()
            .encode_utf16()
            .map(|ch| InputRecord {
                kind: KEY_EVENT,
                key_down: 1,
                repeat: 1,
                ch,
                ..InputRecord::default()
            })
            .collect();
        if records.is_empty() {
            return;
        }
        let mut n = 0;
        // SAFETY: WriteConsoleInputW reads `records.len()` records and writes one u32.
        unsafe {
            WriteConsoleInputW(
                GetStdHandle(STD_INPUT_HANDLE),
                records.as_ptr(),
                records.len() as u32,
                &mut n,
            )
        };
    }

    pub(super) fn enable_escapes() {
        for which in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            // SAFETY: as above.
            unsafe {
                let h = GetStdHandle(which);
                if let Ok(m) = mode(h) {
                    SetConsoleMode(h, m | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
                }
            }
        }
    }
}

/// Put bytes back into the terminal's input queue, so keys typed while tinsel was reading
/// stdin reach the shell afterwards. Best effort: Linux 6.2 and later refuse TIOCSTI unless
/// `dev.tty.legacy_tiocsti` is set, and then the keys are lost; nothing else can put them back.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[cfg(feature = "live")]
pub(crate) fn push_back_input(bytes: &[u8]) {
    push_back_to(0, bytes);
}

/// [`push_back_input`], to the terminal open as `fd`.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[cfg(feature = "live")]
fn push_back_to(fd: i32, bytes: &[u8]) {
    #[cfg(target_os = "macos")]
    const TIOCSTI: std::ffi::c_ulong = 0x8001_7472;
    #[cfg(target_os = "linux")]
    const TIOCSTI: std::ffi::c_ulong = 0x5412;
    for b in bytes {
        // SAFETY: TIOCSTI reads one byte through the pointer.
        if unsafe { ioctl(fd, TIOCSTI, b as *const u8) } != 0 {
            return;
        }
    }
}

#[cfg(windows)]
#[cfg(feature = "live")]
pub(crate) fn push_back_input(bytes: &[u8]) {
    win::push_back(&String::from_utf8_lossy(bytes));
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
#[cfg(feature = "live")]
pub(crate) fn push_back_input(_: &[u8]) {}

// MARK: - Ctrl-C

/// While it lives, Ctrl-C reaches a command the program is running (an editor, a pager, a
/// login) and not the program itself, which carries on once the command is done.
pub(crate) struct PassCtrlC {
    #[cfg(unix)]
    prev: usize,
    #[cfg(windows)]
    set: bool,
}

/// A handler that does nothing, rather than ignoring the signal: commands inherit an ignored
/// signal, so Ctrl-C couldn't stop them either, while a handler is reset for them.
#[cfg(unix)]
extern "C" fn pass(_: i32) {}

#[cfg(unix)]
const SIG_ERR: usize = usize::MAX;

impl PassCtrlC {
    pub(crate) fn new() -> PassCtrlC {
        PassCtrlC {
            // SAFETY: `pass` does nothing at all, which is async-signal-safe
            #[cfg(unix)]
            prev: unsafe { signal(SIGINT, pass as extern "C" fn(i32) as usize) },
            #[cfg(windows)]
            set: win::pass_ctrl_c(true),
        }
    }
}

impl Drop for PassCtrlC {
    fn drop(&mut self) {
        #[cfg(unix)]
        if self.prev != SIG_ERR {
            // SAFETY: the previous handler, as signal() returned it
            unsafe { signal(SIGINT, self.prev) };
        }
        #[cfg(windows)]
        if self.set {
            win::pass_ctrl_c(false);
        }
    }
}

/// What Ctrl-C does while tinsel draws something live: a spinner, progress bar, steps, a
/// [`Region`](crate::Region) or the help pager. Set with [`set_ctrl_c`].
///
/// On Unix, a Ctrl-C handler the program set before the drawing started (with the `ctrlc`
/// crate or `tokio::signal`, say) is left in place, whatever this says, as is a Ctrl-C the
/// program ignores; tinsel only steps in where Ctrl-C would otherwise end the program.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CtrlC {
    /// Put the terminal back and end the program as Ctrl-C would have: on Unix by the signal
    /// itself, so a shell sees it was interrupted (status 130) and stops a loop running it,
    /// and on Windows with exit code 130. The default.
    Exit,
    /// The same, printing this line on the way out, so the program can say what was stopped.
    ExitWith(String),
    /// Leave Ctrl-C to the program's own handler, so it can stop its work its own way. The
    /// terminal is put back when the drawing ends, as usual.
    Leave,
}

static LEAVE_CTRL_C: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The line to print on the way out, leaked so the signal handler only ever reads it.
static CTRL_C_LINE: std::sync::atomic::AtomicPtr<Vec<u8>> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// Choose what Ctrl-C does while tinsel draws something live. Call it early in `main`.
///
/// ```
/// tinsel::set_ctrl_c(tinsel::CtrlC::ExitWith("stopped: nothing was changed".into()));
/// ```
pub fn set_ctrl_c(how: CtrlC) {
    use std::sync::atomic::Ordering::SeqCst;
    LEAVE_CTRL_C.store(how == CtrlC::Leave, SeqCst);
    let line = match how {
        CtrlC::ExitWith(line) => Box::into_raw(Box::new(format!("{line}\n").into_bytes())),
        CtrlC::Exit | CtrlC::Leave => std::ptr::null_mut(),
    };
    // the old line is left alone: the handler may be reading it right now
    CTRL_C_LINE.store(line, SeqCst);
}

/// While tinsel has the cursor hidden or the terminal in a special mode, Ctrl-C would leave
/// the user's shell that way. Overlapping displays share one handler: the first sets it and
/// the last to finish puts back what was there before. A handler the program set itself, or
/// a Ctrl-C it ignores, is left alone. Returns something when this display holds the guard,
/// for [`restore_interrupt`] to let go of.
#[cfg(unix)]
pub(crate) fn guard_interrupt() -> Option<usize> {
    if LEAVE_CTRL_C.load(std::sync::atomic::Ordering::SeqCst) {
        return None;
    }
    INTERRUPT.hold(|prev| {
        // SAFETY: on_interrupt only calls async-signal-safe functions
        *prev = unsafe { take_signal(SIGINT, on_interrupt, |prev| prev != SIG_DFL) };
    });
    Some(0)
}

#[cfg(unix)]
pub(crate) fn restore_interrupt(held: Option<usize>) {
    if held.is_none() {
        return;
    }
    INTERRUPT.let_go(|prev| {
        if let Some(prev) = prev.take() {
            // SAFETY: prev is what sigaction (or signal) gave back, so it is a valid handler
            unsafe { put_back_signal(SIGINT, &prev) };
        }
    });
}

/// What SIGINT did before tinsel's handler, while any display holds it.
#[cfg(unix)]
static INTERRUPT: Holders<Option<Disposition>> = Holders::new(None);

/// Snapshot the terminal's settings so the Ctrl-C handler can restore them. The snapshot is
/// kept as opaque bytes: tcsetattr is safe to call from a signal handler, `stty` isn't, and
/// handing back exactly what tcgetattr gave means never needing to know the struct's layout.
/// Overlapping displays share it: the first takes it, so a later one doesn't mistake an
/// earlier one's raw mode for how the terminal was, and it's kept until the last lets go.
pub(crate) fn remember_terminal() {
    restore_at_exit();
    TERMINAL.hold(|()| save_terminal());
}

pub(crate) fn forget_terminal() {
    TERMINAL.let_go(|()| HAVE_SAVED.store(false, std::sync::atomic::Ordering::SeqCst));
}

/// Who holds the saved terminal settings.
static TERMINAL: Holders<()> = Holders::new(());

#[cfg(unix)]
fn save_terminal() {
    // SAFETY: the buffer is larger than any platform's termios struct, and HAVE_SAVED is
    // false while no one holds it, so no handler is reading it
    let ok = unsafe { tcgetattr(0, (&raw mut SAVED_TERMIOS).cast()) } == 0;
    HAVE_SAVED.store(ok, std::sync::atomic::Ordering::SeqCst);
}

/// Put back the settings [`remember_terminal`] saved, if any, and stop focus reports.
#[cfg(unix)]
pub(crate) fn restore_saved_terminal() {
    if HAVE_SAVED.swap(false, std::sync::atomic::Ordering::SeqCst) {
        // SAFETY: SAVED_TERMIOS holds exactly what tcgetattr wrote.
        unsafe { tcsetattr(0, TCSANOW, (&raw const SAVED_TERMIOS).cast()) };
    }
    crate::output::write(std::str::from_utf8(RESTORE).unwrap_or_default());
}

#[cfg(unix)]
const SIGINT: i32 = 2;
#[cfg(unix)]
const SIGHUP: i32 = 1;
#[cfg(unix)]
const SIGTERM: i32 = 15;
#[cfg(unix)]
const SIG_DFL: usize = 0;
#[cfg(unix)]
const SIG_IGN: usize = 1;
/// 28 on Linux, macOS and the BSDs, but for Linux on MIPS.
#[cfg(all(unix, not(any(target_arch = "mips", target_arch = "mips64"))))]
const SIGWINCH: i32 = 28;
#[cfg(all(unix, any(target_arch = "mips", target_arch = "mips64")))]
const SIGWINCH: i32 = 20;
#[cfg(unix)]
const TCSANOW: i32 = 0;
/// 1 on Linux, but for MIPS and SPARC; 2 on macOS and the BSDs.
#[cfg(all(
    target_os = "linux",
    not(any(
        target_arch = "mips",
        target_arch = "mips64",
        target_arch = "sparc",
        target_arch = "sparc64"
    ))
))]
const SIG_UNBLOCK: i32 = 1;
#[cfg(all(
    unix,
    not(all(
        target_os = "linux",
        not(any(
            target_arch = "mips",
            target_arch = "mips64",
            target_arch = "sparc",
            target_arch = "sparc64"
        ))
    ))
))]
const SIG_UNBLOCK: i32 = 2;

/// A sigset_t, as big as any platform's (Linux's 1024 bits; macOS uses the first 32), a
/// signal's bit at `sig - 1` counting from the low bit of the first word.
#[cfg(unix)]
type SigSet = [usize; 1024 / usize::BITS as usize];

#[cfg(unix)]
static mut SAVED_TERMIOS: [u8; 256] = [0; 256];
static HAVE_SAVED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The console's input mode, saved for Ctrl-C to put back.
#[cfg(windows)]
static SAVED_MODE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// What Ctrl-C writes on its way out: focus reports off, the cursor back, line wrapping on,
/// and bracketed paste off, which a prompt may have turned on (harmless if it hadn't).
const RESTORE: &[u8] = b"\x1b[?1004l\x1b[?25h\x1b[?7h\x1b[?2004l";

#[cfg(unix)]
unsafe extern "C" {
    fn signal(sig: i32, handler: usize) -> usize;
    fn write(fd: i32, buf: *const std::ffi::c_void, count: usize) -> isize;
    fn _exit(code: i32) -> !;
    fn raise(sig: i32) -> i32;
    fn pthread_sigmask(how: i32, set: *const SigSet, old: *mut SigSet) -> i32;
    fn tcgetattr(fd: i32, termios: *mut u8) -> i32;
    fn tcsetattr(fd: i32, action: i32, termios: *const u8) -> i32;
    fn atexit(f: extern "C" fn()) -> i32;
}

// MARK: - Signal handlers, kept whole

/// struct sigaction as the C library takes it, where its layout is known: handler, mask and
/// flags, so a handler can be put back exactly as it was. Elsewhere only `signal` is used,
/// which keeps the handler but not its flags.
#[cfg(target_vendor = "apple")]
#[repr(C)]
#[derive(Clone, Copy)]
struct SigAction {
    handler: usize,
    mask: u32,
    flags: i32,
}

/// Linux's generic layout, which glibc and musl share on these architectures (MIPS, SPARC and
/// s390x order theirs differently).
#[cfg(all(
    target_os = "linux",
    any(
        target_arch = "x86",
        target_arch = "x86_64",
        target_arch = "arm",
        target_arch = "aarch64",
        target_arch = "riscv64",
        target_arch = "powerpc",
        target_arch = "powerpc64",
        target_arch = "loongarch64"
    )
))]
#[repr(C)]
#[derive(Clone, Copy)]
struct SigAction {
    handler: usize,
    mask: SigSet,
    flags: i32,
    restorer: usize,
}

#[cfg(target_vendor = "apple")]
const SA_RESTART: i32 = 0x0002;
#[cfg(target_os = "linux")]
const SA_RESTART: i32 = 0x1000_0000;

#[cfg(any(
    target_vendor = "apple",
    all(
        target_os = "linux",
        any(
            target_arch = "x86",
            target_arch = "x86_64",
            target_arch = "arm",
            target_arch = "aarch64",
            target_arch = "riscv64",
            target_arch = "powerpc",
            target_arch = "powerpc64",
            target_arch = "loongarch64"
        )
    )
))]
mod disposition {
    use super::{SA_RESTART, SigAction};

    unsafe extern "C" {
        fn sigaction(sig: i32, act: *const SigAction, old: *mut SigAction) -> i32;
    }

    /// What a signal does: its handler, mask and flags.
    pub(super) type Disposition = SigAction;

    impl SigAction {
        pub(super) fn handler(&self) -> usize {
            self.handler
        }
    }

    /// See [`super::take_signal`].
    pub(super) unsafe fn take(sig: i32, handler: usize, keep: impl Fn(usize) -> bool) -> Option<SigAction> {
        // SAFETY: zeroed is a valid sigaction (SIG_DFL, nothing masked, no flags)
        let mut prev: SigAction = unsafe { std::mem::zeroed() };
        // looked at before anything's set, so the program's own handler is never displaced,
        // even for a moment
        // SAFETY: sigaction writes one struct sigaction through the pointer
        if unsafe { sigaction(sig, std::ptr::null(), &mut prev) } != 0 || keep(prev.handler) {
            return None;
        }
        let ours = SigAction {
            handler,
            flags: SA_RESTART,
            // SAFETY: as above
            ..unsafe { std::mem::zeroed() }
        };
        // SAFETY: the caller vouches for the handler
        (unsafe { sigaction(sig, &ours, std::ptr::null_mut()) } == 0).then_some(prev)
    }

    pub(super) unsafe fn put_back(sig: i32, prev: &SigAction) {
        // SAFETY: prev came from sigaction itself, so it is a valid disposition
        unsafe { sigaction(sig, prev, std::ptr::null_mut()) };
    }

    /// What `sig` does now, for tests to look at.
    #[cfg(test)]
    pub(super) fn now(sig: i32) -> SigAction {
        // SAFETY: zeroed is a valid sigaction, and sigaction writes one through the pointer
        unsafe {
            let mut now: SigAction = std::mem::zeroed();
            sigaction(sig, std::ptr::null(), &mut now);
            now
        }
    }

    /// Set `sig`'s handler and flags, for tests.
    #[cfg(test)]
    pub(super) unsafe fn set(sig: i32, handler: usize, flags: i32) {
        // SAFETY: zeroed is a valid sigaction; the caller vouches for the handler
        unsafe {
            let act = SigAction {
                handler,
                flags,
                ..std::mem::zeroed()
            };
            sigaction(sig, &act, std::ptr::null_mut());
        }
    }
}

#[cfg(all(
    unix,
    not(any(
        target_vendor = "apple",
        all(
            target_os = "linux",
            any(
                target_arch = "x86",
                target_arch = "x86_64",
                target_arch = "arm",
                target_arch = "aarch64",
                target_arch = "riscv64",
                target_arch = "powerpc",
                target_arch = "powerpc64",
                target_arch = "loongarch64"
            )
        )
    ))
))]
mod disposition {
    use super::{SIG_ERR, signal};

    /// What a signal does: only its handler, here.
    #[derive(Clone, Copy)]
    pub(super) struct Disposition(usize);

    impl Disposition {
        pub(super) fn handler(&self) -> usize {
            self.0
        }
    }

    pub(super) unsafe fn take(sig: i32, handler: usize, keep: impl Fn(usize) -> bool) -> Option<Disposition> {
        // SAFETY: the caller vouches for the handler
        let prev = unsafe { signal(sig, handler) };
        if prev == SIG_ERR {
            return None;
        }
        if keep(prev) {
            // SAFETY: prev came from signal() itself, so it is a valid handler value
            unsafe { signal(sig, prev) };
            return None;
        }
        Some(Disposition(prev))
    }

    pub(super) unsafe fn put_back(sig: i32, prev: &Disposition) {
        // SAFETY: prev came from signal() itself, so it is a valid handler value
        unsafe { signal(sig, prev.0) };
    }
}

#[cfg(unix)]
use disposition::Disposition;

/// Set `handler` for `sig`, unless `keep` says the handler already there (or SIG_DFL or
/// SIG_IGN) should stay, and then it does, flags and all. Returns what was there, if replaced,
/// for [`put_back_signal`].
///
/// # Safety
/// `handler` may only call async-signal-safe functions.
#[cfg(unix)]
unsafe fn take_signal(sig: i32, handler: extern "C" fn(i32), keep: impl Fn(usize) -> bool) -> Option<Disposition> {
    // SAFETY: passed on from the caller
    unsafe { disposition::take(sig, handler as usize, keep) }
}

/// # Safety
/// `prev` must have come from [`take_signal`] for the same signal.
#[cfg(unix)]
unsafe fn put_back_signal(sig: i32, prev: &Disposition) {
    // SAFETY: passed on from the caller
    unsafe { disposition::put_back(sig, prev) }
}

/// Put the terminal back if the program ends with [`std::process::exit`] while something is
/// drawn: that skips every destructor, so a display would leave focus reports on, echo off
/// and the cursor hidden. Registered with `atexit` the first time it's needed; it does
/// nothing at an exit with nothing drawn.
#[cfg(unix)]
pub(crate) fn restore_at_exit() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    // SAFETY: on_exit takes no arguments and returns nothing, as atexit expects.
    ONCE.call_once(|| unsafe {
        atexit(on_exit);
    });
}

#[cfg(not(unix))]
pub(crate) fn restore_at_exit() {}

#[cfg(unix)]
extern "C" fn on_exit() {
    let saved = HAVE_SAVED.swap(false, std::sync::atomic::Ordering::SeqCst);
    if !saved && !crate::display::any_active() {
        return;
    }
    // SAFETY: SAVED_TERMIOS holds exactly what tcgetattr wrote, as for on_interrupt.
    unsafe {
        if saved {
            tcsetattr(0, TCSANOW, (&raw const SAVED_TERMIOS).cast());
        }
        write(crate::output::fd_now(), RESTORE.as_ptr().cast(), RESTORE.len());
    }
}

/// What a full-screen app writes on its way out, for [`on_terminate`] to write too.
#[cfg(unix)]
static LEAVING: std::sync::atomic::AtomicPtr<u8> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());
#[cfg(unix)]
static LEAVING_LEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Hangups (the window closed) and kills (SIGTERM) end the program at once, which would leave
/// the terminal in raw mode on the alternate screen. While guarded, they put the terminal
/// back and write `leave` first, then end the program as they would have. Only signals with
/// no handler of their own are guarded. Overlapping holders (a question asked inside an app,
/// say) share the guard: the first sets it, and its `leave` is the one written, and the last
/// to finish puts the handlers back. Returns a token for [`unguard_termination`].
#[cfg(unix)]
pub(crate) fn guard_termination(leave: &'static str) -> [Option<usize>; 2] {
    use std::sync::atomic::Ordering::SeqCst;
    TERMINATION.hold(|prev| {
        LEAVING_LEN.store(leave.len(), SeqCst);
        LEAVING.store(leave.as_ptr().cast_mut(), SeqCst);
        *prev = [SIGHUP, SIGTERM].map(|sig| {
            // ignored, or the program's own: either way, it stays
            // SAFETY: on_terminate only calls async-signal-safe functions
            unsafe { take_signal(sig, on_terminate, |prev| prev != SIG_DFL) }
        });
    });
    [Some(SIG_DFL), None]
}

#[cfg(unix)]
pub(crate) fn unguard_termination(held: [Option<usize>; 2]) {
    if held == [None, None] {
        return;
    }
    TERMINATION.let_go(|prev| {
        for (sig, prev) in [SIGHUP, SIGTERM].into_iter().zip(std::mem::take(prev)) {
            if let Some(prev) = prev {
                // SAFETY: prev is what take_signal gave back for this signal
                unsafe { put_back_signal(sig, &prev) };
            }
        }
        LEAVING.store(std::ptr::null_mut(), std::sync::atomic::Ordering::SeqCst);
    });
}

/// What SIGHUP and SIGTERM did before tinsel's handler, while anyone holds the guard.
#[cfg(unix)]
static TERMINATION: Holders<[Option<Disposition>; 2]> = Holders::new([None, None]);

#[cfg(unix)]
extern "C" fn on_terminate(sig: i32) {
    use std::sync::atomic::Ordering::SeqCst;
    // SAFETY: tcsetattr, write, signal and raise are all async-signal-safe; SAVED_TERMIOS is
    // only written before HAVE_SAVED is set, and LEAVING points at a &'static str
    unsafe {
        if HAVE_SAVED.load(SeqCst) {
            tcsetattr(0, TCSANOW, (&raw const SAVED_TERMIOS).cast());
        }
        let leave = LEAVING.load(SeqCst);
        if !leave.is_null() {
            write(1, leave.cast(), LEAVING_LEN.load(SeqCst));
        }
        // the signal waits until this handler returns, then ends the program as it would have
        signal(sig, SIG_DFL);
        raise(sig);
    }
}

#[cfg(not(unix))]
pub(crate) fn guard_termination(_: &'static str) -> [Option<usize>; 2] {
    [None, None]
}

#[cfg(not(unix))]
pub(crate) fn unguard_termination(_: [Option<usize>; 2]) {}

#[cfg(unix)]
extern "C" fn on_interrupt(_: i32) {
    // SAFETY: write, tcsetattr, signal, pthread_sigmask, raise and _exit are all
    // async-signal-safe, and SAVED_TERMIOS is only written before HAVE_SAVED is set.
    unsafe {
        if HAVE_SAVED.load(std::sync::atomic::Ordering::SeqCst) {
            tcsetattr(0, TCSANOW, (&raw const SAVED_TERMIOS).cast());
        }
        let fd = crate::output::fd_now();
        write(fd, RESTORE.as_ptr().cast(), RESTORE.len());
        write(fd, b"\n".as_ptr().cast(), 1);
        let line = CTRL_C_LINE.load(std::sync::atomic::Ordering::SeqCst);
        if !line.is_null() {
            write(fd, (*line).as_ptr().cast(), (*line).len());
        }
        // end by the signal itself, as Ctrl-C would have, so a shell running this in a loop
        // sees it was interrupted and stops. It's held back while this handler runs, so it's
        // let through at once; exiting with 130 is only for if that somehow didn't end it
        signal(SIGINT, SIG_DFL);
        raise(SIGINT);
        let mut only_sigint: SigSet = [0; 1024 / usize::BITS as usize];
        only_sigint[0] = 1 << (SIGINT - 1);
        pthread_sigmask(SIG_UNBLOCK, &only_sigint, std::ptr::null_mut());
        _exit(130)
    }
}

/// On Windows Ctrl-C is a call to a handler on a thread of its own, not a signal, so the
/// handler can do as it likes. Overlapping displays share it, as on Unix. Returns something
/// only so [`restore_interrupt`] knows to let go of it.
#[cfg(windows)]
pub(crate) fn guard_interrupt() -> Option<usize> {
    if LEAVE_CTRL_C.load(std::sync::atomic::Ordering::SeqCst) {
        return None;
    }
    INTERRUPT.hold(|set| *set = win::handle_ctrl_c(true));
    Some(0)
}

#[cfg(windows)]
pub(crate) fn restore_interrupt(held: Option<usize>) {
    if held.is_some() {
        INTERRUPT.let_go(|set| {
            if std::mem::take(set) {
                win::handle_ctrl_c(false);
            }
        });
    }
}

/// Whether tinsel's console handler is set, while any display holds it.
#[cfg(windows)]
static INTERRUPT: Holders<bool> = Holders::new(false);

#[cfg(windows)]
fn save_terminal() {
    if let Some(mode) = win::input_mode() {
        SAVED_MODE.store(mode, std::sync::atomic::Ordering::SeqCst);
        HAVE_SAVED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

#[cfg(windows)]
pub(crate) fn restore_saved_terminal() {
    if HAVE_SAVED.swap(false, std::sync::atomic::Ordering::SeqCst) {
        win::set_input_mode(SAVED_MODE.load(std::sync::atomic::Ordering::SeqCst));
    }
    crate::output::write(std::str::from_utf8(RESTORE).unwrap_or_default());
}

/// Ctrl-C on Windows: the console put back as it was, the cursor shown, the program's line
/// said, and out with 130, as on Unix.
#[cfg(windows)]
fn interrupted() -> ! {
    use std::sync::atomic::Ordering::SeqCst;
    if HAVE_SAVED.swap(false, SeqCst) {
        win::set_input_mode(SAVED_MODE.load(SeqCst));
    }
    let fd = crate::output::fd_now();
    win::write_raw(fd, RESTORE);
    win::write_raw(fd, b"\n");
    let line = CTRL_C_LINE.load(SeqCst);
    if !line.is_null() {
        // SAFETY: lines are leaked when set and never freed, so this one is still there
        win::write_raw(fd, unsafe { &*line });
    }
    std::process::exit(130)
}

/// Ctrl-C, pressed by a test: a signal on Unix, and on Windows a call to the handler as the
/// console would make it (asking the console means interrupting the test runner too).
#[cfg(test)]
pub(crate) fn press_ctrl_c() {
    #[cfg(unix)]
    // SAFETY: raise only delivers a signal, to whichever handler is set
    unsafe {
        raise(SIGINT)
    };
    #[cfg(windows)]
    // SAFETY: as the console calls it, with Ctrl-C
    unsafe {
        win::on_ctrl(0);
    }
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn guard_interrupt() -> Option<usize> {
    None
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn restore_interrupt(_: Option<usize>) {}

#[cfg(not(any(unix, windows)))]
fn save_terminal() {}

#[cfg(not(any(unix, windows)))]
pub(crate) fn restore_saved_terminal() {
    crate::output::write(std::str::from_utf8(RESTORE).unwrap_or_default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_osc_colour_replies() {
        assert_eq!(parse_osc_color("\x1b]11;rgb:ffff/ffff/ffff\x07"), Some((255, 255, 255)));
        assert_eq!(parse_osc_color("\x1b]11;rgb:1e1e/2020/2a2a\x1b\\"), Some((30, 32, 42)));
        assert_eq!(parse_osc_color("\x1b]11;rgb:ff/80/00\x07"), Some((255, 128, 0)));
        assert_eq!(parse_osc_color("garbage"), None);
        assert_eq!(parse_osc_color("\x1b]11;rgb:f/8/0\x07"), Some((255, 136, 0)));
        // too many digits, or none, is no colour rather than a panic
        assert_eq!(parse_osc_color("rgb:ffffffff/ffffffff/ffffffff"), None);
        assert_eq!(parse_osc_color("rgb:fffffff/0/0"), None);
        assert_eq!(parse_osc_color("rgb://"), None);
    }

    /// A new pseudo-terminal: the side a program runs on, and the other end, kept open.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn pty() -> (std::fs::File, std::fs::File) {
        use std::os::fd::{AsRawFd, FromRawFd};
        unsafe extern "C" {
            fn posix_openpt(flags: i32) -> i32;
            fn grantpt(fd: i32) -> i32;
            fn unlockpt(fd: i32) -> i32;
            fn ptsname(fd: i32) -> *const std::ffi::c_char;
        }
        // O_RDWR | O_NOCTTY, the same on both
        let flags = if cfg!(target_os = "macos") {
            0x2 | 0x20000
        } else {
            0o2 | 0o400
        };
        // SAFETY: plain calls on a descriptor this function owns
        unsafe {
            let main = posix_openpt(flags);
            assert!(main >= 0 && grantpt(main) == 0 && unlockpt(main) == 0);
            let name = std::ffi::CStr::from_ptr(ptsname(main)).to_str().unwrap().to_string();
            let main = std::fs::File::from_raw_fd(main);
            let side = std::fs::File::options().read(true).write(true).open(name).unwrap();
            assert!(side.as_raw_fd() >= 0);
            (side, main)
        }
    }

    /// What `stty -a` says of the terminal `side`.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn stty_of(side: &std::fs::File) -> String {
        let out = std::process::Command::new("stty")
            .arg("-a")
            .stdin(side.try_clone().unwrap())
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).replace(['\n', ';'], " ")
    }

    #[cfg(any(
        target_os = "macos",
        all(
            target_os = "linux",
            any(
                target_arch = "x86",
                target_arch = "x86_64",
                target_arch = "arm",
                target_arch = "aarch64",
                target_arch = "riscv64"
            )
        )
    ))]
    #[test]
    fn cbreak_and_raw_set_what_stty_would() {
        use std::os::fd::AsRawFd;
        let has = |all: &str, flag: &str| all.split_whitespace().any(|w| w == flag);
        let (side, _main) = pty();
        let fd = side.as_raw_fd();
        let before = tty::save_on(fd).unwrap();
        let fresh = stty_of(&side);
        for flag in ["icanon", "echo", "isig", "iexten", "ixon", "icrnl"] {
            assert!(has(&fresh, flag), "{flag} in {fresh}");
        }
        // cbreak: no line buffering or echo, and reads wait at most 0.1s
        tty::set(fd, &tty::changed(before.termios(), false)).unwrap();
        let cbreak = stty_of(&side);
        for flag in ["-icanon", "-echo", "isig", "iexten", "ixon", "icrnl"] {
            assert!(has(&cbreak, flag), "{flag} in {cbreak}");
        }
        let min_time = |all: &str| {
            let words: Vec<&str> = all.split_whitespace().collect();
            let after = |name: &str| {
                words
                    .windows(3)
                    .find_map(|w| match w {
                        [n, "=", v] if *n == name => Some(v.to_string()),
                        [n, v, _] if *n == name => Some(v.to_string()),
                        _ => None,
                    })
                    .or_else(|| {
                        words
                            .iter()
                            .find_map(|w| w.strip_prefix(&format!("{name}=")[..]).map(str::to_string))
                    })
            };
            (after("min"), after("time"))
        };
        assert_eq!(min_time(&cbreak), (Some("0".into()), Some("1".into())), "{cbreak}");
        // raw: control keys come through too, and Return arrives as \r
        tty::set(fd, &tty::changed(before.termios(), true)).unwrap();
        let raw = stty_of(&side);
        for flag in ["-icanon", "-echo", "-isig", "-iexten", "-ixon", "-icrnl"] {
            assert!(has(&raw, flag), "{flag} in {raw}");
        }
        assert_eq!(min_time(&raw), (Some("0".into()), Some("1".into())), "{raw}");
        // restored exactly, except PENDIN, which macOS sets itself when leaving cbreak
        tty::set(fd, &before.termios()).unwrap();
        let unpended = |all: String| all.replace("-pendin", "pendin");
        assert_eq!(unpended(stty_of(&side)), unpended(fresh));
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn saving_a_file_that_isnt_a_terminal_fails() {
        use std::os::fd::AsRawFd;
        let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
        assert!(tty::save_on(file.as_raw_fd()).is_err());
    }

    #[test]
    fn a_terminal_that_answers_nothing_at_once_has_gone() {
        let mut keyboard = Keyboard::default();
        let (now, waited) = (Duration::ZERO, Duration::from_millis(100));
        // quiet, then typing, then nothing at once a few times: all still there
        for (n, took) in [(0, waited), (3, now), (0, now), (0, now), (0, waited)] {
            assert!(keyboard.saw(n, took).is_ok());
        }
        let mut gone = Ok(());
        for _ in 0..10 {
            gone = keyboard.saw(0, now);
        }
        if cfg!(unix) {
            assert_eq!(gone.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        } else {
            assert!(gone.is_ok());
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_resize_is_noted_while_watched() {
        let prev = watch_resize();
        assert!(prev.is_some());
        // SAFETY: raise only delivers a signal, to the handler just set
        unsafe { raise(SIGWINCH) };
        assert!(resized());
        assert!(!resized(), "noted once");
        unwatch_resize(prev);
    }

    #[test]
    fn whatever_is_shared_is_set_up_by_the_first_and_undone_by_the_last() {
        let shared = Holders::new(Vec::new());
        shared.hold(|log| log.push("set up"));
        shared.hold(|log| log.push("set up again"));
        // the first lets go before the second: nothing's undone yet
        shared.let_go(|log| log.push("undone"));
        assert_eq!(*shared.lock(), (1, vec!["set up"]));
        shared.let_go(|log| log.push("undone"));
        assert_eq!(*shared.lock(), (0, vec!["set up", "undone"]));
        // letting go of what isn't held does nothing
        shared.let_go(|log| log.push("undone again"));
        assert_eq!(shared.lock().1.len(), 2);
        // a set-up that fails leaves it unheld, to be tried again by the next
        assert!(shared.try_hold(|_| Err(io::Error::other("no"))).is_err());
        assert_eq!(shared.lock().0, 0);
        shared.hold(|log| log.push("set up"));
        assert_eq!(*shared.lock(), (1, vec!["set up", "undone", "set up"]));
    }

    #[cfg(any(
        target_vendor = "apple",
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))
    ))]
    const CHILD: &str = "TINSEL_TERM_CHILD";

    /// The child's half of [`ctrl_c_is_shared_kept_off_others_and_ends_by_the_signal`]: run
    /// on its own, so the handlers it sets can't touch other tests.
    #[cfg(any(
        target_vendor = "apple",
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))
    ))]
    #[test]
    #[ignore = "run by ctrl_c_is_shared_kept_off_others_and_ends_by_the_signal"]
    fn ctrl_c_child() {
        if std::env::var_os(CHILD).is_none() {
            return;
        }
        extern "C" fn own(_: i32) {}
        let own = own as extern "C" fn(i32) as usize;
        let ours = on_interrupt as extern "C" fn(i32) as usize;
        const SA_SIGINFO: i32 = if cfg!(target_vendor = "apple") { 0x40 } else { 4 };

        // the program's own handler stays, flags and all, and comes through untouched
        // SAFETY: `own` does nothing
        unsafe { disposition::set(SIGINT, own, SA_SIGINFO) };
        let held = guard_interrupt();
        assert!(held.is_some());
        let now = disposition::now(SIGINT);
        assert_eq!((now.handler, now.flags & SA_SIGINFO), (own, SA_SIGINFO));
        restore_interrupt(held);
        let now = disposition::now(SIGINT);
        assert_eq!((now.handler, now.flags & SA_SIGINFO), (own, SA_SIGINFO));

        // two displays ending out of order: the handler stays until the last has finished
        // SAFETY: back to the default
        unsafe { disposition::set(SIGINT, SIG_DFL, 0) };
        let (first, second) = (guard_interrupt(), guard_interrupt());
        assert_eq!(disposition::now(SIGINT).handler, ours);
        restore_interrupt(first);
        assert_eq!(disposition::now(SIGINT).handler, ours, "the second still draws");
        restore_interrupt(second);
        assert_eq!(disposition::now(SIGINT).handler, SIG_DFL);

        // the same for the terminal's settings: kept while anyone holds them
        remember_terminal();
        remember_terminal();
        HAVE_SAVED.store(true, std::sync::atomic::Ordering::SeqCst);
        forget_terminal();
        assert!(HAVE_SAVED.load(std::sync::atomic::Ordering::SeqCst));
        forget_terminal();
        assert!(!HAVE_SAVED.load(std::sync::atomic::Ordering::SeqCst));

        // hangups and kills: guarded only where the program has no handler of its own, and
        // the outermost holder's way out is the one written
        // SAFETY: `own` does nothing
        unsafe { disposition::set(SIGHUP, own, SA_SIGINFO) };
        let outer = guard_termination("outer");
        let inner = guard_termination("inner");
        let theirs = on_terminate as extern "C" fn(i32) as usize;
        assert_eq!(disposition::now(SIGHUP).handler, own, "the program's own handler stays");
        assert_eq!(disposition::now(SIGTERM).handler, theirs);
        assert_eq!(LEAVING_LEN.load(std::sync::atomic::Ordering::SeqCst), "outer".len());
        unguard_termination(outer);
        assert_eq!(
            disposition::now(SIGTERM).handler,
            theirs,
            "the inner one still holds it"
        );
        unguard_termination(inner);
        assert_eq!(disposition::now(SIGTERM).handler, SIG_DFL);
        assert_eq!(disposition::now(SIGHUP).flags & SA_SIGINFO, SA_SIGINFO);
        unguard_termination([None, None]);

        println!("[checked]");
        let _ = io::stdout().flush();
        let _held = guard_interrupt();
        press_ctrl_c();
        // the handler ends the process; carrying on fails the test
        std::thread::sleep(Duration::from_secs(20));
    }

    #[cfg(any(
        target_vendor = "apple",
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))
    ))]
    #[test]
    fn ctrl_c_is_shared_kept_off_others_and_ends_by_the_signal() {
        use std::os::unix::process::ExitStatusExt;
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["term::tests::ctrl_c_child", "--exact", "--ignored", "--nocapture"])
            .env(CHILD, "1")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        let seen = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(seen.contains("[checked]"), "{seen}");
        // killed by SIGINT, which is what makes a shell stop a loop, rather than exiting 130
        assert_eq!(out.status.signal(), Some(SIGINT), "{} {seen}", out.status);
        assert!(seen.contains("\x1b[?25h"), "{seen}");
    }

    #[test]
    fn nothing_is_asked_with_no_one_there() {
        let _ = (interactive(), can_ask());
        assert_eq!(crate::output::with_terminal(false, query_background), None);
    }

    #[test]
    fn the_terminal_is_put_back_as_it_was() {
        // remembered first, so on a real terminal it's put back exactly as it is
        remember_terminal();
        HAVE_SAVED.store(true, std::sync::atomic::Ordering::SeqCst);
        let out = crate::output::capture(restore_saved_terminal);
        assert!(out.contains("\x1b[?25h"));
        assert!(!HAVE_SAVED.load(std::sync::atomic::Ordering::SeqCst));
        // nothing saved now, so only the cursor and the rest come back
        assert!(crate::output::capture(restore_saved_terminal).contains("\x1b[?25h"));
        forget_terminal();
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn typed_keys_go_back_only_to_a_terminal() {
        use std::os::fd::AsRawFd;
        // a file isn't a terminal, so there's nowhere to put them
        let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
        push_back_to(file.as_raw_fd(), b"x");
    }

    #[test]
    fn sizes_fall_back_to_the_environment_then_a_default() {
        assert_eq!(measured_or(Some(120), "TINSEL_NO_SUCH_VARIABLE", 80), 120);
        assert_eq!(measured_or(None, "TINSEL_NO_SUCH_VARIABLE", 24), 24);
        assert_eq!(measured_or(Some(0), "TINSEL_NO_SUCH_VARIABLE", 80), 80);
    }
}
