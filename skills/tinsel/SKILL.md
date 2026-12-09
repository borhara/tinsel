---
name: tinsel
description: Write Rust terminal output with tinsel, the zero-dependency crate for live step lists, spinners, progress bars, tables, trees, charts, cards, error reports, questions and forms, command lines with --help and tab completion, full-screen apps, JSON and quiet output, and testing what a CLI prints. Use it whenever a Rust project depends on tinsel or someone mentions it, when a Rust CLI should look polished (spinners, progress, coloured tables, prompts, a dashboard) and the crate isn't decided yet, and when moving a CLI from indicatif, dialoguer, inquire, comfy-table, tabled, clap or ratatui to tinsel. tinsel's names are its own, so check them here rather than guessing from other crates.
---

# tinsel

tinsel draws a Rust CLI's output: live step lists, spinners and progress, messages and error
reports, tables, trees and charts, questions, the command line and its help, and full-screen
apps. It's one crate with no dependencies and one look: pink accents, quiet greys, eased
animation, and a twinkle when something finishes. When its output isn't a terminal it drops
colour and animation and prints plain lines like `[ok] Build (1.2s)`, so CI logs stay readable.

It needs Rust 1.85 or later. It follows semver from 1.0: a name that changes keeps working,
marked deprecated, until 2.0.

## Getting the names right

tinsel's names often differ from the crates it stands in for, so code written from indicatif
or ratatui habits usually won't compile. Look things up in this order:

1. **The patterns below.** Every one of them is compiled by tinsel's own tests.
2. **The API reference in `references/`.** Every public item's signature and doc comment, as
   `tinsel docs reference` shows them, one file per page. Each starts with a list of what's on
   it. Read the page you need, not all of them:
   - `references/live-work.md`: `Live` and `Step`, commands as steps, `Region`, `Progress`
     and `ProgressIterator`, `spin`, `Card`, `Spinner`, bars, `timings`
   - `references/messages.md`: `success` and the other one-liners, `Tone`, `callout`, `Report`
   - `references/tables-trees-and-charts.md`: `Table`, `Tree`, `pairs`, `columns`, `badge`,
     `link`, `sparkline`, `bars`, `meter`, `histogram`, `heatmap`
   - `references/text-code-and-json.md`: `Block`, `Code`, `diff`, `json`, `markdown`, `Help`
   - `references/command-lines.md`: `Cli`, `Args`, `CliError`, `Shell`
   - `references/settings.md`: `set_output`, `set_target`, colour, theme, accent, glyphs,
     fps, Ctrl-C, `capture`, `doctor`, `install_panic_hook`
   - `references/prompt.md`: every question in `tinsel::prompt`, `Form`, `script`
   - `references/app.md`: `tinsel::app`, with `App`, `Frame`, `Rect`, every widget, keys and
     the mouse, `Job` and `Waker`. It's long: search it for the item you want.
   - `references/anim.md`, `clipboard.md`, `format.md`, `highlight.md`, `image.md`,
     `keys.md`, `markdown.md`, `style.md`, `style-palette.md`, `text.md`, `web.md`: the
     modules of the same names
3. **The guides**, for how the pieces are meant to be used. They're plain text to curl:
   `curl -s https://tinsel.shiv.mov/<guide>`, where the guide is one of `quickstart`, `live`,
   `spinners`, `messages`, `data`, `questions`, `cli`, `apps`, `web`, `pictures`, `testing`,
   `settings`, `coming-from` and `changelog`. Strip the colour with
   `sed -r 's/\x1b\[[0-9;]*[a-zA-Z]//g'`. docs.rs/tinsel has the same API reference.

The reference matches the tinsel this skill came with. If the project's `Cargo.lock` has an
older tinsel, an item may not exist yet there: the changelog says when each arrived. The
reference leaves deprecated names out. If code uses one, the compiler's warning names the one
to use instead.

## Adding it

```bash
cargo add tinsel
```

Everything but `decode` and `web` is on by default. Messages, tables, trees, charts, spinners,
progress bars, markdown and JSON are always there; turning the rest off builds in less than
half the time.

