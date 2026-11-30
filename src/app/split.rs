//! An area split in two with a line you can drag.

use std::cell::Cell;

use super::{Event, Frame, MouseKind, Rect, Widget};
use crate::style::palette::{LINE, ROSE};

/// An area split in two side by side ([`columns`](Split::columns)) or one above the other
/// ([`rows`](Split::rows)), with a thin line between them that the mouse can drag to give one
/// side more room. Keep one in your app, ask it for the two [`areas`](Split::areas) in
/// [`view`](super::App::view), draw it to draw the line, and hand it mouse events in
/// [`event`](super::App::event).
///
/// ```
/// use tinsel::app::{Event, Frame, Mouse, MouseKind, Rect, Split};
///
/// let mut split = Split::columns(0.5);
/// let area = Rect::new(0, 0, 21, 5);
/// let [left, right] = split.areas(area);
/// assert_eq!((left.width, right.width), (10, 10));
///
/// // drag the line from column 10 to column 5
/// split.handle(&Event::Mouse(Mouse::new(MouseKind::Click, 10, 2)));
/// split.handle(&Event::Mouse(Mouse::new(MouseKind::Drag, 5, 2)));
/// split.handle(&Event::Mouse(Mouse::new(MouseKind::Release, 5, 2)));
/// let [left, right] = split.areas(area);
/// assert_eq!((left.width, right.width), (5, 15));
/// ```
#[derive(Clone, Debug)]
pub struct Split {
    across: bool,
    at: f32,
    min: usize,
    dragging: bool,
    // where it was last laid out, so mouse drags can find the divider
    area: Cell<Rect>,
}

impl Split {
    /// Two areas side by side, the first taking `fraction` of the width.
    pub fn columns(fraction: f32) -> Self {
        Split::new(true, fraction)
    }

    /// Two areas one above the other, the first taking `fraction` of the height.
    pub fn rows(fraction: f32) -> Self {
        Split::new(false, fraction)
    }

    fn new(across: bool, fraction: f32) -> Self {
        Split {
            across,
            at: crate::widgets::fraction(fraction),
            min: 3,
            dragging: false,
            area: Cell::new(Rect::default()),
        }
    }

    /// The fewest columns (or rows) either side keeps, however far the line is dragged: 3
    /// unless this says otherwise.
    #[must_use]
    pub fn min(mut self, cells: usize) -> Self {
        self.min = cells;
        self
    }

    /// How much of the room the first area has, from 0 to 1.
    pub fn fraction(&self) -> f32 {
        self.at
    }

    /// Give the first area `fraction` of the room.
    pub fn set_fraction(&mut self, fraction: f32) {
        self.at = crate::widgets::fraction(fraction);
    }

    /// Move the line `cells` columns (or rows) on, back for less than 0, as keys might.
    pub fn nudge(&mut self, cells: isize) {
        let room = self.room(self.area.get());
        if room > 0 {
            let line = self.line(self.area.get()) as isize - self.start(self.area.get()) as isize + cells;
            self.at = crate::widgets::fraction(line as f32 / room as f32);
        }
    }

    /// Whether the line is being dragged.
    pub fn dragging(&self) -> bool {
        self.dragging
    }

    /// The two areas either side of the line in `area`. The line has a column (or row) of
    /// its own between them.
    pub fn areas(&self, area: Rect) -> [Rect; 2] {
        self.area.set(area);
        let line = self.line(area);
        if self.across {
            let first = Rect::new(area.x, area.y, line - area.x, area.height);
            let second = Rect::new(
                line + 1,
                area.y,
                (area.x + area.width).saturating_sub(line + 1),
                area.height,
            );
            [first, second]
        } else {
            let first = Rect::new(area.x, area.y, area.width, line - area.y);
            let second = Rect::new(
                area.x,
                line + 1,
                area.width,
                (area.y + area.height).saturating_sub(line + 1),
            );
            [first, second]
        }
    }

