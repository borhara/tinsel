//! Time counted on the screen: a stopwatch counting up and a timer counting down.

use std::time::Duration;

use super::{Frame, Rect, Widget, big};
use crate::style::paint;
use crate::style::palette::{MUTED, SAGE, TEXT};

/// Seconds as a clock reads them, to the tenth: `0:07.3`, `12:00.0`, `1:02:03`.
fn reading(seconds: f64) -> String {
    let tenths = (seconds.max(0.0) * 10.0).floor() as u64;
    let (h, m, s, t) = (tenths / 36_000, tenths / 600 % 60, tenths / 10 % 60, tenths % 10);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}.{t}")
    }
}

/// How many columns `text` takes drawn large.
fn big_width(text: &str) -> usize {
    big(text)
        .lines()
        .iter()
        .map(|l| crate::text::width(l))
        .max()
        .unwrap_or(0)
}

/// `text` drawn large when there's room for it, as [`big`] draws it, or on one line.
fn show(frame: &mut Frame, area: Rect, text: &str, color: crate::Rgb) -> usize {
    let large = big(text);
    if area.height >= 3 && big_width(text) <= area.width {
        for (y, line) in large.into_lines().iter().enumerate() {
            frame.print(area, y, &paint(color, line));
        }
        3
    } else {
        frame.print(area, 0, &paint(color, text));
        1
    }
}

/// Time counted up while it runs, kept as seconds on the app's clock ([`app::time`](super::time))
/// so it carries on counting between frames without the app doing anything. Start and stop
/// it in [`event`](super::App::event) and draw it in [`view`](super::App::view): it reads
/// `0:07.3`, large when there's room, and asks for frames only while it's running.
///
/// ```
/// use tinsel::app::{Frame, Stopwatch};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut watch = Stopwatch::new();
/// watch.start_at(0.0);
/// let mut frame = Frame::new(10, 1).at(7.35);
/// frame.render(frame.area(), &watch);
/// assert_eq!(frame.snapshot().plain(), "0:07.3");
/// assert!(frame.wants_redraw());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stopwatch {
    started: Option<f64>,
    banked: f64,
}

impl Stopwatch {
    /// A stopwatch at zero, stopped.
    pub fn new() -> Self {
        Stopwatch::default()
    }

    /// Start counting from now, carrying on from wherever it stopped.
    pub fn start(&mut self) {
        self.start_at(super::time());
    }

    /// Stop counting, keeping the time so far.
    pub fn stop(&mut self) {
        self.stop_at(super::time());
    }

    /// Start it if it's stopped and stop it if it's running, as a space bar would.
    pub fn toggle(&mut self) {
        self.toggle_at(super::time());
    }

    /// Back to zero, stopped.
    pub fn reset(&mut self) {
        *self = Stopwatch::default();
    }

    /// Whether it's counting.
    pub fn running(&self) -> bool {
        self.started.is_some()
    }

    /// How long it's counted, up to now.
    pub fn elapsed(&self) -> Duration {
        Duration::from_secs_f64(self.seconds_at(super::time()))
    }

    /// [`start`](Stopwatch::start) at `now` seconds on the app's clock, for tests.
    pub fn start_at(&mut self, now: f64) {
        if self.started.is_none() {
            self.started = Some(now);
        }
    }

    /// [`stop`](Stopwatch::stop) at `now` seconds on the app's clock, for tests.
    pub fn stop_at(&mut self, now: f64) {
        self.banked = self.seconds_at(now);
        self.started = None;
    }

    /// [`toggle`](Stopwatch::toggle) at `now` seconds on the app's clock, for tests.
    pub fn toggle_at(&mut self, now: f64) {
        if self.running() {
            self.stop_at(now)
        } else {
            self.start_at(now)
        }
    }

    /// Seconds counted by `now` on the app's clock.
    pub fn seconds_at(&self, now: f64) -> f64 {
        self.banked + self.started.map_or(0.0, |at| (now - at).max(0.0))
    }