| feature | brings | default |
|---|---|---|
| `live` | `Live` step lists, and the step times, notifications and focus watching they use | on |
| `prompt` | the questions and forms in `tinsel::prompt` | on |
| `cli` | `Cli`, `Help` and tab completion | on |
| `app` | full-screen and inline apps in `tinsel::app`, and `tinsel::anim` | on |
| `image` | pictures in kitty, Ghostty, Konsole, iTerm2 and WezTerm | on |
| `decode` | JPEG and GIF as well as PNG, for kitty | off |
| `web` | full-screen apps on a web page, built for wasm | off |

```bash
cargo add tinsel --no-default-features                # a progress bar and a table
cargo add tinsel --no-default-features -F cli,prompt  # a command line that asks
```

If `tinsel::Live` or `tinsel::prompt` can't be found, the project has probably turned default
features off.

## Which piece

| For | Use |
|---|---|
| one task with a spinner, then how it went | `spin` or `try_spin`, then `success` |
| work in stages, with timings | `Live` and its `Step`s, ending with `finish_with_card` |
| stages on several threads, or with sub-steps | `Step`s are `Clone` and `Send`; `step.step("…")` |
| commands run as stages | `step.run(cmd)`, or `step.command(cmd).timeout(…).retries(n).run()` |
| a loop with a progress bar | `.progress("…")` from `ProgressIterator` |
| a progress bar with a total, or bytes | `Progress::new(label, total)`, `.bytes()` |
| any block redrawn in place, like a status table | `Region::new(view).keep()` |
| one-line messages | `success`, `info`, `warn`, `error`, `hint`; `title`, `rule`, `counter` |
| an error with its causes, a hint, the code at fault | `Report::from_error(…).hint(…).eprint()`, `Code` |
| rows and columns | `Table`, with `badge` for statuses |
| nested things, keys and values, `ls`-style lists | `Tree`, `pairs`, `columns` |
| charts in text | `sparkline`, `bars`, `meter`, `histogram`, `heatmap` |
| a summing-up box at the end | `Card::success("…").kv(…)` |
| questions | `prompt::confirm`, `input`, `password`, `number`, `select`, `multiselect`, `date`, `editor`, `toggle`, `slider`, `rank`; their builders; `Form` |
| flags, arguments, subcommands, `--help`, completions | `Cli`, read into `Args`; `Help` for help by hand |
| a dashboard, a picker, any full-screen tool | `app::run` with `impl App`; `app::run_inline` for a few rows under the prompt |
| `--json` or `--quiet` | `set_output(Output::Json)` or `Output::Quiet` |
| stdout carrying data | `set_target(Target::Stderr)` |
| Markdown or JSON shown nicely | `tinsel::markdown(text).page()`, `tinsel::json(body)?` |

`use tinsel::prelude::*;` brings in what most CLIs use: `Live`, `Step`, `Card`, `Table`,
`Tree`, `Report`, `Code`, `Block`, `Callout`, `Tone`, `Progress`, `ProgressIterator`,
`Spinner`, `badge`, `pairs`, `palette`, the one-line messages, `spin`, `try_spin`, `callout`,
`rule`, `title`, and the `prompt` module.

## Patterns

### One task, then a message

```rust,ignore
let files = tinsel::spin("Counting files", || count_files());
tinsel::success(&format!("found {files} files"));
tinsel::hint("run with --verbose to list them");

let config = tinsel::try_spin("Loading config", || load_config())?;   // an Err ends on a ✕ line
```

### A live step list

Declare every step first, so the whole plan shows from the first frame. Nothing is drawn until
the first step or log, and the display finishes when a `finish` method is called or it's
dropped.

```rust,ignore
use tinsel::prelude::*;

let live = Live::new("deploy", "my-app → production");   // what's being done, and to what
let build = live.step("Build");
let upload = live.step("Upload");
let release = live.step("Release");

build.start();
build.detail("compiling main.rs");          // a dim line under the step
build.done();

upload.start();
upload.progress(0.5, "6 / 12 MB");          // from 0 to 1, with text beside the percentage
upload.done();

release.start();
if let Err(e) = health_check() {
    release.fail(e.to_string());
    live.finish_with_card(Card::failure("release failed").kv("logs", "my-app logs --since 5m"));
    std::process::exit(1);
}
release.done();

let took = format!("in {:.1}s", live.elapsed().as_secs_f32());
live.finish_with_card(Card::success("deployed").aside(&took).kv("url", "https://my-app.example.com"));
```

