//! How a box that pops up over an app is coloured and edged: [`Menu`](super::Menu) and
//! [`Palette`](super::Palette) take the same colours and the same title and footer, so an
//! app can draw both in its own colours.

use super::{Frame, Pen, Rect, Spans};
use crate::style::palette::{BERRY, LINE, MUTED, ROSE, SOFT, TRACK};
use crate::style::{Rgb, mix};
use crate::text;

#[derive(Clone, Debug)]
pub(super) struct Look {
    /// What the box is filled with, if anything: what's behind shows through without it.
    pub background: Option<Rgb>,
    /// The tint along the chosen row.
    pub highlight: Rgb,
    /// What marks the chosen row: its marker, its hint and the letters a search matched.
    pub accent: Rgb,
    /// On the top edge, after its corner.
    pub title: String,
    /// On the bottom edge, before its corner.
    pub footer: String,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            background: None,
            highlight: mix(TRACK, BERRY, 0.35),
            accent: ROSE,
            title: String::new(),
            footer: String::new(),
        }
    }
}

impl Look {
    /// How wide the edges need the box to be for the title and footer to fit.
    pub fn min_width(&self) -> usize {
        let edge = |s: &str| if s.is_empty() { 0 } else { text::width(s) + 6 };
        edge(&self.title).max(edge(&self.footer))
    }

    /// The box at `rect`: cleared, filled, its top and bottom edges with the title and footer
    /// on them. The sides are left to whoever draws the rows, as rules cross them.
    pub fn edges(&self, frame: &mut Frame, rect: Rect) {
        let (w, h) = (rect.width, rect.height);
        frame.clear(rect);
        if let Some(bg) = self.background {
            frame.tint(rect, bg);
        }
        let edge = Pen::fg(LINE);
        frame.print_spans(rect, 0, &across(w, '╭', '╮', &self.title, Pen::fg(SOFT), edge, false));
        let footer = across(w, '╰', '╯', &self.footer, Pen::fg(MUTED), edge, true);
        frame.print_spans(rect.row(h - 1), 0, &footer);
    }
}

/// An edge `w` wide from corner to corner, with `label` on it a short run of line in from
/// the left, or from the right if `right` as a panel's footer is, or none where it doesn't fit.
fn across(w: usize, left: char, right: char, label: &str, look: Pen, edge: Pen, end: bool) -> Spans<'static> {
    let label = if label.is_empty() || w < 8 {
        String::new()
    } else {
        text::truncate(label, w - 6)
    };
    let run = if label.is_empty() {
        w.saturating_sub(2)
    } else {
        w.saturating_sub(text::width(&label) + 5)
    };
    let (before, after) = if end { (run, 1) } else { (1, run) };
    let mut line = Spans::new().push(edge, left.to_string());
    if label.is_empty() {
        line = line.push(edge, "─".repeat(run));
    } else {
        line = line
            .push(edge, "─".repeat(before))
            .push(edge, " ")
            .push(look, label)
            .push(edge, " ")
            .push(edge, "─".repeat(after));
    }
    line.push(edge, right.to_string())
}