    /// Ask for the frame where the reading next changes, if it's moving.
    fn tick(&self, frame: &mut Frame) {
        if self.running() {
            let s = self.seconds_at(frame.time());
            frame.redraw_in((s * 10.0).floor() / 10.0 + 0.1 - s);
        }
    }
}

impl Widget for Stopwatch {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        self.tick(frame);
        let color = if self.running() { TEXT } else { MUTED };
        show(frame, area, &reading(self.seconds_at(frame.time())), color);
    }

    fn size(&self) -> Option<(usize, usize)> {
        Some((big_width(&reading(self.banked)), 3))
    }
}

/// Time counted down from a length you give it, then done: a [`Stopwatch`] that knows when
/// to stop. It reads what's left (`4:59.9`), large when there's room, with a bar under it
/// emptying as it goes, and turns sage when it's done. Like a stopwatch, it asks for frames
/// only while it runs, and asks for the one where it finishes, so an app's
/// [`view`](super::App::view) sees [`done`](Timer::done) on time.
///
/// ```
/// use std::time::Duration;
/// use tinsel::app::{Frame, Timer};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut tea = Timer::new(Duration::from_secs(180));
/// tea.start_at(0.0);
/// let mut frame = Frame::new(10, 1).at(60.0);
/// frame.render(frame.area(), &tea);
/// assert_eq!(frame.snapshot().plain(), "2:00.0");
/// assert!(!tea.done_at(179.9) && tea.done_at(180.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timer {
    length: f64,
    watch: Stopwatch,
}

impl Timer {
    /// A timer for `length`, stopped at the start.
    pub fn new(length: Duration) -> Self {
        Timer {
            length: length.as_secs_f64(),
            watch: Stopwatch::new(),
        }
    }

    /// Start counting down from now, carrying on from wherever it stopped.
    pub fn start(&mut self) {
        self.watch.start();
    }

    /// Stop counting down, keeping what's left.
    pub fn stop(&mut self) {
        self.watch.stop();
    }

    /// Start it if it's stopped and stop it if it's running.
    pub fn toggle(&mut self) {
        self.watch.toggle();
    }

    /// Back to its whole length, stopped.
    pub fn reset(&mut self) {
        self.watch.reset();
    }

    /// Whether it's counting down: not once it's done.
    pub fn running(&self) -> bool {
        self.watch.running() && !self.done()
    }

    /// Whether it's run its whole length.
    pub fn done(&self) -> bool {
        self.done_at(super::time())
    }

    /// What's left of it, now.
    pub fn remaining(&self) -> Duration {
        Duration::from_secs_f64(self.remaining_at(super::time()))
    }

    /// [`start`](Timer::start) at `now` seconds on the app's clock, for tests.
    pub fn start_at(&mut self, now: f64) {
        self.watch.start_at(now);
    }

    /// [`stop`](Timer::stop) at `now` seconds on the app's clock, for tests.
    pub fn stop_at(&mut self, now: f64) {
        self.watch.stop_at(now);
    }

    /// [`done`](Timer::done) at `now` seconds on the app's clock.
    pub fn done_at(&self, now: f64) -> bool {
        self.watch.seconds_at(now) >= self.length
    }

    /// Seconds left at `now` on the app's clock.
    pub fn remaining_at(&self, now: f64) -> f64 {
        (self.length - self.watch.seconds_at(now)).max(0.0)
    }
}

