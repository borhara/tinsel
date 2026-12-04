//! `tinsel widgets`: a full-screen gallery of the app widgets, each one live to try.

use std::io::IsTerminal;
use std::time::Duration;

use tinsel::Tree;
use tinsel::app::{
    self, App, Calendar, Canvas, Checkbox, Choice, Dropdown, Event, FilePicker, Flow, Focus, Frame, Key, Keymap, List,
    Menu, MenuBar, Mouse, MouseKind, Pages, Palette, Panel, Radio, Size::*, Split, Stopwatch, Tabs, TextInput, Timer,
    TreeState, TreeView, hints,
};
use tinsel::palette::{BLUSH, LINE, MUTED, ROSE, SAGE, TEXT};
use tinsel::prompt::Date;
use tinsel::{Rgb, paint};

const TABS: [&str; 8] = [
    "tree", "canvas", "clocks", "calendar", "files", "pages", "forms", "menus",
];

/// The parts of the forms tab, in Tab's order.
#[derive(Clone, Copy, PartialEq)]
enum Field {
    Name,
    Notify,
    Often,
    Region,
}

const OFTEN: [&str; 3] = ["daily", "weekly", "monthly"];

/// What the menus tab's menus hold, as (menu, items), for the palette to offer too.
const MENUS: [(&str, &[&str]); 3] = [
    ("File", &["New", "Open…", "Save", "Quit"]),
    ("Edit", &["Undo", "Redo", "Cut", "Copy", "Paste"]),
    ("View", &["Zoom in", "Zoom out", "Next tab"]),
];

/// Items for the pages tab.
const ITEMS: usize = 57;
const PER_PAGE: usize = 8;

struct Gallery {
    tab: usize,
    tree: Tree,
    tree_state: TreeState,
    split: Split,
    watch: Stopwatch,
    timer: Timer,
    day: Date,
    files: FilePicker,
    picked: Option<String>,
    page: usize,
    focus: Focus<Field>,
    name: TextInput,
    notify: bool,
    often: usize,
    region: Dropdown,
    bar: MenuBar,
    context: Option<Menu>,
    palette: Option<Palette>,
    did: String,
    /// Below the prompt, where there's no mouse to drag the split with.
    inline: bool,
}

impl Gallery {
    fn new(tab: usize, inline: bool) -> Self {
        let tree = Tree::new("tinsel")
            .child(
                Tree::new("src")
                    .child(
                        Tree::new("app")
                            .leaf("canvas.rs")
                            .leaf("clock.rs")
                            .leaf("tree.rs")
                            .leaf("split.rs"),
                    )
                    .child(Tree::new("prompt").leaf("toggle.rs").leaf("slider.rs").leaf("rank.rs"))
                    .leaf("lib.rs")
                    .leaf("widgets.rs"),
            )
            .child(Tree::new("examples").leaf("dashboard.rs").leaf("form.rs"))
            .child(Tree::new("bench").leaf("main.rs"))
            .leaf("Cargo.toml")
            .leaf("README.md");
        let mut tree_state = TreeState::new();
        tree_state.select(&[0, 0]);
        let mut timer = Timer::new(Duration::from_secs(10));
        timer.start();
        let mut watch = Stopwatch::new();
        watch.start();
        Gallery {
            tab,
            tree,
            tree_state,
            split: Split::columns(0.45),
            watch,
            timer,
            day: Date::today(),
            files: FilePicker::new("."),
            picked: None,
            page: 0,
            focus: Focus::new([Field::Name, Field::Notify, Field::Often, Field::Region]),
            name: TextInput::new().placeholder("my-app"),
            notify: true,
            often: 1,
            region: Dropdown::new(["eu-west-2", "us-east-1", "ap-south-1", "sa-east-1"]),
            bar: MenuBar::new()
                .menu(
                    "File",
                    Menu::new(MENUS[0].1.iter().copied())
                        .hint(1, "⌃O")
                        .hint(2, "⌃S")
                        .rule_after(2),
                )
                .menu(
                    "Edit",
                    Menu::new(MENUS[1].1.iter().copied())
                        .hint(0, "⌃Z")
                        .disabled(1)
                        .rule_after(1)
                        .hint(3, "⌃C"),
                )
                .menu("View", Menu::new(MENUS[2].1.iter().copied()).hint(0, "+").hint(1, "-")),
            context: None,
            palette: None,
            did: String::new(),
            inline,
        }
        .focused()
    }

