# Full-screen apps

Dashboards, pickers, little toys. Write a struct, draw it in `view`, change it in
`event`; `app::run` takes over the screen and gives it back afterwards, even on a panic.
These docs are one.

```rust
use tinsel::app::{self, App, Frame, Panel, Plot, Stat, Size::*};

struct Dash { latency: Vec<f64> }

impl App for Dash {
    fn view(&self, frame: &mut Frame) {
        let [stat, chart] = frame.area().columns_gap(1, [Fixed(20), Fill(1)]);
        frame.render(stat, Panel::new("p95").body(Stat::new("latency", "84ms")));
        frame.render(chart, Panel::new("latency").body(Plot::new(&self.latency)).focused(true));
    }
}

app::run(Dash { latency: vec![84.0, 90.0, 120.0, 340.0, 95.0] })?;   // q or Esc quits
```

## What goes in a panel

Anything tinsel draws (tables, trees, cards, any `Block`) goes straight into a panel, next
to `List`, `Tabs`, `Plot`, `Stat`, `big` text, `hints` and twinkling `Sparkles`. `Grid`
is a table with a cursor, for lists you move through. Panels shimmer when focused, and
lists scroll themselves.

## Keys

`event` gets each key as an `Event::Key`. Plain keys match as themselves, `Key::Up` or
`Key::Char('q')`. For a shortcut, match on which key and what was held with it, rather
than on the variant it comes as:

```rust
use tinsel::app::{Event, Flow, Key, Mods};

fn event(&mut self, event: &Event) -> Flow {
    if let Event::Key(key) = event {
        match (key.unmodified(), key.mods()) {
            (Key::Char('q'), Mods::NONE) => return Flow::Quit,
            (Key::Left, m) if m == Mods::CTRL => self.back_a_word(),
            (Key::Tab, m) if m == Mods::SHIFT => self.focus.prev(),
            _ => {}
        }
    }
    Flow::Continue
}
```

## Forms and menus

`Focus` keeps track of which part has the keys, moved along with Tab. `TextInput`,
`Checkbox`, `Radio` and `Dropdown` make a form of them. A `MenuBar` along the top, a
`Menu` where someone right-clicks, and a `Palette` that finds any command by typing a few
letters of it: each returns a `Choice`, `Picked(index)` or `Dismissed`. Try them in
`tinsel widgets forms` and `tinsel widgets menus`.

## Widgets of your own

Implement `Widget` (one `render` method) and yours goes anywhere a built-in one can, a
panel included. Draw with a `Pen`, as tinsel's own widgets do: `print_in` for text in one
style, `print_spans` for a line in several, `put` for a cell at a time.

```rust
use tinsel::app::{Frame, Pen, Rect, Spans, Widget};
use tinsel::palette::{MUTED, SAGE};

struct Health { name: &'static str, ms: u32 }

impl Widget for Health {
    fn render(&self, area: Rect, frame: &mut Frame) {
        let line = Spans::new()
            .paint(SAGE, "● ")
            .push(Pen::fg(SAGE).bold(), self.name)
            .paint(MUTED, format!("  {} ms", self.ms));
        frame.print_spans(area, 0, &line);
    }
}
```

## Drawing only when needed

A frame is drawn when something changes, or when it asks: `frame.animate()` for every
frame while something moves, `redraw_in` and `redraw_at` for one later. A still app costs
nothing.

## Testing and screenshots

`app::snapshot(&app, 80, 24)` draws a frame without a terminal, for tests, and
`Frame::html()` turns one into a web page that looks just like it, in any font: lines and
blocks are drawn, so they join, and symbols a font lacks keep to their cells.

Whole programs fit too: tvim is a vim-like text editor built on tinsel's full-screen apps.
