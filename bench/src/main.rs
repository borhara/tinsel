//! tinsel against other crates. Full screens against ratatui and cursive, frame for frame:
//! lay out the same screen, draw it into each crate's buffer, and turn it into the bytes a
//! terminal is sent. Tables against comfy-table and tabled, and progress bars against
//! indicatif. Run with `cargo run --release` from this directory, or
//! `cargo run --release -- [workload] [crate]` for less.

use std::hint::black_box;
use std::time::{Duration, Instant};

mod cursive_side;
mod others;

const W: u16 = 200;
const H: u16 = 50;
const ITEMS: usize = 48;
const ROWS: usize = 40;

fn item(i: usize) -> String {
    format!("service-{i:02} · eu-west-{}", i % 3 + 1)
}

fn row(i: usize) -> [String; 4] {
    [
        format!("job-{i:03}"),
        ["running", "queued", "failed", "done"][i % 4].to_string(),
        format!("{}.{}s", i * 7 % 60, i % 10),
        format!("worker-{}", i % 8),
    ]
}

/// Words for the text screen, each in a colour of its own.
const WORDS: [(&str, (u8, u8, u8)); 6] = [
    ("GET ", (120, 200, 255)),
    ("/api/v1/things ", (255, 255, 255)),
    ("200 ", (130, 230, 130)),
    ("12ms ", (180, 180, 180)),
    ("cache=hit ", (255, 190, 90)),
    ("user=4021 ", (220, 140, 255)),
];

/// What one frame shows: which list item is picked, and how far the text has scrolled.
#[derive(Clone, Copy)]
struct Scene {
    selected: usize,
    scroll: usize,
}

trait Contender {
    fn name(&self) -> &'static str;
    /// Draw a dashboard and return how many bytes the terminal would be sent.
    fn dashboard(&mut self, scene: Scene, fresh: bool) -> usize;
    /// Draw a screen full of coloured text.
    fn text(&mut self, scene: Scene) -> usize;
}

mod tinsel_side {
    use super::*;
    use tinsel::Rgb;
    use tinsel::app::{Frame, Grid, List, Panel, Size::*, Tabs, hints};
    use tinsel::style::paint;

    pub struct Tinsel {
        shown: Option<Frame>,
        spare: Option<Frame>,
        items: Vec<String>,
        rows: Vec<[String; 4]>,
    }

    impl Tinsel {
        pub fn new() -> Self {
            tinsel::set_color_mode(tinsel::ColorMode::TrueColor);
            Tinsel {
                shown: None,
                spare: None,
                items: (0..ITEMS).map(item).collect(),
                rows: (0..ROWS).map(row).collect(),
            }
        }

        fn frame(&mut self, fresh: bool, view: impl FnOnce(&mut Frame)) -> usize {
            if fresh {
                self.shown = None;
            }
            let mut frame = match self.spare.take() {
                Some(old) => old.bench_renew(W as usize, H as usize),
                None => Frame::new(W as usize, H as usize),
            };
            view(&mut frame);
            let out = frame.bench_diff(self.shown.as_ref());
            self.spare = self.shown.replace(frame);
            black_box(out).len()
        }
    }

    impl Contender for Tinsel {
        fn name(&self) -> &'static str {
            "tinsel"
        }

        fn dashboard(&mut self, scene: Scene, fresh: bool) -> usize {
            let (items, rows) = (std::mem::take(&mut self.items), std::mem::take(&mut self.rows));
            let n = self.frame(fresh, |frame| {
                let [tabs, main, footer] = frame.area().rows([Fixed(1), Fill(1), Fixed(1)]);
                frame.render(tabs, Tabs::new(["services", "jobs", "logs"]).selected(0));
                let [left, right] = main.columns([Fill(1), Fill(2)]);
                let list = List::new(items.iter().map(String::as_str)).selected(scene.selected);
                frame.render(left, Panel::new("services").body(list));
                let grid = rows.iter().fold(Grid::new(["job", "state", "took", "worker"]), |g, r| {
                    g.row(r.iter().map(String::as_str))
                });
                frame.render(right, Panel::new("jobs").body(grid));
                frame.render(footer, hints(&[("q", "quit"), ("↑↓", "move"), ("tab", "switch")]));
            });
            (self.items, self.rows) = (items, rows);
            n
        }