    /// Let the forms tab's parts know which of them has the focus.
    fn focused(mut self) -> Self {
        self.sync_focus();
        self
    }

    fn sync_focus(&mut self) {
        self.name.set_focused(self.focus.is(Field::Name));
        self.region.set_focused(self.focus.is(Field::Region));
    }

    /// Something picked from the menus tab's menus, bar or palette.
    fn did(&mut self, menu: usize, item: usize) -> Flow {
        let (title, items) = MENUS[menu];
        match items[item] {
            "Quit" => return Flow::Quit,
            "Next tab" => self.tab = (self.tab + 1) % TABS.len(),
            what => self.did = format!("{title} › {what}"),
        }
        Flow::Continue
    }

    /// The palette, offering every menu's items, with the menu bar's hints.
    fn palette() -> Palette {
        let items: Vec<String> = MENUS
            .iter()
            .flat_map(|(title, items)| items.iter().map(move |i| format!("{title}: {i}")))
            .collect();
        Palette::new(items)
            .hint(1, "⌃O")
            .hint(2, "⌃S")
            .hint(4, "⌃Z")
            .hint(7, "⌃C")
    }

    /// The keys the footer shows for the tab that's open.
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        let mut keys = match TABS[self.tab] {
            "tree" if self.inline => vec![("↑↓", "move"), ("←→", "close · open"), ("[ ]", "move the line")],
            "tree" => vec![("↑↓", "move"), ("←→", "close · open"), ("drag", "the line")],
            "canvas" => vec![],
            "clocks" => vec![("space", "stopwatch"), ("t", "timer"), ("r", "reset")],
            "calendar" => vec![("←→↑↓", "day · week"), ("pgup/pgdn", "month"), ("t", "today")],
            "files" => vec![
                ("↑↓", "move"),
                ("enter", "open · pick"),
                ("type", "filter"),
                ("⌫", "up"),
            ],
            "pages" => vec![("←→", "page")],
            "forms" => vec![
                ("tab", "next field"),
                ("space", "tick"),
                ("↑↓", "choose"),
                ("enter", "drop down"),
            ],
            _ if self.inline => vec![("f10", "menu bar"), ("m", "menu"), ("ctrl-k", "palette")],
            _ => vec![("f10", "menu bar"), ("right-click", "menu"), ("ctrl-k", "palette")],
        };
        if TABS[self.tab] != "forms" {
            keys.push(("tab", "next"));
        }
        if !matches!(TABS[self.tab], "files" | "forms") {
            keys.push(("q", "quit"));
        }
        keys
    }

    fn tree(&self, frame: &mut Frame, area: app::Rect) {
        let panel = Panel::new("TreeView and Split");
        frame.render(area, &panel);
        let inside = app::Widget::inner(&panel, area);
        let [left, right] = self.split.areas(inside);
        frame.render(left, TreeView::new(&self.tree).state(&self.tree_state));
        let chosen = self.tree_state.selected_in(&self.tree).map_or("", Tree::label);
        let path: Vec<String> = self.tree_state.selected().iter().map(|i| i.to_string()).collect();
        let about = format!(
            "{}\n\n{} {}\n{} [{}]",
            paint(TEXT, "the cursor, as the app sees it"),
            paint(MUTED, "label"),
            paint(BLUSH, chosen),
            paint(MUTED, "path "),
            path.join(", "),
        );
        let right = app::Rect::new(right.x + 2, right.y, right.width.saturating_sub(2), right.height);
        frame.render(right, about.as_str());
        // the split's divider, drawn through the panel border so it joins at the top and bottom
        let color = if self.split.dragging() { ROSE } else { LINE };
        frame.vline(left.x + left.width, area.y, area.height, color);
    }

    fn canvas(&self, frame: &mut Frame, area: app::Rect) {
        frame.animate();
        let t = frame.time();
        let wave = |phase: f64, k: f64| {
            (0..=200).map(move |i| {
                let x = i as f64 / 200.0 * std::f64::consts::TAU * 2.0;
                (x, (x * k + t * 2.0 + phase).sin() * 0.8)
            })
        };
        let orbit = (t * 1.3).sin_cos();
        let canvas = Canvas::new()
            .x_bounds(0.0, std::f64::consts::TAU * 2.0)
            .y_bounds(-1.2, 1.2)
            .line((0.0, 0.0), (std::f64::consts::TAU * 2.0, 0.0), Rgb(70, 60, 66))
            .path(wave(0.0, 1.0), ROSE)
            .path(wave(2.0, 1.5), BLUSH)
            .circle((6.3 + orbit.0 * 3.0, orbit.1 * 0.6), 0.6, SAGE)
            .label(
                (0.2, 1.1),
                "Canvas: braille, two dots across and four down a cell",
                MUTED,
            );
        frame.render(area, Panel::new("Canvas").body(canvas));
    }

    fn clocks(&self, frame: &mut Frame, area: app::Rect) {
        let [top, bottom] = area.rows([Fill(1), Fill(1)]);
        let state = |running| {
            if running {
                paint(SAGE, "running")
            } else {
                paint(MUTED, "stopped")
            }
        };
        frame.render(
            top,
            Panel::new("Stopwatch")
                .status(state(self.watch.running()))
                .body(self.watch)
                .padding(2, 1),
        );
        let status = if self.timer.done() {
            paint(SAGE, "done")
        } else {
            state(self.timer.running())
        };
        frame.render(
            bottom,
            Panel::new("Timer · 10s").status(status).body(self.timer).padding(2, 1),
        );
    }

    fn calendar(&self, frame: &mut Frame, area: app::Rect) {
        let today = Date::today();
        let calendar = Calendar::new(self.day)
            .mark(today.add_days(3), SAGE)
            .mark(today.add_days(10), BLUSH)
            .mark(today.add_days(-5), MUTED);
        let [left, right] = area.columns([Fixed(34), Fill(1)]);
        frame.render(left, Panel::new("Calendar").body(calendar).padding(2, 1));
        let note = format!(
            "{}  {}\n\n{} release\n{} review\n{} done",
            paint(MUTED, "chosen"),
            paint(BLUSH, &self.day.to_string()),
            paint(SAGE, "●"),
            paint(BLUSH, "●"),
            paint(MUTED, "●"),
        );
        frame.render(right, Panel::new("marked").body(note.as_str()));
    }

    fn files(&self, frame: &mut Frame, area: app::Rect) {
        let status = self
            .picked
            .as_deref()
            .map(|p| paint(SAGE, &format!("picked {p}")))
            .unwrap_or_default();
        frame.render(area, Panel::new("FilePicker").status(status).body(&self.files));
    }

    fn pages(&self, frame: &mut Frame, area: app::Rect) {
        let total = Pages::count(ITEMS, PER_PAGE);
        let shown: Vec<String> = Pages::items(self.page, PER_PAGE, ITEMS)
            .map(|i| format!("item {:02}", i + 1))
            .collect();
        let [list, dots] = area.rows([Fill(1), Fixed(1)]);
        frame.render(
            list,
            Panel::new("Pages")
                .count(format!("page {} of {total}", self.page + 1))
                .body(List::new(shown)),
        );
        let pages = Pages::new(self.page, total);
        let w = (total * 2).saturating_sub(1).min(dots.width);
        frame.render(app::Rect::new(dots.x + (dots.width - w) / 2, dots.y, w, 1), pages);
    }
}