    /// Drag the line with the mouse: a click on it (or a cell either side, as it's thin)
    /// takes hold of it, dragging moves it, letting go puts it down. Returns whether it
    /// moved or was taken hold of.
    pub fn handle(&mut self, event: &Event) -> bool {
        let Event::Mouse(m) = event else { return false };
        let area = self.area.get();
        let (pos, across) = if self.across { (m.x, m.y) } else { (m.y, m.x) };
        let (lo, hi) = if self.across {
            (area.y, area.y + area.height)
        } else {
            (area.x, area.x + area.width)
        };
        match m.kind {
            MouseKind::Click if (lo..hi).contains(&across) && pos.abs_diff(self.line(area)) <= 1 => {
                self.dragging = true;
                true
            }
            MouseKind::Drag if self.dragging => {
                let room = self.room(area);
                if room == 0 {
                    return false;
                }
                let before = self.at;
                let to = pos.saturating_sub(self.start(area));
                self.at = crate::widgets::fraction(to as f32 / room as f32);
                self.at != before
            }
            MouseKind::Release if self.dragging => {
                self.dragging = false;
                true
            }
            _ => false,
        }
    }

    /// The first column (or row) of `area` across the split.
    fn start(&self, area: Rect) -> usize {
        if self.across { area.x } else { area.y }
    }

    /// The columns (or rows) shared between the two sides, the line's aside.
    fn room(&self, area: Rect) -> usize {
        (if self.across { area.width } else { area.height }).saturating_sub(1)
    }

    /// The column (or row) the line is on, keeping `min` either side where there's room.
    fn line(&self, area: Rect) -> usize {
        let room = self.room(area);
        let min = self.min.min(room / 2);
        let first = ((room as f32 * self.at).round() as usize).clamp(min, room - min);
        self.start(area) + first
    }
}

impl Widget for Split {
    /// Draws the line, lit up while it's dragged.
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        let [first, _] = self.areas(area);
        let color = if self.dragging { ROSE } else { LINE };
        if self.across {
            frame.vline(first.x + first.width, area.y, area.height, color);
        } else {
            frame.hline(area.x, first.y + first.height, area.width, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Mouse;

    fn mouse(kind: MouseKind, x: usize, y: usize) -> Event {
        Event::Mouse(Mouse::new(kind, x, y))
    }

    #[test]
    fn the_line_has_a_cell_of_its_own_and_keeps_its_distance_from_the_edges() {
        let area = Rect::new(2, 1, 11, 4);
        let [a, b] = Split::columns(0.5).areas(area);
        assert_eq!((a, b), (Rect::new(2, 1, 5, 4), Rect::new(8, 1, 5, 4)));
        let [a, _] = Split::columns(0.0).areas(area);
        assert_eq!(a.width, 3, "3 columns kept at least");
        let [a, b] = Split::rows(1.0).min(1).areas(area);
        assert_eq!((a.height, b.height), (2, 1));
        let [a, b] = Split::columns(0.5).areas(Rect::new(0, 0, 1, 1));
        assert_eq!((a.width, b.width), (0, 0), "no room for anything but the line");
    }

    #[test]
    fn dragging_takes_hold_near_the_line_and_lets_go() {
        let mut s = Split::rows(0.5).min(0);
        let area = Rect::new(0, 0, 10, 11);
        s.areas(area);
        assert!(!s.handle(&mouse(MouseKind::Click, 4, 2)), "too far from the line");
        assert!(s.handle(&mouse(MouseKind::Click, 4, 6)));
        assert!(s.dragging());
        assert!(s.handle(&mouse(MouseKind::Drag, 4, 8)));
        assert!(s.handle(&mouse(MouseKind::Release, 4, 8)));
        assert!(
            !s.handle(&mouse(MouseKind::Drag, 4, 2)),
            "let go, dragging does nothing"
        );
        assert_eq!(s.areas(area)[0].height, 8);
    }

    #[test]
    fn nudging_moves_the_line_a_cell_at_a_time() {
        let mut s = Split::columns(0.5);
        let area = Rect::new(0, 0, 21, 3);
        s.areas(area);
        s.nudge(2);
        assert_eq!(s.areas(area)[0].width, 12);
        s.nudge(-100);
        assert_eq!(s.areas(area)[0].width, 3);
    }

    #[test]
    fn draws_the_line_between_the_areas() {
        crate::set_color_mode(crate::ColorMode::None);
        let s = Split::columns(0.5);
        let mut frame = Frame::new(9, 2);
        frame.render(frame.area(), &s);
        assert_eq!(frame.snapshot().plain(), "    │\n    │");
    }
}
