//! Which page of several is showing, for lists split into pages.

use std::ops::Range;

use super::{Frame, Rect, Widget};
use crate::style::paint;
use crate::style::palette::{MUTED, ROSE, TEXT, TRACK};

/// Which page of several is showing: a dot for each page with the one showing lit up, or
/// `3 / 12` when there are too many dots for the room. Keep the page in your app, move it
/// with [`navigate`](super::navigate) (or ← →), and take the items it shows with
/// [`Pages::items`].
///
/// ```
/// use tinsel::app::{Frame, Pages};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let files: Vec<u32> = (0..23).collect();
/// let pages = Pages::count(files.len(), 10);
/// assert_eq!(pages, 3);
/// assert_eq!(&files[Pages::items(2, 10, files.len())], &[20, 21, 22]);
///
/// let mut frame = Frame::new(12, 1);
/// frame.render(frame.area(), Pages::new(1, pages));
/// assert_eq!(frame.snapshot().plain(), "○ ● ○");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pages {
    page: usize,
    total: usize,
}

impl Pages {
    /// Page `page` (from 0) of `total` showing.
    pub fn new(page: usize, total: usize) -> Self {
        Pages { page, total }
    }

    /// How many pages `len` items take, `per_page` to a page: at least one, so an empty list
    /// still has a page to show it's empty on.
    pub fn count(len: usize, per_page: usize) -> usize {
        len.div_ceil(per_page.max(1)).max(1)
    }

    /// The items on page `page` of `len` items, `per_page` to a page, to slice the list with.
    /// Past the last page, the range is empty.
    pub fn items(page: usize, per_page: usize, len: usize) -> Range<usize> {
        let per = per_page.max(1);
        let start = page.saturating_mul(per).min(len);
        start..start.saturating_add(per).min(len)
    }
}

impl Widget for Pages {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() || self.total == 0 {
            return;
        }
        let page = self.page.min(self.total - 1);
        let line = if self.total * 2 - 1 <= area.width {
            (0..self.total)
                .map(|i| {
                    if i == page {
                        paint(ROSE, "●")
                    } else {
                        paint(TRACK, "○")
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            // `3 / 12`, for when the dots don't fit
            format!(
                "{} {}",
                paint(TEXT, &(page + 1).to_string()),
                paint(MUTED, &format!("/ {}", self.total))
            )
        };
        frame.print(area, 0, &line);
    }

    fn size(&self) -> Option<(usize, usize)> {
        Some(((self.total * 2).saturating_sub(1), 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(pages: Pages, w: usize) -> String {
        crate::set_color_mode(crate::ColorMode::None);
        let mut frame = Frame::new(w, 1);
        frame.render(frame.area(), pages);
        frame.snapshot().plain()
    }

    #[test]
    fn dots_when_they_fit_and_numbers_when_they_dont() {
        assert_eq!(draw(Pages::new(0, 3), 5), "● ○ ○");
        assert_eq!(draw(Pages::new(2, 9), 6), "3 / 9");
        assert_eq!(draw(Pages::new(9, 3), 5), "○ ○ ●", "a page past the end shows the last");
        assert_eq!(draw(Pages::new(0, 0), 5), "");
    }

    #[test]
    fn pages_split_a_list_without_running_off_its_end() {
        assert_eq!(Pages::count(0, 10), 1);
        assert_eq!(Pages::count(10, 10), 1);
        assert_eq!(Pages::count(11, 10), 2);
        assert_eq!(Pages::count(5, 0), 5, "no items a page is taken as one");
        assert_eq!(Pages::items(1, 10, 15), 10..15);
        assert_eq!(Pages::items(5, 10, 15), 15..15);
        assert_eq!(Pages::items(usize::MAX, usize::MAX, 3), 3..3);
    }
}
