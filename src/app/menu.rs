//! Menus: a list that pops up over the app, and a bar of them along the top.

use std::cell::Cell;

use super::look::Look;
use super::{Event, Frame, Key, Mouse, MouseKind, Pen, Rect, Scrollbar, Spans, Widget};
use crate::style::palette::{BERRY, LINE, MUTED, SOFT, TEXT, TRACK};
use crate::style::{Rgb, mix};
use crate::text;

/// What happened to a menu or palette: something was picked, or it was closed without.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Choice {
    /// The item at this index was picked.
    Picked(usize),
    /// Esc, or a click somewhere else: close it and carry on.
    Dismissed,
}

#[derive(Clone, Debug)]
struct Item {
    label: String,
    hint: String,
    enabled: bool,
    rule_after: bool,
}

/// A list that pops up over the app with its top left at a point: a context menu where
/// someone right-clicked, or what drops down from a [`MenuBar`]. Each item can show a hint
/// on the right (its key, say), be greyed out, or have a rule under it to group it with
/// the ones above.
///
/// Keep one in your app while it's open, draw it last, over the whole screen, and hand it
/// events: ↑↓ move past what's greyed out, Enter or a click picks, and Esc or a click
/// outside closes it.
///
/// ```
/// use tinsel::app::{Choice, Event, Frame, Key, Menu};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut menu = Menu::new(["Copy", "Paste", "Delete"]).hint(0, "⌃C").disabled(1).rule_after(1).at(1, 0);
/// let mut frame = Frame::new(17, 6);
/// frame.render(frame.area(), &menu);
/// assert_eq!(
///     frame.snapshot().plain(),
///     " ╭──────────────╮\n │ › Copy    ⌃C │\n │   Paste      │\n ├──────────────┤\n │   Delete     │\n ╰──────────────╯"
/// );
/// menu.handle(&Event::Key(Key::Down));
/// assert_eq!(menu.handle(&Event::Key(Key::Enter)), Some(Choice::Picked(2)));
/// ```
#[derive(Clone, Debug)]
pub struct Menu {
    items: Vec<Item>,
    highlighted: usize,
    at: (usize, usize),
    // where it was last drawn, for hit-testing clicks
    drawn: Cell<Rect>,
    look: Look,
    max_rows: Option<usize>,
    // the first row showing, of the items and rules, while they don't all fit
    top: Cell<usize>,
}

impl Menu {
    /// A menu of these items, the first highlighted.
    pub fn new<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self {
        let mut menu = Menu {
            items: items
                .into_iter()
                .map(|label| Item {
                    label: label.into(),
                    hint: String::new(),
                    enabled: true,
                    rule_after: false,
                })
                .collect(),
            highlighted: 0,
            at: (0, 0),
            drawn: Cell::new(Rect::default()),
            look: Look::default(),
            max_rows: None,
            top: Cell::new(0),
        };
        menu.highlighted = menu.first();
        menu
    }

    /// Fill the box with this colour, as [`Panel::background`](super::Panel::background)
    /// does. Without it, what's behind shows through.
    ///
    /// ```
    /// use tinsel::Rgb;
    /// use tinsel::app::{Frame, Menu};
    ///
    /// tinsel::set_color_mode(tinsel::ColorMode::None);
    /// let names = (1..=20).map(|n| format!("change {n}"));
    /// let menu = Menu::new(names)
    ///     .background(Rgb(44, 33, 51))
    ///     .highlight(Rgb(70, 46, 74))
    ///     .accent(Rgb(120, 170, 255))
    ///     .title("undo")
    ///     .max_rows(3);
    /// let mut frame = Frame::new(18, 5);
    /// frame.render(frame.area(), &menu);
    /// assert_eq!(
    ///     frame.snapshot().plain(),
    ///     "╭─ undo ──────╮\n│ › change 1  ┃\n│   change 2  │\n│   change 3  │\n╰─────────────╯"
    /// );
    /// ```
    #[must_use]
    pub fn background(mut self, color: Rgb) -> Self {
        self.look.background = Some(color);
        self
    }

    /// The tint along the highlighted item: a dusky rose unless set.
    #[must_use]
    pub fn highlight(mut self, color: Rgb) -> Self {
        self.look.highlight = color;
        self
    }

    /// The colour of the highlighted item's hint and of the scrollbar: tinsel's rose unless
    /// set.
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

