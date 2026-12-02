//! Choices in a form: a box to tick, and one of a few options.

use super::{Event, Frame, Key, Mouse, MouseKind, Pen, Rect, Spans, Widget};
use crate::style::mix;
use crate::style::palette::{BERRY, MUTED, ROSE, SOFT, TEXT, TRACK};
use crate::text;

/// The tint behind a focused choice, as behind a list's chosen row.
fn lit() -> crate::Rgb {
    mix(TRACK, BERRY, 0.35)
}

/// A box to tick, `◉ label` when ticked and `○ label` when not. Keep whether it's ticked in
/// your app, and flip it with [`Checkbox::handle`] while it has the focus.
///
/// ```
/// use tinsel::app::{Checkbox, Event, Frame, Key};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut notify = false;
/// Checkbox::handle(&mut notify, &Event::Key(Key::Char(' ')));
/// assert!(notify);
///
/// let mut frame = Frame::new(16, 1);
/// frame.render(frame.area(), Checkbox::new("email me", notify));
/// assert_eq!(frame.snapshot().plain(), "◉ email me");
/// ```
#[derive(Clone, Debug)]
pub struct Checkbox {
    label: String,
    checked: bool,
    focused: bool,
}

impl Checkbox {
    /// A box labelled `label`, ticked or not.
    pub fn new(label: impl Into<String>, checked: bool) -> Self {
        Checkbox {
            label: label.into(),
            checked,
            focused: false,
        }
    }

    /// Whether it has the keys, which lights it up.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Flip `checked` on Space or Enter. Returns whether it flipped.
    pub fn handle(checked: &mut bool, event: &Event) -> bool {
        match event {
            Event::Key(Key::Char(' ') | Key::Enter) => {
                *checked = !*checked;
                true
            }
            _ => false,
        }
    }

    /// Flip `checked` on a click anywhere in `area`, where it was drawn. Returns whether it
    /// flipped.
    pub fn click(checked: &mut bool, area: Rect, event: &Event) -> bool {
        match event {
            Event::Mouse(Mouse {
                kind: MouseKind::Click,
                x,
                y,
                ..
            }) if area.contains(*x, *y) => {
                *checked = !*checked;
                true
            }
            _ => false,
        }
    }
}

impl Widget for Checkbox {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        let line = row(self.checked, &self.label, self.focused, '◉');
        let w = frame.print_spans(area, 0, &line);
        if self.focused {
            frame.tint(Rect::new(area.x, area.y, w, 1), lit());
        }
    }

    fn size(&self) -> Option<(usize, usize)> {
        Some((text::width(&self.label) + 2, 1))
    }
}

/// A mark and a label, as a checkbox or one of a radio's options draws it.
fn row(on: bool, label: &str, focused: bool, mark: char) -> Spans<'_> {
    let mark = if on {
        (Pen::fg(ROSE), mark)
    } else {
        (Pen::fg(MUTED), '○')
    };
    let label_pen = match (focused, on) {
        (true, _) => Pen::fg(TEXT).bold(),
        (false, true) => Pen::fg(TEXT),
        (false, false) => Pen::fg(SOFT),
    };
    Spans::new()
        .push(mark.0, mark.1.to_string())
        .raw(" ")
        .push(label_pen, label)
}

/// One of a few options, one to a row with the chosen one marked: `● weekly` among
/// `○ daily` and `○ monthly`. Keep the chosen index in your app and move it with
/// [`Radio::handle`] while it has the focus; ↑↓ choose as they move, as radio buttons do.
///
/// ```
/// use tinsel::app::{Event, Frame, Key, Radio};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut often = 0;
/// Radio::handle(&mut often, 3, &Event::Key(Key::Down));
///
/// let mut frame = Frame::new(12, 3);
/// frame.render(frame.area(), Radio::new(["daily", "weekly", "monthly"]).selected(often));
/// assert_eq!(frame.snapshot().plain(), "○ daily\n● weekly\n○ monthly");
/// ```
#[derive(Clone, Debug)]
pub struct Radio {
    options: Vec<String>,
    selected: usize,
    focused: bool,
}

