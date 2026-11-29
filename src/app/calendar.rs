//! A month to move through a day, a week or a month at a time.

use super::{Event, Frame, Key, Keymap, Rect, Widget};
use crate::prompt::Date;
use crate::style::Rgb;

/// A month laid out Monday to Sunday, as [`prompt::date`](crate::prompt::date) shows it: the
/// chosen day as a pill, today underlined, and any days you [`mark`](Calendar::mark) in a
/// colour of their own, for what's on. Keep the chosen [`Date`] in your app and move it with
/// [`Calendar::handle`].
///
/// ```
/// use tinsel::app::{Calendar, Event, Frame, Key, Keymap};
/// use tinsel::prompt::Date;
/// use tinsel::Rgb;
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut day = Date::new(2026, 12, 4).unwrap();
/// Calendar::handle(&mut day, &Event::Key(Key::Down), Keymap::Vim);
/// assert_eq!(day, Date::new(2026, 12, 11).unwrap());
///
/// let release = Date::new(2026, 12, 18).unwrap();
/// let calendar = Calendar::new(day).mark(release, Rgb(140, 200, 160));
/// let mut frame = Frame::new(28, 8);
/// frame.render(frame.area(), calendar);
/// assert_eq!(frame.snapshot().plain().lines().next(), Some("   December 2026"));
/// ```
#[derive(Clone, Debug)]
pub struct Calendar {
    at: Date,
    today: Option<Date>,
    marks: Vec<(Date, Rgb)>,
}

impl Calendar {
    /// The month `at` is in, with `at` chosen.
    pub fn new(at: Date) -> Self {
        Calendar {
            at,
            today: None,
            marks: Vec::new(),
        }
    }

    /// Which day is underlined as today: [`Date::today`] unless this says otherwise, for tests
    /// and for calendars somewhere else in the world.
    #[must_use]
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// Show `day` in `color`. A day marked twice takes the colour it was marked with last.
    #[must_use]
    pub fn mark(mut self, day: Date, color: Rgb) -> Self {
        self.marks.push((day, color));
        self
    }

    /// Move `day` in response to an event, as [`prompt::date`](crate::prompt::date) does: ←→ a
    /// day, ↑↓ a week, Page Up/Down a month, Home and End to the month's first and last
    /// days, and with [`Keymap::Vim`] h/j/k/l, `[` `]` a month and `t` back to today. Returns
    /// whether it moved.
    pub fn handle(day: &mut Date, event: &Event, keymap: Keymap) -> bool {
        let vim = keymap == Keymap::Vim;
        let Event::Key(key) = event else {
            return false;
        };
        let to = match key {
            Key::Left => day.add_days(-1),
            Key::Right => day.add_days(1),
            Key::Up => day.add_days(-7),
            Key::Down => day.add_days(7),
            Key::PageUp => day.add_months(-1),
            Key::PageDown => day.add_months(1),
            Key::Home => day.add_days(1 - i64::from(day.day())),
            Key::End => day.add_months(1).add_days(-i64::from(day.add_months(1).day())),
            Key::Char('h') if vim => day.add_days(-1),
            Key::Char('l') if vim => day.add_days(1),
            Key::Char('k') if vim => day.add_days(-7),
            Key::Char('j') if vim => day.add_days(7),
            Key::Char('[') if vim => day.add_months(-1),
            Key::Char(']') if vim => day.add_months(1),
            Key::Char('t') if vim => Date::today(),
            _ => return false,
        };
        let moved = to != *day;
        *day = to;
        moved
    }
}

impl Widget for Calendar {
    fn render(&self, area: Rect, frame: &mut Frame) {
        let today = self.today.unwrap_or_else(Date::today);
        for (y, line) in crate::prompt::month(self.at, today, "", &self.marks)
            .iter()
            .enumerate()
            .take(area.height)
        {
            frame.print(area, y, line);
        }
    }

    fn size(&self) -> Option<(usize, usize)> {
        // a title, the days' names, and up to six weeks
        Some((28, 8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u8, d: u8) -> Date {
        Date::new(y, m, d).unwrap()
    }

    fn press(day: &mut Date, key: Key) -> bool {
        Calendar::handle(day, &Event::Key(key), Keymap::Vim)
    }

    #[test]
    fn days_weeks_and_months_and_the_ends_of_one() {
        let mut d = date(2026, 1, 31);
        press(&mut d, Key::PageDown);
        assert_eq!(d, date(2026, 2, 28), "a shorter month keeps to its last day");
        press(&mut d, Key::Home);
        assert_eq!(d, date(2026, 2, 1));
        press(&mut d, Key::End);
        assert_eq!(d, date(2026, 2, 28));
        press(&mut d, Key::Right);
        assert_eq!(d, date(2026, 3, 1));
        press(&mut d, Key::Char('k'));
        assert_eq!(d, date(2026, 2, 22));
        assert!(press(&mut d, Key::Home));
        assert!(!press(&mut d, Key::Home), "already on the first");
    }

    #[test]
    fn arrows_leave_letters_alone() {
        let mut d = date(2026, 6, 15);
        assert!(!Calendar::handle(&mut d, &Event::Key(Key::Char('l')), Keymap::Arrows));
        assert!(!press(&mut d, Key::Char('x')));
        assert_eq!(d, date(2026, 6, 15));
    }

    #[test]
    fn a_month_starts_under_its_weekday_and_marks_show() {
        crate::set_color_mode(crate::ColorMode::None);
        let mut frame = Frame::new(28, 8);
        let c = Calendar::new(date(2026, 12, 4))
            .today(date(2026, 12, 1))
            .mark(date(2026, 12, 25), Rgb(1, 2, 3));
        frame.render(frame.area(), c);
        let drawn = frame.snapshot().plain();
        let lines: Vec<&str> = drawn.lines().collect();
        assert_eq!(lines[1], " Mo  Tu  We  Th  Fr  Sa  Su");
        assert_eq!(
            lines[2], "      1   2   3   4   5   6",
            "December 2026 starts on a Tuesday"
        );
        let colored = crate::style::with_color_mode(crate::ColorMode::TrueColor, || {
            let mut frame = Frame::new(28, 8);
            frame.render(
                frame.area(),
                Calendar::new(date(2026, 12, 4)).mark(date(2026, 12, 25), Rgb(1, 2, 3)),
            );
            frame.snapshot().lines().join("\n")
        });
        assert!(colored.contains("38;2;1;2;3"), "{colored}");
    }
}
