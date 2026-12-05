//! Knowing whether anyone's looking. Terminals that support focus reporting (iTerm2, kitty,
//! WezTerm, Ghostty, Alacritty, foot, …) send `ESC [ I` when their window gains focus and
//! `ESC [ O` when it loses it. Reading those means reading stdin, so anything else typed
//! meanwhile is kept and handed back to the terminal afterwards, where the system allows it
//! (see [`term::push_back_input`]).

use std::io::{self, IsTerminal, Read};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::{output, term};

/// How long someone has to be away before their return counts as coming back to look.
const AWAY_LONG_ENOUGH: Duration = Duration::from_secs(3);
/// How long the "here's what finished while you were away" twinkle lasts.
const WELCOME_BACK: Duration = Duration::from_millis(600);

#[derive(Default)]
struct Times {
    away_since: Option<Instant>,
    /// The last absence long enough to count: (left, came back).
    last_absence: Option<(Instant, Instant)>,
}

pub(crate) struct Focus {
    focused: AtomicBool,
    /// Whether the terminal has ever reported focus. If it hasn't, it may not support
    /// reporting at all, so we never assume someone's away.
    heard: AtomicBool,
    times: Mutex<Times>,
    typed: Mutex<Vec<u8>>,
}

impl Default for Focus {
    fn default() -> Self {
        Focus {
            focused: AtomicBool::new(true),
            heard: AtomicBool::new(false),
            times: Mutex::new(Times::default()),
            typed: Mutex::new(Vec::new()),
        }
    }
}

impl Focus {
    /// Whether the terminal has said its window isn't focused.
    pub(crate) fn away(&self) -> bool {
        self.heard.load(Ordering::Relaxed) && !self.focused.load(Ordering::Relaxed)
    }

    /// If someone just came back after a while, when they left and when they returned.
    pub(crate) fn just_returned(&self, now: Instant) -> Option<(Instant, Instant)> {
        let times = self.times.lock().unwrap_or_else(PoisonError::into_inner);
        times
            .last_absence
            .filter(|(_, back)| now.saturating_duration_since(*back) < WELCOME_BACK)
    }

    /// Keep keys typed while listening, to hand back afterwards.
    fn keep_typed(&self, bytes: &[u8]) {
        self.typed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
    }

    pub(crate) fn focus_changed(&self, focused: bool, now: Instant) {
        self.heard.store(true, Ordering::Relaxed);
        self.focused.store(focused, Ordering::Relaxed);
        let mut times = self.times.lock().unwrap_or_else(PoisonError::into_inner);
        if !focused {
            times.away_since.get_or_insert(now);
        } else if let Some(left) = times.away_since.take() {
            if now - left >= AWAY_LONG_ENOUGH {
                times.last_absence = Some((left, now));
            }
        }
    }
}

// 0 = up to TINSEL_NO_FOCUS, 1 = on, 2 = off
static ENABLED: AtomicU8 = AtomicU8::new(0);

/// Turn focus awareness on or off for every [`Live`](crate::Live) display: calmer animation
/// while you're in another window, a notification when a long run finishes unseen, and a
/// twinkle for what finished when you come back. Reading focus reports means reading stdin
/// while a display runs, so turn it off in tests, or in a tool that hands stdin to something
/// else. Without this, setting `TINSEL_NO_FOCUS` to anything but an empty value turns it off. [`Live::no_focus`](crate::Live::no_focus)
/// turns it off for one display.
///
/// ```
/// tinsel::set_focus(false);
/// ```
pub fn set_focus(on: bool) {
    ENABLED.store(if on { 1 } else { 2 }, Ordering::Relaxed);
}

/// Whether a display would watch for focus, and why, for [`doctor`](crate::doctor).
pub(crate) fn why() -> (bool, String) {
    match ENABLED.load(Ordering::Relaxed) {
        1 => return (true, "set in code".into()),
        2 => return (false, "set in code".into()),
        _ => {}
    }
    if crate::term::env_flag("TINSEL_NO_FOCUS") {
        (false, "TINSEL_NO_FOCUS is set".into())
    } else if !term::answers_queries() {
        (false, "only Windows Terminal reports focus on Windows".into())
    } else if !io::stdin().is_terminal() {
        (false, "stdin isn't a terminal".into())
    } else if !output::is_terminal() {
        (false, "not drawing on a terminal".into())
    } else {
        (true, "used if the terminal reports it".into())
    }
}

fn enabled() -> bool {
    match ENABLED.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => !crate::term::env_flag("TINSEL_NO_FOCUS"),
    }
}

/// Who has focus reports on, so they're turned off only when the last watch stops.
static REPORTING: term::Holders<()> = term::Holders::new(());

pub(crate) struct Watch {
    pub(crate) focus: Arc<Focus>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    cbreak: Option<term::Cbreak>,
}