impl Gallery {
    fn forms(&self, frame: &mut Frame, area: app::Rect) {
        let [left, right] = area.columns([Fill(3), Fill(2)]);
        let panel = Panel::new("Focus, Checkbox, Radio and Dropdown").focused(true);
        frame.render(left, &panel);
        let inside = app::Widget::inner(&panel, left);
        let label = |frame: &mut Frame, row: usize, text: &str| {
            frame.print(inside, row, &paint(MUTED, text));
        };
        let field = |row: usize, height: usize| {
            app::Rect::new(inside.x + 10, inside.y + row, inside.width.saturating_sub(10), height)
        };
        label(frame, 0, "name");
        frame.render(field(0, 1), &self.name);
        label(frame, 2, "ships");
        frame.render(
            field(2, 1),
            Checkbox::new("email me when it does", self.notify).focused(self.focus.is(Field::Notify)),
        );
        label(frame, 4, "digest");
        frame.render(
            field(4, 3),
            Radio::new(OFTEN)
                .selected(self.often)
                .focused(self.focus.is(Field::Often)),
        );
        label(frame, 8, "region");
        let name = self.name.value();
        let summary = format!(
            "{} {}
{} {}
{} {}
{} {}",
            paint(MUTED, "name  "),
            paint(BLUSH, if name.is_empty() { "my-app" } else { &name }),
            paint(MUTED, "email "),
            paint(BLUSH, if self.notify { "yes" } else { "no" }),
            paint(MUTED, "digest"),
            paint(BLUSH, OFTEN[self.often]),
            paint(MUTED, "region"),
            paint(BLUSH, self.region.value()),
        );
        frame.render(right, Panel::new("what the app sees").body(summary.as_str()));
        // render it last so its dropdown list draws over what's below
        frame.render(field(8, 1), &self.region);
    }