A step can also end with `warn(note)`, `skip(reason)` or `cancel(reason)`, or `wait(on)`
until `start()` is called again. A finished or failed step can `start()` again, and its timer
starts over. `live.log(line)` and `step.log(line)` print a line above the display that stays.
`live.finish_with_timeline()` ends on where the time went.

Steps at the same time, with sub-steps, which fold away once they've all passed:

```rust,ignore
let build = live.step("Build");
let targets: Vec<Step> = ["linux-x64", "macos-arm64"].into_iter().map(|t| build.step(t)).collect();
build.start();
std::thread::scope(|s| {
    for t in &targets {
        s.spawn(move || { t.start(); compile(t); t.done(); });
    }
});
build.done();
```

Commands and closures as steps. A command's latest line of output shows as the step's detail,
and if it fails its last lines stay under it:

```rust,ignore
use std::process::Command;
use std::time::Duration;

let output: String = live.step("Compile").run(Command::new("cargo").args(["build", "--release"]))?;
live.step("Push image")
    .command(Command::new("docker").args(["push", "my-app:latest"]))
    .timeout(Duration::from_secs(120))
    .retries(2)                    // succeeding after a retry ends on a warning
    .run()?;                       // Result<String, tinsel::RunError>
live.step("Load config").try_run(load_config)?;   // done on Ok, failed on Err
live.step("Fetch").retry(3, || download(url))?;
```

A command reads nothing unless it's given `.stdin(Stdio::inherit())`, so one that stops to ask
something fails rather than waiting unseen. A `Live` can also choose `.spinner(Spinner::Dots)`,
`.bar(BarStyle::Waveform)`, `.fps(n)`, `.remember_as("name")`, `.no_history()`, `.no_focus()`,
`.notify_after(duration)` and `.no_notify()`.

### Progress bars and regions

```rust,ignore
use tinsel::ProgressIterator;

for file in files.iter().progress("Indexing") {
    index(file);
}

let bar = tinsel::Progress::new("Downloading", total_bytes).bytes();
bar.inc(chunk.len() as u64);
bar.finish();                     // dropping it finishes it too

let region = tinsel::Region::new(move || status_table(&state.lock().unwrap())).keep();
region.log("api is up");          // printed above, and stays
region.finish();                  // cleared away unless it's kept
```

`Progress::unknown(label)` is for a total that isn't known, and `add_total` or `set_total`
for one that grows. A `Region`'s view is a `FnMut() -> Block + Send + 'static`: share the state
with it in an `Arc<Mutex<…>>` and return `table.lines()`.

### Messages, errors and panics

```rust,ignore
tinsel::success("deployed to production");     // ●
tinsel::info("3 files changed");               // ›
tinsel::warn("the cache is nearly full");      // ▲
tinsel::error("couldn't reach the registry");  // ✕, on stderr
tinsel::hint("pass --offline to skip it");     // →
let line: String = tinsel::Tone::Success.line("ready");   // the line, not printed

tinsel::Report::from_error("couldn't start", &err)   // with err's whole source() chain
    .hint("create app.toml, or pass --config <path>")
    .eprint();

tinsel::Report::new("couldn't read app.toml")
    .cause("port must be a number")
    .code(tinsel::Code::around(&config, 3, 1).path("app.toml").caret(8, 8, "not a number"))
    .eprint();
```

Call `tinsel::install_panic_hook()` first thing in `main`: a panic then puts the terminal back
and is drawn as a report. `Report::from_error` takes a `&dyn std::error::Error`; for an
`anyhow::Error`, pass `err.as_ref()`.

### Tables, trees, charts and cards

```rust,ignore
use tinsel::{Border, Table, badge, palette};