impl Watch {
    /// Start listening for focus changes, if someone's typing at a terminal we're drawing on
    /// and focus awareness hasn't been turned off.
    pub(crate) fn start() -> Option<Watch> {
        if !enabled() || !term::answers_queries() || !io::stdin().is_terminal() || !output::is_terminal() {
            return None;
        }
        term::remember_terminal();
        let Ok(cbreak) = term::Cbreak::enter() else {
            term::forget_terminal();
            return None;
        };
        REPORTING.hold(|()| output::write("\x1b[?1004h"));

        let focus = Arc::new(Focus::default());
        let stop = Arc::new(AtomicBool::new(false));
        let (f, s) = (focus.clone(), stop.clone());
        let thread = thread::spawn(move || listen(&mut term::TimedStdin, &f, &s));
        Some(Watch {
            focus,
            stop,
            thread: Some(thread),
            cbreak: Some(cbreak),
        })
    }

    /// Stop listening, put the terminal back, and return anything typed meanwhile to it.
    pub(crate) fn stop(&mut self) {
        let Some(thread) = self.thread.take() else { return };
        self.stop.store(true, Ordering::Relaxed);
        let _ = thread.join();
        // another watch may still be listening: focus reports and cbreak stay on until the last
        // one stops, and only then is the terminal restored to how it was before the first
        REPORTING.let_go(|()| output::write("\x1b[?1004l"));
        self.cbreak = None;
        term::forget_terminal();
        let typed = std::mem::take(&mut *self.focus.typed.lock().unwrap_or_else(PoisonError::into_inner));
        term::push_back_input(&typed);
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Read stdin until stopped, sorting focus reports from everything else.
fn listen(stdin: &mut impl Read, focus: &Focus, stop: &AtomicBool) {
    let mut pending: Vec<u8> = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        let mut buf = [0u8; 64];
        // returns empty after at most 0.1s, so `stop` gets checked often
        let n = stdin.read(&mut buf).unwrap_or(0);
        for &b in &buf[..n] {
            pending.push(b);
            match pending.as_slice() {
                b"\x1b[I" => {
                    focus.focus_changed(true, Instant::now());
                    pending.clear();
                }
                b"\x1b[O" => {
                    focus.focus_changed(false, Instant::now());
                    pending.clear();
                }
                // could still be the start of a focus report: wait for more
                b"\x1b" | b"\x1b[" => {}
                other => {
                    focus.keep_typed(other);
                    pending.clear();
                }
            }
        }
    }
    focus.keep_typed(&pending);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_be_turned_off_from_code() {
        set_focus(false);
        assert!(!enabled());
        assert!(Watch::start().is_none());
        set_focus(true);
        assert!(enabled());
        ENABLED.store(0, Ordering::Relaxed);
    }

    /// Hands out `chunks` a read at a time, then stops the listener.
    struct Typing<'a> {
        chunks: Vec<&'static [u8]>,
        stop: &'a AtomicBool,
    }

    impl Read for Typing<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.chunks.is_empty() {
                self.stop.store(true, Ordering::Relaxed);
                return Err(io::Error::other("no more"));
            }
            let chunk = self.chunks.remove(0);
            buf[..chunk.len()].copy_from_slice(chunk);
            Ok(chunk.len())
        }
    }

    fn typed(focus: &Focus) -> Vec<u8> {
        focus.typed.lock().unwrap().clone()
    }

    #[test]
    fn sorts_focus_reports_from_typing() {
        let (focus, stop) = (Focus::default(), AtomicBool::new(false));
        let mut input = Typing {
            chunks: vec![b"ab\x1b[O", b"\x1b", b"[Ic\x1b[x", b"\x1b["],
            stop: &stop,
        };
        assert!(!focus.away());
        listen(&mut input, &focus, &stop);
        assert!(focus.heard.load(Ordering::Relaxed) && !focus.away());
        assert_eq!(typed(&focus), b"abc\x1b[x\x1b[");
    }

    #[test]
    fn a_long_enough_absence_counts_as_coming_back() {
        let focus = Focus::default();
        let t0 = Instant::now();
        focus.focus_changed(false, t0);
        assert!(focus.away());
        // a second focus-out report doesn't change when they left
        focus.focus_changed(false, t0 + Duration::from_secs(1));
        focus.focus_changed(true, t0 + Duration::from_secs(2));
        assert_eq!(
            focus.just_returned(t0 + Duration::from_secs(2)),
            None,
            "only two seconds"
        );
        focus.focus_changed(false, t0 + Duration::from_secs(10));
        let back = t0 + Duration::from_secs(14);
        focus.focus_changed(true, back);
        let left = t0 + Duration::from_secs(10);
        assert_eq!(
            focus.just_returned(back + Duration::from_millis(100)),
            Some((left, back))
        );
        assert_eq!(
            focus.just_returned(back + Duration::from_secs(1)),
            None,
            "the welcome is over"
        );
        // focus-in without a preceding focus-out
        focus.focus_changed(true, back);
    }
}