    /// Show at most this many rows (items and rules), scrolling through the rest with a
    /// scrollbar on the right edge. It scrolls anyway where the screen's too short for all
    /// of them.
    #[must_use]
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = Some(rows.max(1));
        self
    }

    /// Text on the right of item `index`, quieter: its key, `⌃C`, or `…` for one that asks more.
    #[must_use]
    pub fn hint(mut self, index: usize, hint: impl Into<String>) -> Self {
        if let Some(item) = self.items.get_mut(index) {
            item.hint = hint.into();
        }
        self
    }

    /// Grey out item `index`: it's shown, and passed over.
    #[must_use]
    pub fn disabled(mut self, index: usize) -> Self {
        if let Some(item) = self.items.get_mut(index) {
            item.enabled = false;
        }
        self.highlighted = self.first();
        self
    }

    /// A rule under item `index`, to group it with those above.
    #[must_use]
    pub fn rule_after(mut self, index: usize) -> Self {
        if let Some(item) = self.items.get_mut(index) {
            item.rule_after = true;
        }
        self
    }

    /// Where its top left corner goes. It's moved in to fit the screen.
    #[must_use]
    pub fn at(mut self, x: usize, y: usize) -> Self {
        self.place(x, y);
        self
    }

    /// Move its top left corner to `x`, `y`, as for a menu opened where someone clicked,
    /// and highlight its first item again.
    pub fn place(&mut self, x: usize, y: usize) {
        self.at = (x, y);
        self.highlighted = self.first();
    }

    /// Highlight item `index`, as a dropdown does its choice when it opens, or a list of
    /// past states the one you're in. An item that's greyed out can't be highlighted.
    ///
    /// ```
    /// use tinsel::app::Menu;
    ///
    /// let mut menu = Menu::new(["Undo", "Redo", "Delete"]).disabled(1);
    /// menu.set_highlighted(2);
    /// assert_eq!(menu.highlighted(), 2);
    /// menu.set_highlighted(1);
    /// assert_eq!(menu.highlighted(), 2, "greyed out");
    /// ```
    pub fn set_highlighted(&mut self, index: usize) {
        if self.items.get(index).is_some_and(|i| i.enabled) {
            self.highlighted = index;
        }
    }

    /// Draw it as it would be at `at`, kept inside `area`.
    pub(super) fn draw_at(&self, area: Rect, at: (usize, usize), frame: &mut Frame) {
        self.draw(area, at, frame);
    }

    /// The item highlighted now.
    pub fn highlighted(&self) -> usize {
        self.highlighted
    }

    /// How many items it has.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether it has no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The first item that isn't greyed out.
    fn first(&self) -> usize {
        self.items.iter().position(|i| i.enabled).unwrap_or(0)
    }

    /// The next item that isn't greyed out, going `down` or up and round at the ends.
    fn step(&self, down: bool) -> usize {
        let n = self.items.len();
        let mut at = self.highlighted;
        for _ in 0..n {
            at = if down { (at + 1) % n } else { (at + n - 1) % n };
            if self.items[at].enabled {
                return at;
            }
        }
        self.highlighted
    }

    /// Move through the menu in response to an event. Returns what was picked, if anything
    /// was, or [`Choice::Dismissed`] when it should close.
    pub fn handle(&mut self, event: &Event) -> Option<Choice> {
        if self.items.is_empty() {
            return matches!(event, Event::Key(Key::Esc)).then_some(Choice::Dismissed);
        }
        match event {
            Event::Key(Key::Up | Key::BackTab | Key::Ctrl('p') | Key::Char('k')) => self.highlighted = self.step(false),
            Event::Key(Key::Down | Key::Tab | Key::Ctrl('n') | Key::Char('j')) => self.highlighted = self.step(true),
            Event::Key(Key::Home) => self.highlighted = self.first(),
            Event::Key(Key::End) => {
                self.highlighted = self.items.iter().rposition(|i| i.enabled).unwrap_or(0);
            }
            Event::Key(Key::Enter | Key::Char(' ')) if self.items[self.highlighted].enabled => {
                return Some(Choice::Picked(self.highlighted));
            }
            Event::Key(Key::Esc) => return Some(Choice::Dismissed),
            Event::Mouse(Mouse {
                kind: MouseKind::Click | MouseKind::RightClick,
                x,
                y,
                ..
            }) => {
                let drawn = self.drawn.get();
                if !drawn.contains(*x, *y) {
                    return Some(Choice::Dismissed);
                }
                let picked = self.item_on_row(*y - drawn.y)?;
                self.highlighted = picked;
                return self.items[picked].enabled.then_some(Choice::Picked(picked));
            }
            _ => {}
        }
        None
    }

    /// Which item is on row `row` of the box, counting its top border as 0.
    fn item_on_row(&self, row: usize) -> Option<usize> {
        let line = (self.top.get() + row).checked_sub(1)?;
        self.lines().get(line).copied().flatten()
    }

    /// The box's rows between its edges, each an item's index or a rule.
    fn lines(&self) -> Vec<Option<usize>> {
        let mut out = Vec::with_capacity(self.items.len());
        for (i, item) in self.items.iter().enumerate() {
            out.push(Some(i));
            if item.rule_after {
                out.push(None);
            }
        }
        out
    }

    /// The width and height of the box.
    fn dims(&self) -> (usize, usize) {
        let label = self.items.iter().map(|i| text::width(&i.label)).max().unwrap_or(0);
        let hint = self.items.iter().map(|i| text::width(&i.hint)).max().unwrap_or(0);
        let hint = if hint == 0 { 0 } else { hint + 2 };
        let rows = self.lines().len().min(self.max_rows.unwrap_or(usize::MAX));
        ((label + hint + 6).max(self.look.min_width()), rows + 2)
    }

    /// Draw the box with its top left as near `at` as fits in `area`.
    fn draw(&self, area: Rect, at: (usize, usize), frame: &mut Frame) {
        let (w, h) = self.dims();
        let (w, h) = (w.min(area.width), h.min(area.height));
        if w < 4 || h < 3 {
            return;
        }
        let x = at.0.clamp(area.x, area.x + area.width - w);
        let y = at.1.clamp(area.y, area.y + area.height - h);
        let rect = Rect::new(x, y, w, h);
        self.drawn.set(rect);
        frame.shadow(rect);
        self.look.edges(frame, rect);
        let edge = Pen::fg(LINE);
        let lines = self.lines();
        let rows = h - 2;
        let at = lines.iter().position(|l| *l == Some(self.highlighted)).unwrap_or(0);
        let top = super::keep_in_view(self.top.get().min(lines.len().saturating_sub(rows)), at, rows);
        self.top.set(top);
        let inner = Rect::new(x + 1, y, w - 2, h);
        for (row, line) in lines
            .iter()
            .enumerate()
            .skip(top)
            .take(rows)
            .map(|(n, l)| (n - top + 1, l))
        {
            let Some(i) = *line else {
                frame.print_in(rect, row, &format!("├{}┤", "─".repeat(w - 2)), edge);
                continue;
            };
            let item = &self.items[i];
            frame.put(x, y + row, '│', edge);
            frame.put(x + w - 1, y + row, '│', edge);
            let lit = i == self.highlighted && item.enabled;
            let pen = match (item.enabled, lit) {
                (false, _) => Pen::fg(MUTED),
                (true, true) => Pen::fg(TEXT).bold(),
                (true, false) => Pen::fg(SOFT),
            };
            // marked as well as lit, so it still shows without colour
            let lead = if lit {
                Spans::new().raw(" ").paint(self.look.accent, "› ")
            } else {
                Spans::new().raw("   ")
            };
            frame.print_spans(inner, row, &lead.push(pen, item.label.as_str()));
            if !item.hint.is_empty() {
                let room = Rect::new(inner.x, inner.y, inner.width - 1, inner.height);
                let color = if lit { self.look.accent } else { MUTED };
                frame.print_right(room, row, &crate::paint(color, &item.hint));
            }
            if lit {
                frame.tint(inner.row(row), self.look.highlight);
            }
        }
        if lines.len() > rows {
            let bar = Rect::new(x + w - 1, y + 1, 1, rows);
            frame.render(bar, Scrollbar::new(top, lines.len()).color(self.look.accent));
        }
    }
}