    fn menus(&self, frame: &mut Frame, area: app::Rect) {
        let panel = Panel::new("MenuBar, Menu and Palette");
        frame.render(area, &panel);
        let inside = app::Widget::inner(&panel, area);
        let how = if self.inline { "m" } else { "right-click" };
        let body = format!(
            "\n{}\n{}\n{}\n\n{} {}",
            paint(TEXT, "f10 or alt-f, e, v for the menu bar"),
            paint(TEXT, &format!("{how} for a menu where you are")),
            paint(TEXT, "ctrl-k or : for the palette, to find any of them by typing"),
            paint(MUTED, "last picked"),
            paint(BLUSH, if self.did.is_empty() { "nothing yet" } else { &self.did }),
        );
        let below = app::Rect::new(inside.x, inside.y + 1, inside.width, inside.height.saturating_sub(1));
        frame.render(below, body.as_str());
        frame.render(inside, &self.bar);
        if let Some(menu) = &self.context {
            frame.render(frame.area(), menu);
        }
        if let Some(palette) = &self.palette {
            frame.render(frame.area(), palette);
        }
    }

    /// Events for the forms tab. Returns whether the tab took Tab or Shift-Tab, which go to
    /// the gallery past the last field and before the first.
    fn forms_event(&mut self, event: &Event) -> bool {
        if self.region.is_open() {
            self.region.handle(event);
            return true;
        }
        let edge = match event {
            Event::Key(Key::Tab) => self.focus.is(Field::Region),
            Event::Key(Key::BackTab) => self.focus.is(Field::Name),
            _ => false,
        };
        if edge {
            return false;
        }
        if self.focus.handle(event) {
            self.sync_focus();
            return true;
        }
        match self.focus.current() {
            Field::Name => {
                self.name.handle(event);
            }
            Field::Notify => {
                Checkbox::handle(&mut self.notify, event);
            }
            Field::Often => {
                Radio::handle(&mut self.often, OFTEN.len(), event);
            }
            Field::Region => {
                self.region.handle(event);
            }
        }
        // a click on the dropdown is handled whichever control has focus
        if let Event::Mouse(Mouse {
            kind: MouseKind::Click, ..
        }) = event
        {
            if self.region.handle(event) || self.region.is_open() {
                self.focus.set(Field::Region);
                self.sync_focus();
            }
        }
        matches!(event, Event::Key(Key::Tab | Key::BackTab))
    }