Table::new(["service", "status", "p95"])
    .row(["api".to_string(), badge(palette::SAGE, "healthy"), "84ms".into()])
    .row(["auth".to_string(), badge(palette::AMBER, "slow"), "1.2s".into()])
    .sort_by_desc(2)               // by value, units and all: 1.2s before 84ms
    .border(Border::Rounded)
    .print();

tinsel::pairs(&[("version", "v2.14.0"), ("region", "eu-west-2")]).print();
tinsel::Tree::new("my-app")
    .child(tinsel::Tree::new("api").leaf("eu-west-2a").leaf("eu-west-2b"))
    .print();
println!("  latency  {}", tinsel::sparkline(&[84.0, 90.0, 340.0, 95.0]));
println!("{}", tinsel::meter("disk   ", 88.0, 100.0, 24));
tinsel::Card::success("deployed").aside("in 10.0s").kv("url", "https://my-app.example.com").print();
```

Tables also take `.footer([…])`, `.align(column, Align::Right)`, `.wrap(column, width)`,
`.max_width(column, width)`, `.title(…)`, `.striped()`, `.highlight_row(i)` and
`.sort_by(column)`. The palette: `ROSE` (the accent), `BERRY`, `BLUSH`, `PETAL`, `SHINE`,
`TEXT`, `SOFT`, `MUTED`, `LINE`, `TRACK`, and `SAGE`, `AMBER` and `RED` for going well, needing
a look and going wrong.

Anything bigger than a line is a `Block`: `.print()` it, `.eprint()` it, `.page()` it (through
`$PAGER` when it's taller than the terminal), `println!("{block}")` it, or take its unstyled
text with `.plain()`. Builders give theirs with `.lines()`.

### Questions

Questions draw on stderr, so stdout stays clean. Each returns a `prompt::Result`, whose error
says what happened:

```rust,ignore
use tinsel::prompt;

match prompt::select("Deploy to", &["staging", "production"]) {
    Ok(i) => deploy(i),                                        // the option's number
    Err(prompt::Error::Cancelled) => std::process::exit(130),   // Ctrl-C or Esc
    Err(e) => tinsel::Report::from_error("couldn't ask", &e).eprint(),
}

let name = prompt::input("Project name", Some("my-app"))?;
let go = prompt::confirm("Create it?", true)?;
let token = prompt::password("Token")?;
let replicas: u32 = prompt::number("Replicas", Some(3))?;
let picked: Vec<usize> = prompt::multiselect("Include", &["tests", "ci", "docs"], &[0, 1])?;
let day = prompt::date("Go live on", None)?;                     // a calendar
let notes = prompt::editor("Release notes", "## What's new\n")?;  // opens $EDITOR
prompt::confirm_typing("Delete my-app?", "my-app")?;              // type it to go on

let port = prompt::Input::new("Port")
    .placeholder("8080")
    .validate(|s| s.parse::<u16>().map(|_| ()).map_err(|_| "a port is 1-65535".into()))
    .ask()?;
let service = prompt::Select::new("Service")
    .heading("Frontend").option("web").disabled("docs", "deploys paused")
    .heading("Backend").options(["api", "worker"])
    .ask()?;                                                      // headings take no number
let version = prompt::Dropdown::new("Roll back to")
    .option("v1.2.0").note("3 days ago").badge("latest")
    .option("v1.1.0")
    .allow_custom()
    .ask()?;                                                      // the text, not a number
```

Several questions as one `Form`: ← goes back, and at the end all the answers are shown, to
change any of them:

```rust,ignore
use tinsel::prompt::{Confirm, Form, Input, MultiSelect, Select};

let answers = Form::new()
    .question("name", Input::new("Project name").default("my-app"))
    .question("target", Select::new("Deploy to").options(["staging", "production"]))
    .question("services", MultiSelect::new("Services").options(["api", "web"]).selected(&[0]))
    .question("tag", Confirm::new("Tag the release?").default(true))
    .ask()?;