impl Widget for Menu {
    fn render(&self, area: Rect, frame: &mut Frame) {
        self.draw(area, self.at, frame);
    }

    fn size(&self) -> Option<(usize, usize)> {
        Some(self.dims())
    }
}

/// A bar of menus along the top of an app: `File  Edit  View`, each opening a [`Menu`]
/// below its title. Open one with F10, Alt and a title's first letter, or a click on it;
/// ←→ go between them while one's open.
///
/// Draw it last, over the whole screen, so an open menu lies over the rest; it takes the
/// top row. Hand it every event first: while a menu's open it takes them all.
///
/// ```
/// use tinsel::app::{Event, Frame, Key, Menu, MenuBar};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut bar = MenuBar::new()
///     .menu("File", Menu::new(["New", "Open", "Quit"]))
///     .menu("Edit", Menu::new(["Undo", "Redo"]));
/// bar.handle(&Event::Key(Key::Alt('e')));
/// bar.handle(&Event::Key(Key::Down));
/// assert_eq!(bar.handle(&Event::Key(Key::Enter)), Some((1, 1)));
/// assert!(!bar.is_open());
///
/// let mut frame = Frame::new(20, 1);
/// frame.render(frame.area(), &bar);
/// assert_eq!(frame.snapshot().plain(), " File  Edit");
/// ```
#[derive(Clone, Debug, Default)]
pub struct MenuBar {
    menus: Vec<(String, Menu)>,
    open: Option<usize>,
    // where it was last drawn, for hit-testing clicks on the titles
    drawn: Cell<Rect>,
}