    /// Events for the menus tab, while something there is open. Returns `None` when
    /// nothing's open and the event is the gallery's.
    fn menus_event(&mut self, event: &Event) -> Option<Flow> {
        if let Some(palette) = &mut self.palette {
            let choice = palette.handle(event);
            match choice {
                Some(Choice::Picked(i)) => {
                    self.palette = None;
                    let mut at = i;
                    for (menu, (_, items)) in MENUS.iter().enumerate() {
                        if at < items.len() {
                            return Some(self.did(menu, at));
                        }
                        at -= items.len();
                    }
                }
                Some(Choice::Dismissed) => self.palette = None,
                None => {}
            }
            return Some(Flow::Continue);
        }
        if let Some(menu) = &mut self.context {
            match menu.handle(event) {
                Some(Choice::Picked(i)) => {
                    self.context = None;
                    return Some(self.did(1, i + 2));
                }
                Some(Choice::Dismissed) => self.context = None,
                None => {}
            }
            return Some(Flow::Continue);
        }
        let was_open = self.bar.is_open();
        if let Some((menu, item)) = self.bar.handle(event) {
            return Some(self.did(menu, item));
        }
        if was_open || self.bar.is_open() {
            return Some(Flow::Continue);
        }
        let context = |x, y| Menu::new(["Cut", "Copy", "Paste"]).hint(1, "⌃C").at(x, y);
        match event {
            Event::Key(Key::Ctrl('k') | Key::Char(':')) => {
                self.palette = Some(Self::palette());
                Some(Flow::Continue)
            }
            Event::Mouse(Mouse {
                kind: MouseKind::RightClick,
                x,
                y,
                ..
            }) => {
                self.context = Some(context(*x, *y));
                Some(Flow::Continue)
            }
            Event::Key(Key::Char('m')) => {
                let (w, h) = app::size();
                self.context = Some(context(w / 2 - 6, h / 3));
                Some(Flow::Continue)
            }
            _ => None,
        }
    }
}

impl App for Gallery {
    fn view(&self, frame: &mut Frame) {
        let [tabs, main, footer] = frame.area().rows([Fixed(1), Fill(1), Fixed(1)]);
        frame.render(tabs, Tabs::new(TABS).selected(self.tab));
        match TABS[self.tab] {
            "tree" => self.tree(frame, main),
            "canvas" => self.canvas(frame, main),
            "clocks" => self.clocks(frame, main),
            "calendar" => self.calendar(frame, main),
            "files" => self.files(frame, main),
            "pages" => self.pages(frame, main),
            "forms" => self.forms(frame, main),
            _ => self.menus(frame, main),
        }
        frame.render(footer, hints(&self.keys()));
    }

    fn event(&mut self, event: &Event) -> Flow {
        match TABS[self.tab] {
            "forms" if self.forms_event(event) => return Flow::Continue,
            "menus" => {
                if let Some(flow) = self.menus_event(event) {
                    return flow;
                }
            }
            _ => {}
        }
        match event {
            Event::Key(Key::Tab) => {
                self.tab = (self.tab + 1) % TABS.len();
                return Flow::Continue;
            }
            Event::Key(Key::BackTab) => {
                self.tab = (self.tab + TABS.len() - 1) % TABS.len();
                return Flow::Continue;
            }
            Event::Key(Key::Char('q')) if !matches!(TABS[self.tab], "files" | "forms") => return Flow::Quit,
            _ => {}
        }
        match TABS[self.tab] {
            "tree" => {
                self.split.handle(event);
                match event {
                    Event::Key(Key::Char('[')) => self.split.nudge(-2),
                    Event::Key(Key::Char(']')) => self.split.nudge(2),
                    _ => {}
                }
                self.tree_state.handle(&self.tree, event);
            }
            "clocks" => match event {
                Event::Key(Key::Char(' ')) => self.watch.toggle(),
                Event::Key(Key::Char('t')) if self.timer.done() => {
                    self.timer.reset();
                    self.timer.start();
                }
                Event::Key(Key::Char('t')) => {
                    if self.timer.running() {
                        self.timer.stop()
                    } else {
                        self.timer.start()
                    }
                }
                Event::Key(Key::Char('r')) => {
                    self.watch.reset();
                    self.timer.reset();
                }
                _ => {}
            },
            "calendar" => {
                Calendar::handle(&mut self.day, event, Keymap::Vim);
            }
            "files" => {
                if let Some(path) = self.files.handle(event) {
                    self.picked = Some(path.display().to_string());
                }
            }
            "pages" => {
                let last = Pages::count(ITEMS, PER_PAGE) - 1;
                match event {
                    Event::Key(Key::Right | Key::Char('l')) => self.page = (self.page + 1).min(last),
                    Event::Key(Key::Left | Key::Char('h')) => self.page = self.page.saturating_sub(1),
                    _ => {}
                }
            }
            _ => {}
        }
        Flow::Continue
    }