impl Radio {
    /// These options, the first chosen.
    pub fn new<S: Into<String>>(options: impl IntoIterator<Item = S>) -> Self {
        Radio {
            options: options.into_iter().map(Into::into).collect(),
            selected: 0,
            focused: false,
        }
    }

    /// Which option is chosen.
    #[must_use]
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Whether it has the keys, which lights up the chosen option.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Choose another of `len` options in response to an event: ↑↓ (or ←→, or k/j) one
    /// at a time, going round at the ends, Home and End to the first and last. Returns
    /// whether the choice changed.
    pub fn handle(selected: &mut usize, len: usize, event: &Event) -> bool {
        if len == 0 {
            return false;
        }
        let at = (*selected).min(len - 1);
        let to = match event {
            Event::Key(Key::Up | Key::Left | Key::Char('k')) => (at + len - 1) % len,
            Event::Key(Key::Down | Key::Right | Key::Char('j')) => (at + 1) % len,
            Event::Key(Key::Home) => 0,
            Event::Key(Key::End) => len - 1,
            _ => return false,
        };
        let changed = to != *selected;
        *selected = to;
        changed
    }

    /// Which option a click at `x`, `y` lands on, for a radio drawn at `area`.
    pub fn at(&self, area: Rect, x: usize, y: usize) -> Option<usize> {
        if !area.contains(x, y) {
            return None;
        }
        let i = y - area.y;
        (i < self.options.len()).then_some(i)
    }
}

impl Widget for Radio {
    fn render(&self, area: Rect, frame: &mut Frame) {
        for (i, option) in self.options.iter().enumerate().take(area.height) {
            let chosen = i == self.selected;
            let line = row(chosen, option, self.focused && chosen, '●');
            let w = frame.print_spans(area.row(i), 0, &line);
            if self.focused && chosen {
                frame.tint(Rect::new(area.x, area.y + i, w, 1), lit());
            }
        }
    }

    fn size(&self) -> Option<(usize, usize)> {
        let widest = self.options.iter().map(|o| text::width(o)).max().unwrap_or(0);
        Some((widest + 2, self.options.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checkbox_flips_on_space_enter_or_a_click() {
        let mut on = false;
        assert!(Checkbox::handle(&mut on, &Event::Key(Key::Enter)));
        assert!(on);
        assert!(!Checkbox::handle(&mut on, &Event::Key(Key::Char('x'))));
        let area = Rect::new(2, 1, 10, 1);
        let click = |x, y| Event::Mouse(Mouse::new(MouseKind::Click, x, y));
        assert!(!Checkbox::click(&mut on, area, &click(0, 1)));
        assert!(Checkbox::click(&mut on, area, &click(5, 1)));
        assert!(!on);
    }

    #[test]
    fn a_radio_goes_round_and_takes_clicks() {
        let mut at = 0;
        assert!(Radio::handle(&mut at, 3, &Event::Key(Key::Up)));
        assert_eq!(at, 2);
        assert!(Radio::handle(&mut at, 3, &Event::Key(Key::Char('j'))));
        assert_eq!(at, 0);
        assert!(!Radio::handle(&mut at, 3, &Event::Key(Key::Home)));
        assert!(!Radio::handle(&mut at, 0, &Event::Key(Key::Down)));
        let radio = Radio::new(["a", "b"]);
        let area = Rect::new(0, 4, 5, 3);
        assert_eq!(radio.at(area, 1, 5), Some(1));
        assert_eq!(radio.at(area, 1, 6), None);
        assert_eq!(radio.at(area, 1, 2), None);
    }

    #[test]
    fn a_focused_choice_is_lit_up() {
        let mut frame = Frame::new(10, 2);
        frame.render(Rect::new(0, 0, 10, 1), Checkbox::new("on", true).focused(true));
        frame.render(Rect::new(0, 1, 10, 1), Checkbox::new("off", false));
        assert_eq!(frame.snapshot().plain(), "◉ on\n○ off");
        assert_eq!(Radio::new(["one", "three"]).size(), Some((7, 2)));
    }
}
