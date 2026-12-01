//! cursive, through a backend that writes what its crossterm backend would send into a buffer
//! instead of a terminal, so it's timed on the same footing as the others. (Its own puppet
//! backend copies the whole screen every frame, which would be unfair to it.)

use std::cell::{Cell, RefCell};
use std::io::Write;
use std::rc::Rc;

use cursive::backend::Backend;
use cursive::event::Event;
use cursive::style::{BaseColor, Color, ColorPair, Effect};
use cursive::utils::markup::StyledString;
use cursive::view::{Nameable, Resizable};
use cursive::views::{LinearLayout, Panel, SelectView, TextView};
use cursive::{CursiveRunner, Vec2};

use super::*;

/// The escape codes crossterm writes for each call, as cursive's crossterm backend makes them.
struct Bytes {
    out: Rc<RefCell<Vec<u8>>>,
    current: Cell<ColorPair>,
}

fn color(c: Color, layer: u8) -> String {
    let base = |b: BaseColor| b as u8;
    match c {
        Color::TerminalDefault => format!("{}", layer + 1),
        Color::Dark(b) => format!("{}", layer - 8 + base(b)),
        Color::Light(b) => format!("{}", layer + 52 + base(b)),
        Color::Rgb(r, g, b) => format!("{layer};2;{r};{g};{b}"),
        Color::RgbLowRes(r, g, b) => format!("{layer};5;{}", 16 + 36 * r + 6 * g + b),
    }
}

impl Bytes {
    fn apply(&self, colors: ColorPair) {
        let mut out = self.out.borrow_mut();
        let _ = write!(out, "\x1b[{}m\x1b[{}m", color(colors.front, 38), color(colors.back, 48));
    }

    fn attr(&self, code: u8) {
        let _ = write!(self.out.borrow_mut(), "\x1b[{code}m");
    }
}

impl Backend for Bytes {
    fn poll_event(&mut self) -> Option<Event> {
        None
    }

    fn set_title(&mut self, _: String) {}

    fn refresh(&mut self) {}

    fn has_colors(&self) -> bool {
        true
    }

    fn screen_size(&self) -> Vec2 {
        Vec2::new(W as usize, H as usize)
    }

    fn move_to(&self, pos: Vec2) {
        let _ = write!(self.out.borrow_mut(), "\x1b[{};{}H", pos.y + 1, pos.x + 1);
    }

    fn print(&self, text: &str) {
        self.out.borrow_mut().extend_from_slice(text.as_bytes());
    }

    fn clear(&self, color: Color) {
        self.apply(ColorPair {
            front: color,
            back: color,
        });
        self.out.borrow_mut().extend_from_slice(b"\x1b[2J");
    }

    fn set_color(&self, colors: ColorPair) -> ColorPair {
        let current = self.current.get();
        if current != colors {
            self.apply(colors);
            self.current.set(colors);
        }
        current
    }

    fn set_effect(&self, effect: Effect) {
        match effect {
            Effect::Reverse => self.attr(7),
            Effect::Dim => self.attr(2),
            Effect::Bold => self.attr(1),
            Effect::Italic => self.attr(3),
            Effect::Underline => self.attr(4),
            _ => {}
        }
    }

    fn unset_effect(&self, effect: Effect) {
        match effect {
            Effect::Reverse => self.attr(27),
            Effect::Dim | Effect::Bold => self.attr(22),
            Effect::Italic => self.attr(23),
            Effect::Underline => self.attr(24),
            _ => {}
        }
    }

    fn is_persistent(&self) -> bool {
        true
    }
}

pub struct Cursive {
    dashboard: CursiveRunner<cursive::Cursive>,
    text: CursiveRunner<cursive::Cursive>,
    out: Rc<RefCell<Vec<u8>>>,
}

fn runner(out: &Rc<RefCell<Vec<u8>>>, siv: cursive::Cursive) -> CursiveRunner<cursive::Cursive> {
    let backend = Bytes {
        out: out.clone(),
        current: Cell::new(ColorPair::terminal_default()),
    };
    siv.into_runner(Box::new(backend))
}

/// The dashboard as a cursive app, its views built and nothing yet drawn.
fn dashboard(out: &Rc<RefCell<Vec<u8>>>) -> CursiveRunner<cursive::Cursive> {
    let mut siv = cursive::Cursive::new();
    let row_text = |r: [String; 4]| format!("{:<8} {:<8} {:<6} {}\n", r[0], r[1], r[2], r[3]);
    let mut table = StyledString::styled(
        row_text(["job", "state", "took", "worker"].map(String::from)),
        Effect::Bold,
    );
    for r in (0..ROWS).map(row) {
        table.append_plain(row_text(r));
    }
    let key = |s: &str| StyledString::styled(s, Color::Rgb(255, 170, 200));
    let what = |s: &str| StyledString::styled(s, Color::Rgb(140, 140, 150));
    let mut hints = key("q");
    for part in [
        what(" quit · "),
        key("↑↓"),
        what(" move · "),
        key("tab"),
        what(" switch"),
    ] {
        hints.append(part);
    }
    let list = SelectView::<String>::new()
        .with_all_str((0..ITEMS).map(item))
        .with_name("list");
    let layout = LinearLayout::vertical()
        .child(TextView::new(StyledString::styled(" services ", Effect::Reverse)))
        .child(
            LinearLayout::horizontal()
                .child(Panel::new(list).title("services").full_screen())
                .child(Panel::new(TextView::new(table)).title("jobs").full_screen()),
        )
        .child(TextView::new(hints));
    siv.add_fullscreen_layer(layout.full_screen());
    runner(out, siv)
}

impl Cursive {
    pub fn new() -> Self {
        let out = Rc::new(RefCell::new(Vec::with_capacity(1 << 16)));
        let dashboard = dashboard(&out);
        let mut siv = cursive::Cursive::new();
        siv.add_fullscreen_layer(TextView::new("").no_wrap().with_name("text").full_screen());
        let text = runner(&out, siv);
        Cursive { dashboard, text, out }
    }

    fn sent(&mut self) -> usize {
        let mut out = self.out.borrow_mut();
        let n = black_box(&*out).len();
        out.clear();
        n
    }
}

impl Contender for Cursive {
    fn name(&self) -> &'static str {
        "cursive"
    }

    fn dashboard(&mut self, scene: Scene, fresh: bool) -> usize {
        // cursive keeps its views and what it last sent, and has no way to send it all again,
        // so a first frame is a new app: views built, then drawn, as the others build theirs
        if fresh {
            self.dashboard = dashboard(&self.out);
        }
        self.dashboard.call_on_name("list", |v: &mut SelectView<String>| {
            v.set_selection(scene.selected);
        });
        self.dashboard.refresh();
        self.sent()
    }

    fn text(&mut self, scene: Scene) -> usize {
        let mut content = StyledString::new();
        for y in 0..H as usize {
            let (mut i, mut width) = (y + scene.scroll, 0);
            while width < W as usize {
                let (word, (r, g, b)) = WORDS[i % WORDS.len()];
                content.append_styled(word, Color::Rgb(r, g, b));
                width += word.len();
                i += 1;
            }
            content.append_plain("\n");
        }
        self.text
            .call_on_name("text", |v: &mut TextView| v.set_content(content));
        self.text.refresh();
        self.sent()
    }
}
