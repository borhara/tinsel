//! A command palette: everything an app can do, found by typing a few letters of it.

use std::cell::Cell;

use super::look::Look;
use super::{Choice, Event, Frame, Key, Keymap, Mouse, MouseKind, Pen, Rect, Spans, TextInput, Widget};
use crate::style::palette::{LINE, MUTED, SOFT, TEXT};
use crate::style::{Rgb, bold, paint};
use crate::text::{Fuzzy, fuzzy, highlight};

/// The most items it shows at once; the rest scroll.
const ROWS: usize = 10;

/// Everything an app can do in one list, found by typing a few letters of it, the best
/// match first: the box that opens over editors with Ctrl-Shift-P or Ctrl-K. Each item can
/// show a hint on the right, its key say, so the palette teaches the keys as it's used.
///
/// Open it from your app's [`event`](super::App::event) (with [`reset`](Palette::reset), so
/// it starts empty), draw it last over the whole screen, and hand it every event while it's
/// open. ↑↓ move, Enter or a click picks, Esc or a click outside closes it.
///
/// ```
/// use tinsel::app::{Choice, Event, Frame, Key, Palette};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut palette = Palette::new(["Open file", "Save", "Split pane", "Quit"]).hint(1, "⌃S");
/// for c in "spl".chars() {
///     palette.handle(&Event::Key(Key::Char(c)));
/// }
/// assert_eq!(palette.handle(&Event::Key(Key::Enter)), Some(Choice::Picked(2)));
///
/// palette.reset();
/// let mut frame = Frame::new(30, 8);
/// frame.render(frame.area(), &palette);
/// let shown = frame.snapshot().plain();
/// assert_eq!(shown.lines().nth(3), Some("  │ › Open file            │"));
/// assert_eq!(shown.lines().nth(4), Some("  │   Save              ⌃S │"));
/// ```
#[derive(Clone, Debug)]
pub struct Palette {
    items: Vec<(String, String)>,
    query: TextInput,
    /// What's showing, best match first while there's a query: an index into `items` each.
    shown: Vec<(usize, Option<Fuzzy>)>,
    selected: usize,
    top: Cell<usize>,
    // where the list and the whole box were last drawn, for hit-testing clicks
    list: Cell<Rect>,
    drawn: Cell<Rect>,
    look: Look,
    fade: bool,
}

impl Palette {
    /// A palette of these items, in the order they're shown before anything's typed.
    pub fn new<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self {
        let items: Vec<(String, String)> = items.into_iter().map(|s| (s.into(), String::new())).collect();
        let mut query = TextInput::new().placeholder("type to search");
        query.set_focused(true);
        let mut palette = Palette {
            items,
            query,
            shown: Vec::new(),
            selected: 0,
            top: Cell::new(0),
            list: Cell::new(Rect::default()),
            drawn: Cell::new(Rect::default()),
            look: Look::default(),
            fade: true,
        };
        palette.narrow();
        palette
    }

    /// Text on the right of item `index`, quieter: its key, as [`Key::symbol`] writes it.
    #[must_use]
    pub fn hint(mut self, index: usize, hint: impl Into<String>) -> Self {
        if let Some(item) = self.items.get_mut(index) {
            item.1 = hint.into();
        }
        self
    }