impl MenuBar {
    /// A bar with no menus yet.
    pub fn new() -> Self {
        MenuBar::default()
    }

    /// Add a menu with this title.
    #[must_use]
    pub fn menu(mut self, title: impl Into<String>, menu: Menu) -> Self {
        self.menus.push((title.into(), menu));
        self
    }

    /// Which menu is open, if one is.
    pub fn open(&self) -> Option<usize> {
        self.open
    }

    /// Whether a menu is open, and taking the keys.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Close whatever's open.
    pub fn close(&mut self) {
        self.open = None;
    }

    /// Open menu `index`, its first item highlighted.
    pub fn show(&mut self, index: usize) {
        if index < self.menus.len() {
            let x = self.title_x(index);
            self.menus[index].1.place(x.saturating_sub(1), 1);
            self.open = Some(index);
        }
    }

    /// The column title `index` starts in.
    fn title_x(&self, index: usize) -> usize {
        let start = self.drawn.get().x + 1;
        start
            + self.menus[..index]
                .iter()
                .map(|(t, _)| text::width(t) + 2)
                .sum::<usize>()
    }

    /// Open, move through and pick from the menus in response to an event. Returns the
    /// menu and item picked, if one was. While a menu is open, every event is its.
    pub fn handle(&mut self, event: &Event) -> Option<(usize, usize)> {
        if self.menus.is_empty() {
            return None;
        }
        let n = self.menus.len();
        if let Event::Mouse(Mouse {
            kind: MouseKind::Click,
            x,
            y,
            ..
        }) = event
        {
            let bar = self.drawn.get();
            if bar.contains(*x, *y) {
                let hit = (0..n).find(|&i| {
                    let start = self.title_x(i);
                    (start.saturating_sub(1)..start + text::width(&self.menus[i].0) + 1).contains(x)
                });
                match hit {
                    Some(i) if self.open != Some(i) => self.show(i),
                    _ => self.close(),
                }
                return None;
            }
        }
        let Some(open) = self.open else {
            match event {
                Event::Key(Key::F(10)) => self.show(0),
                Event::Key(Key::Alt(c)) => {
                    let c = c.to_lowercase().next().unwrap_or(*c);
                    let hit = self.menus.iter().position(|(t, _)| t.to_lowercase().starts_with(c));
                    if let Some(i) = hit {
                        self.show(i);
                    }
                }
                _ => {}
            }
            return None;
        };
        match event {
            Event::Key(Key::Left) => self.show((open + n - 1) % n),
            Event::Key(Key::Right) => self.show((open + 1) % n),
            Event::Key(Key::F(10)) => self.close(),
            _ => match self.menus[open].1.handle(event) {
                Some(Choice::Picked(item)) => {
                    self.close();
                    return Some((open, item));
                }
                Some(Choice::Dismissed) => self.close(),
                None => {}
            },
        }
        None
    }
}