impl Widget for Timer {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        let now = frame.time();
        let left = self.remaining_at(now);
        let done = self.done_at(now);
        if self.watch.running() && !done {
            // the next tenth-second boundary counting down. We display the remaining time rounded
            // up, so the timer only reads 0:00.0 once it's actually done
            let next = (left * 10.0).ceil() / 10.0 - 0.1;
            frame.redraw_in((left - next).max(0.001));
        }
        let color = match (done, self.watch.running()) {
            (true, _) => SAGE,
            (false, true) => TEXT,
            (false, false) => MUTED,
        };
        let rows = show(frame, area, &reading((left * 10.0).ceil() / 10.0), color);
        if area.height > rows {
            let bar = Rect::new(
                area.x,
                area.y + rows,
                area.width.min(big_width(&reading(self.length)).max(10)),
                1,
            );
            let fraction = if self.length > 0.0 { left / self.length } else { 0.0 };
            let line = if done {
                paint(SAGE, &"━".repeat(bar.width))
            } else {
                crate::bar(fraction as f32, bar.width).to_string()
            };
            frame.print(bar, 0, &line);
        }
    }

    fn size(&self) -> Option<(usize, usize)> {
        Some((big_width(&reading(self.length)), 4))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(widget: impl Widget, t: f64, w: usize, h: usize) -> (String, bool) {
        crate::set_color_mode(crate::ColorMode::None);
        let mut frame = Frame::new(w, h).at(t);
        frame.render(frame.area(), widget);
        (frame.snapshot().plain(), frame.wants_redraw())
    }

    #[test]
    fn readings_go_to_the_tenth_then_drop_it_after_an_hour() {
        assert_eq!(reading(0.0), "0:00.0");
        assert_eq!(reading(7.39), "0:07.3");
        assert_eq!(reading(600.0), "10:00.0");
        assert_eq!(reading(3723.0), "1:02:03");
        assert_eq!(reading(-4.0), "0:00.0");
    }

    #[test]
    fn a_stopwatch_keeps_its_time_while_stopped_and_rests() {
        let mut w = Stopwatch::new();
        w.start_at(1.0);
        w.stop_at(3.5);
        w.toggle_at(10.0);
        assert!(w.running());
        assert_eq!(w.seconds_at(11.0), 3.5);
        w.toggle_at(11.0);
        assert_eq!(
            draw(w, 99.0, 10, 1),
            ("0:03.5".into(), false),
            "stopped, it asks for nothing"
        );
        w.reset();
        assert_eq!(w, Stopwatch::new());
    }

    #[test]
    fn a_running_stopwatch_asks_for_the_next_tenth() {
        let mut w = Stopwatch::new();
        w.start_at(0.0);
        crate::set_color_mode(crate::ColorMode::None);
        let mut frame = Frame::new(10, 1).at(2.04);
        frame.render(frame.area(), w);
        assert!(frame.wants_redraw());
        assert!((frame.wants().at.unwrap() - 2.1).abs() < 1e-9);
    }

    #[test]
    fn readings_go_large_when_there_is_room() {
        let mut w = Stopwatch::new();
        w.start_at(0.0);
        let (drawn, _) = draw(w, 12.0, 40, 3);
        assert_eq!(drawn.lines().count(), 3, "{drawn}");
        assert_eq!(drawn, big("0:12.0").plain());
    }

    #[test]
    fn a_timer_counts_down_rounding_up_and_finishes_on_time() {
        let mut t = Timer::new(Duration::from_secs(3));
        assert_eq!(draw(t, 0.0, 10, 1).0, "0:03.0");
        t.start_at(0.0);
        assert_eq!(draw(t, 0.01, 10, 1).0, "0:03.0", "the tenth it's in, rounded up");
        assert_eq!(draw(t, 2.95, 10, 1).0, "0:00.1");
        assert!(!t.done_at(2.999));
        assert_eq!(draw(t, 3.2, 10, 1), ("0:00.0".into(), false), "done, it rests");
        assert_eq!(t.remaining_at(9.0), 0.0);
    }

    #[test]
    fn a_timer_shows_a_bar_emptying_under_it() {
        let mut t = Timer::new(Duration::from_secs(10));
        t.start_at(0.0);
        let (drawn, _) = draw(t, 5.0, 12, 2);
        let bar = drawn.lines().nth(1).unwrap();
        assert_eq!(
            bar.chars().count(),
            12,
            "as wide as it's given, up to the large reading's width: {drawn}"
        );
        let (done, _) = draw(t, 10.0, 12, 2);
        assert_eq!(done.lines().nth(1), Some("━".repeat(12).as_str()));
    }
}