        fn text(&mut self, scene: Scene) -> usize {
            self.frame(false, |frame| {
                let area = frame.area();
                let mut line = String::new();
                for y in 0..area.height {
                    line.clear();
                    let (mut i, mut width) = (y + scene.scroll, 0);
                    while width < area.width {
                        let (word, (r, g, b)) = WORDS[i % WORDS.len()];
                        line.push_str(&paint(Rgb(r, g, b), word));
                        width += word.len();
                        i += 1;
                    }
                    frame.print(area, y, &line);
                }
            })
        }
    }
}

mod ratatui_side {
    use super::*;
    use ratatui::backend::CrosstermBackend;
    use ratatui::layout::{Constraint::*, Layout, Rect};
    use ratatui::style::{Color, Modifier, Style};
    use ratatui::text::{Line, Span};
    use ratatui::widgets::{Block, BorderType, List, ListState, Paragraph, Row, Table, Tabs};
    use ratatui::{Terminal, TerminalOptions, Viewport};

    pub struct Ratatui {
        terminal: Terminal<CrosstermBackend<Vec<u8>>>,
        items: Vec<String>,
        rows: Vec<[String; 4]>,
    }

    impl Ratatui {
        pub fn new() -> Self {
            let backend = CrosstermBackend::new(Vec::with_capacity(1 << 16));
            let viewport = Viewport::Fixed(Rect::new(0, 0, W, H));
            let terminal = Terminal::with_options(backend, TerminalOptions { viewport }).unwrap();
            Ratatui {
                terminal,
                items: (0..ITEMS).map(item).collect(),
                rows: (0..ROWS).map(row).collect(),
            }
        }

        fn sent(&mut self) -> usize {
            let out = self.terminal.backend_mut().writer_mut();
            let n = black_box(&*out).len();
            out.clear();
            n
        }
    }

    impl Contender for Ratatui {
        fn name(&self) -> &'static str {
            "ratatui"
        }

        fn dashboard(&mut self, scene: Scene, fresh: bool) -> usize {
            if fresh {
                // what Terminal::clear does, without asking a terminal where its cursor is
                ratatui::backend::Backend::clear(self.terminal.backend_mut()).unwrap();
                self.terminal.swap_buffers();
                self.terminal.swap_buffers();
            }
            let (items, rows) = (&self.items, &self.rows);
            self.terminal
                .draw(|f| {
                    let [tabs, main, footer] = Layout::vertical([Length(1), Fill(1), Length(1)]).areas(f.area());
                    f.render_widget(Tabs::new(["services", "jobs", "logs"]).select(0), tabs);
                    let [left, right] = Layout::horizontal([Fill(1), Fill(2)]).areas(main);
                    let panel = |title| Block::bordered().border_type(BorderType::Rounded).title(title);
                    let list = List::new(items.iter().map(String::as_str))
                        .block(panel("services"))
                        .highlight_symbol("› ")
                        .highlight_style(Style::new().fg(Color::Rgb(255, 120, 180)).add_modifier(Modifier::BOLD));
                    let mut state = ListState::default().with_selected(Some(scene.selected));
                    f.render_stateful_widget(list, left, &mut state);
                    let table = Table::new(
                        rows.iter().map(|r| Row::new(r.iter().map(String::as_str))),
                        [Length(8), Length(8), Length(6), Fill(1)],
                    )
                    .header(
                        Row::new(["job", "state", "took", "worker"]).style(Style::new().add_modifier(Modifier::BOLD)),
                    )
                    .block(panel("jobs"));
                    f.render_widget(table, right);
                    let key = Style::new().fg(Color::Rgb(255, 170, 200));
                    let what = Style::new().fg(Color::Rgb(140, 140, 150));
                    let hints = Line::from(vec![
                        Span::styled("q", key),
                        Span::styled(" quit · ", what),
                        Span::styled("↑↓", key),
                        Span::styled(" move · ", what),
                        Span::styled("tab", key),
                        Span::styled(" switch", what),
                    ]);
                    f.render_widget(Paragraph::new(hints), footer);
                })
                .unwrap();
            self.sent()
        }