    /// The quiet text in the box before anything's typed: "type to search" unless set.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.query = self.query.placeholder(text);
        self
    }

    /// Fill the box with this colour, as [`Panel::background`](super::Panel::background)
    /// does: an app's own colour for what pops up. Without it, what's behind shows through.
    ///
    /// ```
    /// use tinsel::Rgb;
    /// use tinsel::app::Palette;
    ///
    /// let palette = Palette::new(["Save", "Quit"])
    ///     .background(Rgb(44, 33, 51))
    ///     .highlight(Rgb(70, 46, 74))
    ///     .accent(Rgb(120, 170, 255))
    ///     .title("commands")
    ///     .footer("enter run · esc close")
    ///     .fade(false);
    /// ```
    #[must_use]
    pub fn background(mut self, color: Rgb) -> Self {
        self.look.background = Some(color);
        self
    }

    /// The tint along the row the cursor's on: a dusky rose unless set.
    #[must_use]
    pub fn highlight(mut self, color: Rgb) -> Self {
        self.look.highlight = color;
        self
    }

    /// The colour of what marks the chosen row, its hint, and the letters the search
    /// matched: tinsel's rose unless set.
    #[must_use]
    pub fn accent(mut self, color: Rgb) -> Self {
        self.look.accent = color;
        self
    }

    /// Text on the box's top edge, saying what it's for.
    #[must_use]
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.look.title = text.into();
        self
    }

    /// Text on the box's bottom edge: its keys, say.
    #[must_use]
    pub fn footer(mut self, text: impl Into<String>) -> Self {
        self.look.footer = text.into();
        self
    }

    /// Whether the rest of the screen fades while it's open, to draw the eye to it. Yes
    /// unless turned off.
    #[must_use]
    pub fn fade(mut self, fade: bool) -> Self {
        self.fade = fade;
        self
    }

    /// Empty the box and go back to the top, for opening it again.
    pub fn reset(&mut self) {
        self.query.clear();
        self.selected = 0;
        self.top.set(0);
        self.narrow();
    }

    /// What's been typed.
    pub fn query(&self) -> String {
        self.query.value()
    }

    /// The item the cursor is on, if anything matches.
    pub fn selected(&self) -> Option<usize> {
        self.shown.get(self.selected).map(|(i, _)| *i)
    }

    /// Search, move and pick in response to an event. Returns the item picked, if one was,
    /// or [`Choice::Dismissed`] when it should close.
    pub fn handle(&mut self, event: &Event) -> Option<Choice> {
        match event {
            Event::Key(Key::Esc) => return Some(Choice::Dismissed),
            Event::Key(Key::Enter) => return self.selected().map(Choice::Picked),
            Event::Mouse(Mouse {
                kind: MouseKind::Click | MouseKind::RightClick,
                x,
                y,
                ..
            }) => {
                if !self.drawn.get().contains(*x, *y) {
                    return Some(Choice::Dismissed);
                }
                let list = self.list.get();
                if list.contains(*x, *y) {
                    let at = self.top.get() + (*y - list.y);
                    if at < self.shown.len() {
                        self.selected = at;
                        return self.selected().map(Choice::Picked);
                    }
                }
                return None;
            }
            _ => {}
        }
        if super::navigate(&mut self.selected, self.shown.len(), event, Keymap::Picker) {
            return None;
        }
        let before = self.query.value();
        self.query.handle(event);
        if self.query.value() != before {
            self.selected = 0;
            self.narrow();
        }
        None
    }

    /// Show what matches the query, best first, or everything in order without one.
    fn narrow(&mut self) {
        let query = self.query.value();
        self.shown = if query.is_empty() {
            (0..self.items.len()).map(|i| (i, None)).collect()
        } else {
            let mut hits: Vec<_> = self
                .items
                .iter()
                .enumerate()
                .filter_map(|(i, (label, _))| fuzzy(label, &query).map(|f| (i, Some(f))))
                .collect();
            hits.sort_by_key(|(_, f)| f.as_ref().map_or(0, |f| -f.score));
            hits
        };
        self.selected = self.selected.min(self.shown.len().saturating_sub(1));
    }
}