    fn title(&self) -> Option<String> {
        Some(format!("tinsel widgets · {}", TABS[self.tab]))
    }

    fn mouse(&self) -> bool {
        true
    }
}

/// Rows the gallery takes below the prompt with `--inline`.
const INLINE_ROWS: usize = 16;

/// `tinsel widgets [TAB] [--inline]`: the gallery full screen, or below the prompt, on a
/// terminal; one frame of it in a pipe.
pub fn run(tab: Option<&str>, inline: bool) {
    let tab = match tab {
        None => 0,
        Some(name) => TABS
            .iter()
            .position(|t| t.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| {
                crate::usage_error(&format!(
                    "there's no widgets tab called {name}: try {}",
                    TABS.join(", ")
                ))
            }),
    };
    let rows = if inline { INLINE_ROWS } else { 24 };
    if !std::io::stdout().is_terminal() {
        println!(
            "{}",
            app::snapshot(&Gallery::new(tab, inline), tinsel::terminal_width(), rows)
        );
        return;
    }
    let gallery = Gallery::new(tab, inline);
    let ran = if inline {
        app::run_inline(gallery, INLINE_ROWS)
    } else {
        app::run(gallery)
    };
    if let Err(e) = ran {
        tinsel::error(&e.to_string());
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(gallery: &mut Gallery, keys: &[Key]) {
        for key in keys {
            gallery.event(&Event::Key(*key));
            app::snapshot(&*gallery, 80, 24);
        }
    }

    #[test]
    fn the_menus_tab_does_what_its_menus_and_palette_say() {
        let menus = TABS.iter().position(|t| *t == "menus").unwrap();
        let mut gallery = Gallery::new(menus, false);
        press(&mut gallery, &[Key::F(10), Key::Down, Key::Enter]);
        assert_eq!(gallery.did, "File › Open…");
        press(&mut gallery, &[Key::Ctrl('k')]);
        press(&mut gallery, &"paste".chars().map(Key::Char).collect::<Vec<_>>());
        press(&mut gallery, &[Key::Enter]);
        assert_eq!(gallery.did, "Edit › Paste");
        assert!(gallery.palette.is_none());
        press(&mut gallery, &[Key::Char('m'), Key::Down, Key::Enter]);
        assert_eq!(gallery.did, "Edit › Copy");
        // q only quits when nothing is open
        press(&mut gallery, &[Key::Char(':')]);
        assert!(matches!(gallery.event(&Event::Key(Key::Char('q'))), Flow::Continue));
    }

    #[test]
    fn tab_goes_through_the_form_then_on_to_the_next_tab() {
        let forms = TABS.iter().position(|t| *t == "forms").unwrap();
        let mut gallery = Gallery::new(forms, false);
        press(
            &mut gallery,
            &[Key::Char('a'), Key::Tab, Key::Char(' '), Key::Tab, Key::Down, Key::Tab],
        );
        assert_eq!(gallery.name.value(), "a");
        assert!(!gallery.notify);
        assert_eq!(gallery.often, 2);
        press(&mut gallery, &[Key::Enter, Key::Down, Key::Enter]);
        assert_eq!(gallery.region.value(), "us-east-1");
        press(&mut gallery, &[Key::Tab]);
        assert_eq!(TABS[gallery.tab], "menus");
    }
}