ship(answers.text("name"), answers.choice("target"), answers.choices("services"), answers.yes("tag"));
```

There are also `toggle`, `slider` and `rank` (and `Toggle`, `Slider` and `Rank`, read from a
form with `answers.yes`, `answers.number` and `answers.order`). `prompt::intro(title)` and
`prompt::outro(message)` run a rail down the side of a set of questions, and `.back()` lets a
lone question go back, as `Error::Back`.

Without a terminal, `confirm`, `input`, `number`, `date`, `toggle`, `slider` and `rank` read a
line from stdin, so `echo yes | my-cli` works. A password is never read from a pipe, and
`select` and `multiselect` are `Error::NotATerminal` there, unless a builder was given
`.selected(…)` to answer with.

### The command line

```rust,ignore
let cli = tinsel::Cli::new("deploy", "ship an app to the cloud")
    .version(env!("CARGO_PKG_VERSION"))
    .flag("-q, --quiet", "only print problems")         // written as the help shows it
    .flag("-r, --region <NAME>", "where to deploy")     // <NAME>: it takes a value
    .arg("<APP>", "what to ship")                       // [TAG] isn't needed; <FILES>... takes the rest
    .command(tinsel::Cli::new("status", "what's running where"))
    .command(tinsel::Cli::new("completions", "tab completion").arg("<SHELL>", "bash, zsh or fish"))
    .example("deploy my-app --region us-east-1", "ship to the US east region");
let args = cli.parse();   // --help and --version print and exit; a mistake says what was meant

let quiet = args.flag("quiet");
let region = args.value("region").unwrap_or("eu-west-2");
let replicas: u32 = args.value_as("replicas").unwrap_or(1);
match args.command() {
    Some(("status", _)) => show_status(),
    Some(("completions", sub)) => {
        let shell: tinsel::Shell = sub.arg("shell").unwrap_or_default().parse()?;
        print!("{}", cli.completions(shell));
    }
    _ => deploy_app(args.arg("app").unwrap_or_default(), region),
}
```

`args.count("v")` counts `-vvv`, `values` and `args` give every value, and
`cli.try_parse_from(words)` returns a `CliError` instead of exiting, for tests. `Help` draws a
help screen by hand, with `.animate()` for its entrance. There's no derive and no rules between
flags: a program that needs those should keep clap and use tinsel for the rest.

### Full-screen apps

An app is a struct: `view(&self, &mut Frame)` draws it and `event(&mut self, &Event) -> Flow`
changes it. `app::run` takes over the screen, gives it back afterwards (even on a panic), and
returns the app, to read what was chosen:

```rust,ignore
use tinsel::app::{self, App, Event, Flow, Frame, Key, Keymap, List, Panel, Size::*, hints};

struct Picker {
    items: Vec<&'static str>,
    selected: usize,
}

impl App for Picker {
    fn view(&self, frame: &mut Frame) {
        let [main, footer] = frame.area().rows([Fill(1), Fixed(1)]);
        let list = List::new(self.items.clone()).selected(self.selected);
        frame.render(main, Panel::new("pick one").body(list).focused(true));
        frame.render(footer.shrink(1, 0), hints(&[("↑↓", "choose"), ("enter", "done")]));
    }

    fn event(&mut self, event: &Event) -> Flow {
        app::navigate(&mut self.selected, self.items.len(), event, Keymap::Vim);
        match event {
            Event::Key(Key::Enter | Key::Esc | Key::Char('q')) => Flow::Quit,
            _ => Flow::Continue,
        }
    }
}

