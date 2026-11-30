//! `tinsel widgets`: a full-screen gallery of the app widgets, each one live to try.

use std::io::IsTerminal;
use std::time::Duration;

use tinsel::Tree;
use tinsel::app::{
    self, App, Calendar, Canvas, Event, FilePicker, Flow, Frame, Key, Keymap, List, Pages, Panel, Size::*, Split,
    Stopwatch, Tabs, Timer, TreeState, TreeView, hints,
};
use tinsel::palette::{BLUSH, LINE, MUTED, ROSE, SAGE, TEXT};
use tinsel::prompt::Date;
use tinsel::{Rgb, paint};

const TABS: [&str; 6] = ["tree", "canvas", "clocks", "calendar", "files", "pages"];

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
            inline,
        }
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
            _ => vec![("←→", "page")],
        };
        keys.push(("tab", "next"));
        if TABS[self.tab] != "files" {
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
            _ => self.pages(frame, main),
        }
        frame.render(footer, hints(&self.keys()));
    }

    fn event(&mut self, event: &Event) -> Flow {
        match event {
            Event::Key(Key::Tab) => {
                self.tab = (self.tab + 1) % TABS.len();
                return Flow::Continue;
            }
            Event::Key(Key::BackTab) => {
                self.tab = (self.tab + TABS.len() - 1) % TABS.len();
                return Flow::Continue;
            }
            Event::Key(Key::Char('q')) if TABS[self.tab] != "files" => return Flow::Quit,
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
