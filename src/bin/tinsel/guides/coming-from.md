# Coming from other crates

tinsel does what several crates do between them, with nothing to download. Here's what
the usual ones become; most of a move is renaming.

## From ratatui

An app is a struct with a `view`, rather than a loop you write around `terminal.draw`.
Keys come to `event`, drawing only happens when something changed, and `app::run` puts
the terminal back on the way out, panics included.

```rust
use tinsel::app::{self, App, Event, Flow, Frame, Key, List, Panel, Size::*, navigate, Keymap};

struct Services { items: Vec<String>, at: usize }

impl App for Services {
    fn view(&self, frame: &mut Frame) {
        let [main, footer] = frame.area().rows([Fill(1), Fixed(1)]);     // Layout::vertical
        let list = List::new(self.items.iter().map(String::as_str)).selected(self.at);
        frame.render(main, Panel::new("services").body(list));         // Block::bordered().title()
        frame.print(footer, 0, "q to quit");                            // Paragraph
    }

    fn event(&mut self, event: &Event) -> Flow {
        navigate(&mut self.at, self.items.len(), event, Keymap::Vim);   // ListState
        if *event == Event::Key(Key::Char('q')) { Flow::Quit } else { Flow::Continue }
    }
}
```

| ratatui | tinsel |
|---|---|
| `Layout::vertical([Length(1), Fill(1)])` | `area.rows([Fixed(1), Fill(1)])` |
| `Block::bordered().title(t)` | `Panel::new(t).body(widget)` |
| `List` and `ListState` | `List::new(items).selected(i)` and `navigate` |
| `Table` and `TableState` | `Grid` and `GridState` |
| `Span::styled` and `Line::from` | `Spans::new().paint(rgb, text)` |
| `impl Widget` and `buf.set_string` | `impl Widget` and `frame.print_in(area, row, text, pen)` |
| `crossterm::event::read` | `App::event` |
| `TestBackend` | `app::snapshot(&app, 80, 24)` |

## From indicatif

```rust
use tinsel::ProgressIterator;

let bar = tinsel::Progress::new("uploading", 1024);   // ProgressBar::new(1024)
bar.inc(64);
bar.finish();

for file in files.iter().progress("checking") {}      // .progress() on any iterator
tinsel::spin("thinking", || work());                  // a spinner round one task
```

For several things at once (`MultiProgress`), a `Live` list gives each one a step, with
its own progress and log lines under it.

## From inquire or dialoguer

| inquire / dialoguer | tinsel |
|---|---|
| `Text` / `Input` | `prompt::input("name", Some("my-app"))` |
| `Confirm` | `prompt::confirm("deploy?", true)` |
| `Password` | `prompt::password("token")` |
| `Select` | `prompt::select("region", &["eu", "us"])` |
| `MultiSelect` | `prompt::multiselect("features", &opts, &[])` |
| `CustomType` | `prompt::number("replicas", Some(3))` |

Every question returns a `prompt::Result`, whose error tells Ctrl-C apart from having no
terminal, and reads a line from stdin in a pipe, so scripts can answer.

## From clap

The builder, much shorter: a flag is written as its help shows it.

```rust
let cli = tinsel::Cli::new("deploy", "ship an app")       // Command::new
    .flag("-r, --region <NAME>", "where to deploy")       // Arg::new("region").short('r')…
    .arg("<APP>", "what to ship")
    .command(tinsel::Cli::new("status", "what's running"));
let args = cli.parse();                                   // get_matches()
let region = args.value("region");                        // get_one::<String>("region")
let replicas: u32 = args.value_as("replicas").unwrap_or(1);
```

`cli.completions(shell)` stands in for clap_complete. There's no derive, and no rules
between flags; for those, clap is still the one.

## From comfy-table or tabled

```rust
tinsel::Table::new(["name", "state"])     // set_header
    .row(["api", "running"])              // add_row
    .print();
```