let picker = app::run(Picker { items: vec!["vanilla", "pistachio"], selected: 0 })?;
```

- Without an `event` of its own, `q` and Esc quit. An app with one quits when it says so.
  Ctrl-C always quits, unless `ctrl_c_quits` says no.
- Layout: `rows` and `columns` (and `rows_gap`, `columns_gap`) cut a `Rect` into an array the
  size of the one given, of `Fixed(n)`, `Percent(p)` and `Fill(weight)`. `shrink`, `center`
  and `split_top`, `split_bottom`, `split_left`, `split_right` do the rest.
- Widgets: `Panel`, `List`, `Grid` and `GridState`, `TreeView`, `Tabs`, `Plot`, `Stat`,
  `big`, `Loading`, `Footer`, `Sparkles`, `Canvas`, `Calendar`, `FilePicker`, `Split`,
  `ScrollView`, `TextInput`, `TextArea`, `Checkbox`, `Radio`, `Dropdown`, `Focus`, `Menu`,
  `MenuBar`, `Palette`, `Modal`, `Toasts`, `Stopwatch`, `Timer` and `Pages`. `Table`, `Tree`,
  `Code` and `Card` go in a panel too. A widget of your own implements `Widget` and draws
  with `frame.print_in`, `print_spans` or `put`.
- Shortcuts match on the key and what was held with it:
  `match (key.unmodified(), key.mods()) { (Key::Char('q'), Mods::NONE) => …, … }`.
- An app is drawn only when something happens. Something that moves asks for frames:
  `frame.animate()` while it moves, `frame.animate_fps(n)` for ambient twinkles,
  `frame.redraw_in(seconds)` or `redraw_at(time)` for later. Slow work goes on another thread
  with `app::Job`, or a thread of your own that calls `app::Waker::wake` (an `Event::Wake`).
  `fn mouse(&self) -> bool { true }` turns on clicks.
- `app::snapshot(&app, 80, 24).plain()` draws one frame as text, for tests.

### For scripts, CI and tests

```rust,ignore
if json {
    tinsel::set_output(tinsel::Output::Json);   // every message, step, error and block as a JSON line
} else if quiet {
    tinsel::set_output(tinsel::Output::Quiet);  // only what needs attention
}
tinsel::set_target(tinsel::Target::Stderr);     // when stdout carries data
```

Testing what a program prints:

```rust,ignore
#[test]
fn deploy_says_where_it_went() {
    let printed = tinsel::capture(|| my_cli::deploy("production"));   // without colour, as in a pipe
    assert!(printed.contains("●  deployed to production"));
}

#[test]
fn deploy_shows_the_build_time() {
    tinsel::set_color_mode(tinsel::ColorMode::None);
    let live = tinsel::Live::headless("deploy", "my-app"); // never draws, on a clock you move
    let build = live.step("Build");
    build.start();
    live.advance(std::time::Duration::from_millis(1200));
    build.done();
    assert!(live.snapshot().plain().ends_with("1.2s"));
}
```

`with_color_mode(ColorMode::TrueColor, || …)`, and `with_output`, `with_target`, `with_theme`
and `with_accent`, hold for that closure on that thread alone, so tests beside it aren't
affected. `prompt::script(keys)` answers questions from a list of keys (`prompt::typed("…")`,
`Key::Enter`) and `Script::answered()` says how each ended.

## Mistakes to avoid

- **The one-line messages take a `&str`:** `tinsel::success(&format!(…))`. So do `spin` and
  `try_spin`'s labels.
- **A table row's cells are all one type.** `row` takes `impl IntoIterator<Item = S>`, so
  `["api", badge(…)]` doesn't compile: make them all `String`s, `"api".to_string()` and
  `"84ms".into()`. The same goes for `Table::new`'s headers.
- **A `Live` finishes when it's dropped.** `let _ = Live::new(…)` ends it at once: keep it in a
  named variable until the work is done.
- **`Select` and `MultiSelect` answer with numbers, `Dropdown` and `Input` with text.** Disabled
  options take a number; headings don't.
- **Handle `prompt::Error::Cancelled`**, usually by exiting with 130. The question already says
  "cancelled", so there's nothing more to print. `NotATerminal` means there's no one to ask.
- **Many enums grow in minor releases** (`#[non_exhaustive]`): `Event`, `Key`,
  `prompt::Error`, `CliErrorKind`, `Output`, `Spinner`, `Size` and others. Give a `match` a
  `_` arm.
- **Don't `println!` while a `Live`, `Region` or `Progress` is drawing:** it scrambles the
  display. `log` on the display prints above it.
- **Plain output off a terminal is meant to be.** No colour, no animation, a line per finished
  step. `tinsel doctor`, or `tinsel::doctor().print()` behind a `--debug-terminal` flag, says
  what tinsel decided about a terminal and why.
- **Reading keys on Unix runs `stty`**, so questions and apps can't read keys in a container
  without coreutils. Everything that only draws still works.