impl Widget for MenuBar {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        self.drawn.set(area.row(0));
        let band = mix(TRACK, BERRY, 0.35);
        for (i, (title, _)) in self.menus.iter().enumerate() {
            let x = self.title_x(i);
            let open = self.open == Some(i);
            let pen = if open { Pen::fg(TEXT).bold() } else { Pen::fg(SOFT) };
            let w = frame.print_in(
                Rect::new(x, area.y, area.width.saturating_sub(x - area.x), 1),
                0,
                title,
                pen,
            );
            if open {
                frame.tint(Rect::new(x - 1, area.y, w + 2, 1), band);
            }
        }
        if let Some(open) = self.open {
            let menu = &self.menus[open].1;
            let x = self.title_x(open).saturating_sub(1);
            menu.draw(
                Rect::new(area.x, area.y + 1, area.width, area.height - 1),
                (x, area.y + 1),
                frame,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(k: Key) -> Event {
        Event::Key(k)
    }

    fn click(x: usize, y: usize) -> Event {
        Event::Mouse(Mouse::new(MouseKind::Click, x, y))
    }

    #[test]
    fn a_menu_passes_over_what_is_greyed_out() {
        let mut menu = Menu::new(["a", "b", "c"]).disabled(0).disabled(2);
        assert_eq!(menu.highlighted(), 1);
        menu.handle(&key(Key::Down));
        assert_eq!(menu.highlighted(), 1);
        let mut menu = Menu::new(["a", "b", "c"]).disabled(1);
        menu.handle(&key(Key::Down));
        assert_eq!(menu.highlighted(), 2);
        menu.handle(&key(Key::Down));
        assert_eq!(menu.highlighted(), 0, "round to the top");
        assert_eq!(menu.handle(&key(Key::Esc)), Some(Choice::Dismissed));
    }

    #[test]
    fn a_click_picks_an_item_or_closes_the_menu() {
        let mut menu = Menu::new(["one", "two", "three"]).rule_after(0).at(2, 1);
        let mut frame = Frame::new(20, 10);
        frame.render(frame.area(), &menu);
        // the box's top is row 1; "two" is below the rule, on row 4
        assert_eq!(menu.handle(&click(4, 4)), Some(Choice::Picked(1)));
        assert_eq!(menu.handle(&click(4, 3)), None, "the rule");
        assert_eq!(menu.handle(&click(19, 9)), Some(Choice::Dismissed));
    }

    #[test]
    fn a_long_menu_scrolls_to_keep_the_highlight_in_view() {
        let mut menu = Menu::new((0..10).map(|n| format!("item {n}"))).max_rows(3);
        let mut frame = Frame::new(20, 10);
        for _ in 0..5 {
            menu.handle(&key(Key::Down));
        }
        frame.render(frame.area(), &menu);
        let shown = frame.snapshot().plain();
        assert!(shown.contains("item 5") && !shown.contains("item 2"), "{shown}");
        // the box's top is row 0, and item 5 is the last of the three rows
        assert_eq!(menu.handle(&click(3, 2)), Some(Choice::Picked(4)));
        let short = Menu::new((0..10).map(|n| format!("item {n}")));
        let mut frame = Frame::new(20, 5);
        frame.render(frame.area(), &short);
        assert_eq!(
            frame.snapshot().plain().lines().count(),
            5,
            "it scrolls in a short screen too"
        );
    }

    #[test]
    fn a_menu_has_a_title_and_footer_on_its_edges() {
        let menu = Menu::new(["one"]).title("pick").footer("esc");
        let mut frame = Frame::new(16, 3);
        frame.render(frame.area(), &menu);
        assert_eq!(frame.snapshot().plain(), "╭─ pick ─╮\n│ › one  │\n╰── esc ─╯");
    }

    #[test]
    fn a_menu_moves_in_to_fit() {
        let menu = Menu::new(["cut", "copy"]).at(18, 9);
        let mut frame = Frame::new(20, 10);
        frame.render(frame.area(), &menu);
        let shown = frame.snapshot().plain();
        assert_eq!(shown.lines().nth(6), Some("          ╭────────╮"), "{shown}");
    }

    #[test]
    fn the_bar_opens_menus_and_goes_between_them() {
        let mut bar = MenuBar::new()
            .menu("File", Menu::new(["New", "Quit"]))
            .menu("View", Menu::new(["Zoom"]));
        let mut frame = Frame::new(30, 8);
        frame.render(frame.area(), &bar);
        assert_eq!(bar.handle(&key(Key::Down)), None);
        assert!(!bar.is_open(), "closed, keys go to the app");
        bar.handle(&key(Key::F(10)));
        assert_eq!(bar.open(), Some(0));
        bar.handle(&key(Key::Left));
        assert_eq!(bar.open(), Some(1), "round to the last");
        bar.handle(&key(Key::Esc));
        assert!(!bar.is_open());
        // "View" starts at column 7
        bar.handle(&click(8, 0));
        assert_eq!(bar.open(), Some(1));
        frame.render(frame.area(), &bar);
        assert!(frame.snapshot().plain().lines().nth(2).unwrap().contains("Zoom"));
        bar.handle(&click(8, 0));
        assert!(!bar.is_open(), "a second click closes it");
    }
}