impl Widget for Palette {
    fn render(&self, area: Rect, frame: &mut Frame) {
        let w = area.width.saturating_sub(4).min(64);
        let rows = self.shown.len().clamp(1, ROWS);
        let h = (rows + 4).min(area.height);
        if w < 12 || h < 5 {
            return;
        }
        let x = area.x + (area.width - w) / 2;
        let y = area.y + (area.height - h) / 4;
        let rect = Rect::new(x, y, w, h);
        self.drawn.set(rect);
        if self.fade {
            frame.fade(area);
        }
        frame.shadow(rect);
        self.look.edges(frame, rect);

        let edge = Pen::fg(LINE);
        let across = "─".repeat(w - 2);
        frame.print_in(rect, 2, &format!("├{across}┤"), edge);
        for row in [1].into_iter().chain(3..h - 1) {
            frame.put(x, y + row, '│', edge);
            frame.put(x + w - 1, y + row, '│', edge);
        }
        frame.render(Rect::new(x + 2, y + 1, w - 4, 1), &self.query);

        let list = Rect::new(x + 1, y + 3, w - 2, h - 4);
        self.list.set(list);
        if self.shown.is_empty() {
            frame.print_in(list, 0, "  nothing matches", Pen::fg(MUTED));
            return;
        }
        let top = super::keep_in_view(self.top.get(), self.selected, list.height);
        self.top.set(top);
        for (row, (i, hit)) in self.shown.iter().enumerate().skip(top).take(list.height) {
            let line = list.row(row - top);
            let (label, hint) = &self.items[*i];
            let chosen = row == self.selected;
            let color = if chosen { TEXT } else { SOFT };
            let hits = hit.as_ref().map_or(&[][..], |f| &f.hits[..]);
            let accent = self.look.accent;
            let name = highlight(label, hits, |s| bold(&paint(accent, s)), |_, s| paint(color, s));
            let lead = if chosen {
                Spans::new().paint(accent, "› ")
            } else {
                Spans::new().raw("  ")
            };
            let name = if chosen { bold(&name) } else { name };
            frame.print_spans(line, 0, &Spans::new().raw(" ").append(lead).raw(name));
            if !hint.is_empty() {
                let room = Rect::new(line.x, line.y, line.width - 1, 1);
                frame.print_right(room, 0, &paint(if chosen { accent } else { MUTED }, hint));
            }
            if chosen {
                frame.tint(line, self.look.highlight);
            }
        }
        let n = self.shown.len();
        if n > list.height {
            let bar = Rect::new(list.x + list.width - 1, list.y, 1, list.height);
            frame.render(bar, super::Scrollbar::new(top, n));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(palette: &mut Palette, text: &str) {
        for c in text.chars() {
            palette.handle(&Event::Key(Key::Char(c)));
        }
    }

    #[test]
    fn typing_narrows_and_ranks_the_items() {
        let mut palette = Palette::new(["Save all", "Save", "Search files", "Quit"]);
        typed(&mut palette, "sa");
        assert_eq!(palette.selected(), Some(1), "the shorter, closer match first");
        palette.handle(&Event::Key(Key::Down));
        assert_eq!(palette.selected(), Some(0));
        typed(&mut palette, "zz");
        assert_eq!(palette.selected(), None);
        assert_eq!(palette.handle(&Event::Key(Key::Enter)), None, "nothing to pick");
        palette.handle(&Event::Key(Key::Backspace));
        palette.handle(&Event::Key(Key::Backspace));
        assert_eq!(palette.query(), "sa");
        assert_eq!(palette.handle(&Event::Key(Key::Esc)), Some(Choice::Dismissed));
        palette.reset();
        assert_eq!((palette.query().as_str(), palette.selected()), ("", Some(0)));
    }

    #[test]
    fn it_takes_a_title_footer_and_colours_of_its_own() {
        crate::set_color_mode(crate::ColorMode::None);
        let palette = Palette::new(["one"]).title("commands").footer("esc").fade(false);
        let mut frame = Frame::new(30, 8);
        frame.render(frame.area(), &palette);
        let shown = frame.snapshot().plain();
        assert!(shown.contains("╭─ commands ─"), "{shown}");
        assert!(shown.contains("─ esc ─╯"), "{shown}");
    }

    #[test]
    fn a_click_picks_or_closes() {
        let mut palette = Palette::new(["one", "two"]);
        let mut frame = Frame::new(40, 12);
        frame.render(frame.area(), &palette);
        let list = palette.list.get();
        let click = |x, y| Event::Mouse(Mouse::new(MouseKind::Click, x, y));
        assert_eq!(palette.handle(&click(list.x + 3, list.y + 1)), Some(Choice::Picked(1)));
        assert_eq!(palette.handle(&click(0, 0)), Some(Choice::Dismissed));
    }
}