        fn text(&mut self, scene: Scene) -> usize {
            self.terminal
                .draw(|f| {
                    let area = f.area();
                    let lines: Vec<Line> = (0..area.height as usize)
                        .map(|y| {
                            let mut spans = Vec::new();
                            let (mut i, mut width) = (y + scene.scroll, 0);
                            while width < area.width as usize {
                                let (word, (r, g, b)) = WORDS[i % WORDS.len()];
                                spans.push(Span::styled(word, Style::new().fg(Color::Rgb(r, g, b))));
                                width += word.len();
                                i += 1;
                            }
                            Line::from(spans)
                        })
                        .collect();
                    f.render_widget(Paragraph::new(lines), area);
                })
                .unwrap();
            self.sent()
        }
    }
}

/// The median time per frame over several batches, and the bytes a frame sent.
fn time(mut frame: impl FnMut(usize) -> usize) -> (Duration, usize) {
    let mut bytes = 0;
    // warm up, and size batches to about 20ms each
    let start = Instant::now();
    let mut n = 0;
    while start.elapsed() < Duration::from_millis(200) {
        bytes = frame(n);
        n += 1;
    }
    let batch = (n / 10).max(1);
    let mut samples: Vec<Duration> = (0..25)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..batch {
                bytes = frame(n);
                n += 1;
            }
            start.elapsed() / batch as u32
        })
        .collect();
    samples.sort();
    (samples[samples.len() / 2], bytes)
}

/// Print each crate's time and size, against the fastest.
fn report(results: Vec<(&str, Duration, usize)>, unit: &str) {
    let Some(best) = results.iter().map(|r| r.1).min() else {
        return;
    };
    for (who, t, bytes) in results {
        let ratio = t.as_secs_f64() / best.as_secs_f64();
        let size = if unit.is_empty() {
            String::new()
        } else {
            format!("{bytes:>7} {unit}")
        };
        let (n, per) = match t.as_secs_f64() {
            s if s >= 1e-3 => (s * 1e3, "ms"),
            s => (s * 1e6, "µs"),
        };
        println!("  {who:<14} {n:>9.1} {per}  {size:<13}  {ratio:>5.2}×");
    }
    println!();
}

fn main() {
    // `cargo run --release -- [workload] [crate]`: either narrows down what's timed
    let filter = std::env::args().nth(1);
    let only = std::env::args().nth(2);
    let wants = |name: &str| filter.as_ref().is_none_or(|f| name.contains(f.as_str()));
    let mut contenders: Vec<Box<dyn Contender>> = vec![
        Box::new(tinsel_side::Tinsel::new()),
        Box::new(ratatui_side::Ratatui::new()),
        Box::new(cursive_side::Cursive::new()),
    ];
    contenders.retain(|c| only.as_ref().is_none_or(|o| c.name() == o));
    type Workload = (&'static str, fn(&mut dyn Contender, usize) -> usize);
    let workloads: [Workload; 4] = [
        ("first frame (dashboard, nothing on screen)", |c, n| {
            c.dashboard(
                Scene {
                    selected: n % ITEMS,
                    scroll: 0,
                },
                true,
            )
        }),
        ("dashboard, selection moves", |c, n| {
            c.dashboard(
                Scene {
                    selected: n % ITEMS,
                    scroll: 0,
                },
                false,
            )
        }),
        ("dashboard, nothing changes", |c, _| {
            c.dashboard(Scene { selected: 3, scroll: 0 }, false)
        }),
        ("full screen of coloured text, scrolling", |c, n| {
            c.text(Scene { selected: 0, scroll: n })
        }),
    ];
    println!("{W}×{H} cells, median per frame\n");
    for (name, work) in workloads {
        if !wants(name) {
            continue;
        }
        println!("{name}");
        let mut results = Vec::new();
        for c in &mut contenders {
            let (t, bytes) = time(|n| work(&mut **c, n));
            results.push((c.name(), t, bytes));
        }
        report(results, "bytes");
    }
    if wants("table") {
        others::tables(only.as_deref());
    }
    if wants("progress") {
        others::progress(only.as_deref());
    }
}