- **Pictures have no stand-in.** Check `tinsel::image::support().check(&image)` and say why
  when it fails. tmux and screen count as can't, unless set up to pass pictures on.
- **`Cli` does what most programs need, and no more.** For derive or rules between flags,
  keep clap.
- **Keys typed during a `Live` run** go back to the shell afterwards, except on Linux 6.2 and
  later with `dev.tty.legacy_tiocsti` off, its default, where they're lost.
- **Step timings are remembered** in `$XDG_CACHE_HOME/tinsel` (or `~/.cache/tinsel`), a file
  per program. `.no_history()`, `set_history(false)` or `TINSEL_NO_HISTORY=1` turns it off,
  and `remember_as` keeps programs with the same name apart.

## Settings

| Variable | Does | In code |
|---|---|---|
| `TINSEL_OUTPUT` | `json` or `quiet` | `set_output` |
| `TINSEL_TARGET` | `stderr` | `set_target` |
| `TINSEL_THEME` | `light` or `dark`, instead of asking the terminal | `set_theme` |
| `TINSEL_ACCENT` | `violet`, `blue`, `teal`, `orange`, or a hue in degrees | `set_accent` |
| `TINSEL_FPS` | the most frames a second, 1 to 240 (60 unless set) | `set_fps` |
| `TINSEL_GLYPHS` | `ascii`, for a font without the symbols | `set_glyphs` |
| `TINSEL_AMBIGUOUS` | `wide`, for a terminal set up for Chinese, Japanese or Korean | `set_ambiguous_wide` |
| `TINSEL_IMAGES` | `kitty`, `iterm` or `none`, instead of guessing | |
| `TINSEL_NO_FOCUS` | stops watching whether the window has focus | `set_focus(false)` |
| `TINSEL_NO_HISTORY` | stops steps remembering how long they took | `set_history(false)` |

`NO_COLOR`, `FORCE_COLOR` and `CLICOLOR` are respected. `set_color_mode(ColorMode::None)`
overrides them all, for a `--color=never` flag. `set_ctrl_c` chooses what Ctrl-C does while
something live is drawn.

## Coming from other crates

| From | In tinsel |
|---|---|
| indicatif's `ProgressBar::new(n)`, `inc`, `finish` | `Progress::new(label, n)`, `inc`, `finish`; `.progress(label)` on any iterator |
| indicatif's `MultiProgress` | a `Live` list with a `Step` for each job, each with its own progress and log |
| dialoguer and inquire's `Input`, `Confirm`, `Password`, `Select`, `MultiSelect`, `CustomType` | `prompt::input`, `confirm`, `password`, `select`, `multiselect`, `number`, or their builders |
| comfy-table and tabled's `set_header`, `add_row` | `Table::new(headers)`, `.row(cells)` |
| clap's `Command::new`, `Arg::new("region").short('r')…`, `get_one` | `Cli::new`, `.flag("-r, --region <NAME>", …)`, `args.value("region")` and `value_as` |
| clap_complete | `cli.completions(shell)` |
| ratatui's `Layout::vertical([Length(1), Fill(1)])` | `area.rows([Fixed(1), Fill(1)])` |
| ratatui's `Block::bordered().title(t)` | `Panel::new(t).body(widget)` |
| ratatui's `List` and `ListState`, `Table` and `TableState` | `List::new(items).selected(i)` and `app::navigate`; `Grid` and `GridState` |
| ratatui's `Span::styled`, `Line::from` | `Spans::new().paint(rgb, text)` |
| ratatui's draw loop and `crossterm::event::read` | `impl App` with `view` and `event`, and `app::run` |
| ratatui's `TestBackend` | `app::snapshot(&app, 80, 24)` |

Move one part at a time, keeping what the program does the same.

## The tinsel command

`cargo install tinsel` installs a `tinsel` command: `tinsel showcase` draws every component,
`tinsel docs` reads the guides and the API reference in the terminal, `tinsel prompts` and
`tinsel widgets` let you try the questions and the app widgets, `tinsel timings` shows the step
times `Live` has learned, and `tinsel doctor` says what tinsel decided about the terminal. Worth
pointing someone exploring tinsel to; none of it is needed to write code.
