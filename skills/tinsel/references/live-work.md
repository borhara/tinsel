<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# Live work

On this page: `Live`, `RunError`, `RunErrorKind`, `Step`, `StepCommand`, `Region`, `Progress`, `ProgressIterator`, `WithProgress`, `spin`, `try_spin`, `BarStyle`, `Card`, `Label`, `Spinner`, `SpinnerFrames`, `bar`, `waveform`, `timings`.

## Live

`tinsel::Live` · struct

```rust
pub struct Live
```

A list of steps redrawn in place as they run.

Steps can run one after another or at the same time: `Step` handles are cheap to clone
and can be moved to other threads, and every active step animates on its own. Steps can
have sub-steps (`Step::step`), and `log` prints a line above the display
without disturbing it.

A step is pending (`○`) until it starts, then ends done (`●`),
with a warning (`▲`) or failed (`✕`). It can also be
skipped (`–`), cancelled (`⊘`), or left waiting
on someone (`◌`), and a finished step can start again.

Beyond spinners and timings, a `Live` display does three things on its own:

- **It learns.** Each step's duration is remembered between runs (see
  `remember_as`). Next time, a step that would only have had a spinner
  gets a progress bar and an estimate: `usually 42s · 18s left`, or `slower than usual`.
- **It notices when you look away.** In terminals that report window focus, animation
  slows while you're in another window. If a run of 10 seconds or more finishes while
  you're away, you get a desktop notification (`notify_after`), and
  when you come back, the steps that finished meanwhile twinkle once so you can see them.
- **It stays out of the way of typing.** Keys pressed during the run don't scribble over
  the display; they're handed back to the shell when it ends, where the system allows it.
  Linux 6.2 and later doesn't by default (`dev.tty.legacy_tiocsti`), so there they're lost.

It draws on stdout, or stderr after `set_target`. When that isn't a
terminal it does none of this and prints one plain line per finished
step, so CI logs stay readable. With `Output::Json` every change is
a JSON event instead, and with `Output::Quiet` only failures print.

**Methods**

```rust
pub fn new(title: impl Into<String>, subject: impl Into<String>) -> Self
```

A live display headed `title  subject`, e.g. `deploy  my-app → production`: what's
being done, and to what.

Nothing is drawn until the first `step` or `log`, so
everything chosen with the builder methods (`fps`,
`remember_as`, `spinner` and the rest) holds from
the first frame. Its clock starts here.

```rust
pub fn headless(title: impl Into<String>, subject: impl Into<String>) -> Self
```

A display that never draws, on a clock that only moves when you call
`advance`, for checking what a run looks like in tests. Take a
`snapshot` whenever you want to see it. It keeps no history and
sends no notifications.

```rust
use std::time::Duration;
use tinsel::Live;

tinsel::set_color_mode(tinsel::ColorMode::None);
let live = Live::headless("deploy", "my-app");
let build = live.step("Build");
build.start();
live.advance(Duration::from_millis(1200));
build.done();
assert!(live.snapshot().plain().contains("●   Build"));
assert!(live.snapshot().plain().ends_with("1.2s"));
```

```rust
pub fn fps(self, fps: u32) -> Self
```

Draw this many frames a second, rather than `fps` for every display.

```rust
let live = tinsel::Live::new("deploy", "my-app").fps(120);
```

```rust
pub fn no_focus(self) -> Self
```

Don't listen for focus reports: no calmer animation while you're away, no notification
when the run finishes, and stdin is left alone, for a tool that hands stdin to
something else. `set_focus` or the `TINSEL_NO_FOCUS` environment
variable does the same for every display.

```rust
let live = tinsel::Live::new("deploy", "my-app").no_focus();
```

```rust
pub fn step(&self, label: impl Into<String>) -> Step
```

Add a pending step. Declaring every step up front shows the whole plan from the start.

```rust
pub fn log(&self, text: impl AsRef<str>)
```

Print a line above the display, which carries on drawing underneath it: for output
that's worth keeping, like a warning from a compiler or a URL. Safe to call from any
thread. In plain output it's an ordinary line; as JSON, a `"log"` event.

```rust
let live = tinsel::Live::new("build", "my-app");
live.log("using cached dependencies from yesterday");
```

```rust
pub fn spinner(self, spinner: Spinner) -> Self
```

Choose how running steps animate (default: `Spinner::Sparkle`).

```rust
pub fn bar(self, bar: BarStyle) -> Self
```

Choose how progress bars and estimates are drawn (default: `BarStyle::Line`).

```rust
use tinsel::{BarStyle, Live};

let live = Live::new("render", "intro.mp4").bar(BarStyle::Waveform);
```

```rust
pub fn remember_as(mut self, name: impl Into<String>) -> Self
```

The name step timings are remembered under. Defaults to the program's own name, which
is right unless several programs share a name or one program wants separate histories.
Steps are told apart by this name, the display's title, and their label.

Timings live in `$XDG_CACHE_HOME/tinsel` (or `~/.cache/tinsel`), one small file per
name. Only runs drawn on a terminal are recorded, and only steps that succeed.
`timings` shows what's been learned.

```rust
pub fn no_history(mut self) -> Self
```

Don't remember step timings, or show estimates from earlier runs.
`set_history` or the `TINSEL_NO_HISTORY` environment variable
does the same for every display.

```rust
pub fn notify_after(mut self, after: Duration) -> Self
```

Send a desktop notification when the run finishes, if it took at least this long and
the terminal window wasn't focused at the time (default: 10 seconds).

```rust
pub fn no_notify(mut self) -> Self
```

Never send a notification when the run finishes.

```rust
pub fn elapsed(&self) -> Duration
```

How long since the display started, for a closing "done in 10.2s".

```rust
pub fn advance(&self, by: Duration)
```

Move a `headless` display's clock on. Does nothing to a display on
real time.

```rust
pub fn snapshot(&self) -> Block
```

The display as it looks right now, settled (no twinkles mid-way), with the header and
anything logged. Most useful with `headless` displays in tests.

```rust
pub fn timeline(&self) -> Block
```

When each step ran, as bars on one time axis, so you can see which steps overlapped
and where the time went.

```text
  Build                 ━━━━━━━━━━━━━━━━━━              2.3s
    linux-arm64         ━━━━━━━━━━━━━━                  1.8s
    linux-x64           ━━━━━━━━━━━━━━━━━━              2.3s
  Upload                                  ━━━━━━━━━━━━  1.6s
                        ──────────────────────────────
                        0s                          3.9s
```

```rust
pub fn finish_with_timeline(mut self)
```

Finish with a `timeline` under the steps.

```rust
pub fn finish(mut self)
```

Stop drawing and leave the final state on screen. Dropping a `Live` does the same.

```rust
pub fn finish_with_card(mut self, card: Card)
```

Finish with a summary `Card` under the steps.

```rust
use tinsel::{Card, Live};

let live = Live::new("deploy", "my-app");
let build = live.step("Build");
build.start();
build.done();
live.finish_with_card(Card::success("deployed").kv("url", "https://my-app.example.com"));
```

## RunError

`tinsel::RunError` · struct

```rust
pub struct RunError
```

Why a command run as a step didn't succeed. Shows as `cargo exited with status 101`.

**Methods**

```rust
pub fn program(&self) -> &str
```

The program that was run, as it was named: `cargo`, `./deploy.sh`.

```rust
pub fn kind(&self) -> &RunErrorKind
```

What went wrong.

```rust
pub fn code(&self) -> Option<i32>
```

The exit code, if the command ran to the end and exited with one (rather than being
stopped by a signal).

```rust
pub fn output(&self) -> &str
```

What the command printed before it stopped, cleaned up as `StepCommand::run` returns it.

```rust
pub fn status(&self) -> Option<ExitStatus>
```

How the command exited, if it ran to the end.

```rust
pub fn timed_out(&self) -> bool
```

Whether it was stopped for running past its `timeout`.

## RunErrorKind

`tinsel::RunErrorKind` · enum

```rust
pub enum RunErrorKind
```

What went wrong running a command, from `RunError::kind`.

**Variants**

```rust
Spawn(std::io::Error),
```

It couldn't be started: not installed, say, or not allowed to run.

```rust
Exit(ExitStatus),
```

It ran and failed, ending with this status.

```rust
TimedOut(Duration),
```

It was stopped for running past its `timeout`, this long.

## Step

`tinsel::Step` · struct

```rust
pub struct Step
```

A handle to one step of a `Live` display. Cheap to clone and safe to move to other threads.

**Methods**

```rust
pub fn step(&self, label: impl Into<String>) -> Step
```

Add a pending sub-step, drawn indented under this one. Once a step and all its
sub-steps have succeeded, the sub-steps fold away; if any warned or failed, they stay.

```rust
let live = tinsel::Live::new("release", "v2.1.0");
let build = live.step("Build");
let (linux, mac) = (build.step("linux"), build.step("macos"));
build.start();
for target in [&linux, &mac] {
    target.start();
    target.done();
}
build.done();
```

```rust
pub fn start(&self)
```

Mark the step as running: its spinner starts and its timer begins. If it has run
before, its usual duration is looked up so it can show an estimate.

A step that has finished, failed or been waiting can start again, like a job that's
retried: its timer starts over, and only its last run is remembered.

```rust
let live = tinsel::Live::new("deploy", "my-app");
let upload = live.step("Upload");
upload.start();
upload.fail("connection reset");
upload.start();
upload.done();
```

```rust
pub fn detail(&self, text: impl Into<String>)
```

A dim sub-line under the active step, e.g. what it's working on right now.

```rust
pub fn progress(&self, fraction: f32, text: impl Into<String>)
```

Show a progress bar under the active step; `text` sits beside the percentage. A step
that reports its own progress doesn't show an estimate. The fraction is kept between 0
and 1, and NaN (from dividing by a total of 0, say) counts as 0.

```rust
pub fn log(&self, text: impl AsRef<str>)
```

Print a line above the display, labelled with this step: see `Live::log`.

```rust
pub fn done(&self)
```

Mark the step as finished. Its mark twinkles, then settles into `●`.

```rust
pub fn warn(&self, note: impl Into<String>)
```

Mark the step as finished with something worth a look, shown as a note under it.

```rust
pub fn fail(&self, note: impl Into<String>)
```

Mark the step as failed, with the reason shown under it.

```rust
pub fn skip(&self, reason: impl Into<String>)
```

Mark the step as skipped: it didn't run and won't. The reason, if not empty, shows
under it. Skipped steps aren't trouble, so they fold away with their parent.

```rust
let live = tinsel::Live::new("check", "my-app");
live.step("Lint").skip("no source files changed");
```

```rust
pub fn cancel(&self, reason: impl Into<String>)
```

Mark the step as cancelled: stopped, or never started, because someone called it off
rather than because it failed. The reason, if not empty, shows under it.

```rust
let live = tinsel::Live::new("deploy", "my-app");
let upload = live.step("Upload");
upload.start();
upload.cancel("stopped by hand");
```

```rust
pub fn wait(&self, on: impl Into<String>)
```

Mark the step as waiting on someone or something, said under it, with how long it's
been waiting on the right. `start` it once it can go on. Waiting is
worth noticing, so it prints in quiet output too.

```rust
let live = tinsel::Live::new("deploy", "my-app → production");
let release = live.step("Release");
release.wait("waiting for approval");
// … once someone approves
release.start();
release.done();
```

```rust
pub fn try_run<T, E: std::fmt::Display>(&self, f: impl FnOnce() -> Result<T, E>) -> Result<T, E>
```

Run `f` as this step: started if it hasn't been, then done on `Ok` or failed on `Err`,
with the error as its note.

```rust
let live = tinsel::Live::new("deploy", "my-app");
live.step("Load config").try_run(load_config)?;
```

**Errors**

Whatever `f` fails with, once the step is marked failed with it.

```rust
pub fn retry<T, E: std::fmt::Display>(&self, retries: u32, mut f: impl FnMut() -> Result<T, E>) -> Result<T, E>
```

Like `try_run`, but on `Err` tries again, up to `retries` more times,
waiting a little longer each time (0.5s, 1s, 2s, … up to 8s). The step's detail shows
which attempt it's on. Succeeding after a retry ends on a warning, so flaky steps
get noticed.

**Errors**

The last attempt's error, once every retry has failed too.

```rust
pub fn run<'c>(&self, command: impl BorrowMut<Command> + Send + Sync + 'c) -> Result<String, RunError>
```

Run a command as this step, showing its latest line of output as the step's detail.
Done if it exits successfully; otherwise failed, with its last lines of output under
it. Returns its output, stdout and stderr together, as lines with colour codes, trailing
spaces and blank lines taken out.

```rust
use std::process::Command;

let live = tinsel::Live::new("build", "my-app");
let output = live.step("Compile").run(Command::new("cargo").arg("build"))?;
```

The command can be handed over, or lent as `&mut Command` as above. It reads nothing
(see `StepCommand::stdin`), and its output is collected, so a lent command keeps
those settings afterwards.

For a timeout, retries or input, use `command`.

**Errors**

A `RunError` if the command can't be started or exits unsuccessfully.

```rust
pub fn command<'c>(&self, command: impl BorrowMut<Command> + Send + Sync + 'c) -> StepCommand<'_, 'c>
```

A command to run as this step, with options: see `StepCommand`.

## StepCommand

`tinsel::StepCommand` · struct

```rust
pub struct StepCommand<'a, 'c>
```

A command to run as a `Step`, from `Step::command`: set a timeout, retries or what it
reads, then `run` it.

```rust
use std::process::Command;
use std::time::Duration;

let live = tinsel::Live::new("deploy", "my-app");
live.step("Push image")
    .command(Command::new("docker").args(["push", "my-app:latest"]))
    .timeout(Duration::from_secs(120))
    .retries(2)
    .run()?;
```

**Methods**

```rust
pub fn timeout(mut self, limit: Duration) -> Self
```

Kill the command if it's still running after this long. Each retry gets the full time.

```rust
pub fn retries(mut self, n: u32) -> Self
```

Run it again, up to `n` more times, if it fails or times out, waiting a little longer
each time. Succeeding after a retry ends the step on a warning.

```rust
pub fn tail(mut self, lines: usize) -> Self
```

How many of the last lines of output to show under the step if it fails (default 12).

```rust
pub fn stdin(mut self, stdin: Stdio) -> Self
```

What the command reads as its input. Nothing unless this says otherwise, so a command
that stops to ask something fails rather than waiting unseen; `Stdio::inherit()` hands
it the terminal's input, for one that reads what's typed. Prompts written straight to
the terminal, as `sudo` and `ssh` ask for passwords, work either way.

```rust
use std::process::{Command, Stdio};

let live = tinsel::Live::new("setup", "my-app");
live.step("Install").command(Command::new("./install.sh")).stdin(Stdio::inherit()).run()?;
```

```rust
pub fn run(mut self) -> Result<String, RunError>
```

Run the command, marking the step done or failed. Returns its output, stdout and
stderr together, as lines with colour codes, trailing spaces and blank lines taken out.

**Errors**

A `RunError` if the command can't be started, exits unsuccessfully or runs past its timeout,
on its last attempt.

## Region

`tinsel::Region` · struct

```rust
pub struct Region
```

Any `Block` (a table, a tree, a few lines of status) redrawn in place at a steady rate
while work goes on, for displays a `Live` step list doesn't fit. The view
is a closure that builds the block afresh each time from whatever state it shares.

When it finishes it's cleared away, unless `keep` asks for the last frame
to stay. Lines logged while it runs print above it and stay.

```rust
use std::sync::{Arc, Mutex};
use tinsel::{Region, Table};

let done = Arc::new(Mutex::new(Vec::<String>::new()));
let shown = done.clone();
let region = Region::new(move || {
    let done = shown.lock().unwrap();
    let mut table = Table::new(["service", "status"]);
    for name in done.iter() {
        table = table.row([name.as_str(), "ready"]);
    }
    table.lines()
})
.keep();

for name in ["api", "web", "worker"] {
    // … start it
    done.lock().unwrap().push(name.to_string());
    region.log(format!("started {name}"));
}
region.finish();
```

On a terminal it redraws (on stdout, or the `Target`). Anywhere else it
prints logged lines as they come and nothing else while it runs, then the last frame once
if it's kept. With `Output::Json` logged lines are `"log"` events
and a kept last frame is one `"block"` event; with `Output::Quiet`
nothing prints.

**Methods**

```rust
pub fn new(view: impl FnMut() -> Block + Send + 'static) -> Self
```

Start a region drawing `view`, ten times a second unless `fps` says
otherwise. It starts straight away.

```rust
pub fn headless(view: impl FnMut() -> Block + Send + 'static) -> Self
```

A region that never draws, for checking what it shows in tests: take a
`snapshot` whenever you like.

```rust
use tinsel::{Block, Region};

tinsel::set_color_mode(tinsel::ColorMode::None);
let region = Region::headless(|| Block::from(vec!["  3 of 5 ready".to_string()]));
region.log("api is up");
assert_eq!(region.snapshot().plain(), "api is up\n  3 of 5 ready");
```

```rust
pub fn fps(self, fps: u32) -> Self
```

Redraw this many times a second (default 10), kept between 1 and 240. The view is
called once a frame, so a slow one wants a lower rate.

```rust
let region = tinsel::Region::new(|| tinsel::pairs(&[("queue", "12 jobs")])).fps(4);
```

```rust
pub fn keep(mut self) -> Self
```

Leave the last frame on screen when the region finishes, rather than clearing it
away. Off a terminal, the last frame is printed once at the end.

```rust
let region = tinsel::Region::new(|| tinsel::pairs(&[("status", "ready")])).keep();
```

```rust
pub fn log(&self, line: impl AsRef<str>)
```

Print a line above the region, which carries on drawing underneath it. The line is
printed as given, so style it as you like (a `Tone` line, say). Safe to
call from any thread.

```rust
let region = tinsel::Region::new(|| tinsel::pairs(&[("status", "starting")]));
region.log(tinsel::Tone::Success.line("api is up"));
```

```rust
pub fn refresh(&self)
```

Redraw now rather than at the next frame, after something changed that should show
straight away.

```rust
pub fn snapshot(&self) -> Block
```

What the region shows right now: anything logged, then the view. Most useful with
`headless` regions in tests.

```rust
pub fn finish(mut self)
```

Stop drawing: clear the region away, or leave its last frame if it's
kept. Dropping a `Region` does the same.

## Progress

`tinsel::Progress` · struct

```rust
pub struct Progress
```

A single progress line with rate and time left, for work that isn't part of a `crate::Live` list.

```rust
let p = tinsel::Progress::new("Downloading", 34_200_000).bytes();
p.inc(1_000_000);
p.finish();
```

When the amount of work isn't known up front, use `Progress::unknown` (a count and a
rate, no bar), or grow the total as you find more with `add_total`.
To track a loop, see `ProgressIterator`. Dropping a `Progress` finishes it.

**Methods**

```rust
pub fn new(label: impl Into<String>, total: u64) -> Self
```

A progress line for `total` units of work. It's drawn from the first update
(`inc`, `set` or a change of total), so everything
chosen with `bytes`, `bar` and `fps`
holds from its first frame; `set(0)` shows it before any work is done.

```rust
pub fn unknown(label: impl Into<String>) -> Self
```

Start a progress line for an unknown amount of work: it counts and shows a rate, but
has no bar or time left until `set_total` is called.

```rust
pub fn fps(mut self, fps: u32) -> Self
```

Draw this many frames a second, rather than `fps` for every display.

```rust
pub fn bytes(self) -> Self
```

Show amounts as bytes (`12 MB / 34 MB · 4.1 MB/s`) rather than plain counts.

```rust
pub fn bar(self, bar: BarStyle) -> Self
```

Choose how the bar is drawn (default: `BarStyle::Line`).

```rust
use tinsel::{BarStyle, Progress};

let p = Progress::new("Encoding", 1_800).bar(BarStyle::Waveform);
```

```rust
pub fn inc(&self, n: u64)
```

Record `n` more units done.

```rust
pub fn set(&self, n: u64)
```

Set how many units are done in total.

```rust
pub fn set_total(&self, total: u64)
```

Say how much work there is after all, or that there's a different amount than first thought.

```rust
pub fn add_total(&self, n: u64)
```

Add to the total, for work that's discovered as it goes (pages of results, nested
folders). On an unknown total, this makes it known.

```rust
pub fn finish(mut self)
```

Stop drawing and leave a `●  label` line, with the time it took on the right.

## ProgressIterator

`tinsel::ProgressIterator` · trait

```rust
pub trait ProgressIterator: Iterator + Sized
```

`.progress("label")` on any iterator: a `Progress` line that counts items as they go by
and finishes when the iterator runs out. Iterators that know their length get a bar.

```rust
use tinsel::ProgressIterator;

let files = vec!["a.rs", "b.rs", "c.rs"];
for file in files.iter().progress("Indexing") {
    index(file);
}
```

**Methods**

```rust
fn progress(self, label: impl Into<String>) -> WithProgress<Self>
```

Wrap the iterator in a progress line labelled `label`.

## WithProgress

`tinsel::WithProgress` · struct

```rust
pub struct WithProgress<I>
```

An iterator with a progress line: see `ProgressIterator`.

**Methods**

```rust
pub fn bar(self, bar: BarStyle) -> Self
```

Choose how the bar is drawn: `iter.progress("Encoding").bar(BarStyle::Waveform)`.

```rust
pub fn as_progress(&self) -> Option<&Progress>
```

The progress line behind this iterator, to change its total as more turns up.

## spin

`tinsel::spin` · fn

```rust
pub fn spin<T>(label: &str, f: impl FnOnce() -> T) -> T
```

Run `f` with a spinner beside `label`, then leave a `●  label` line with the time it took
on the right, lined up with `Live` steps.

## try_spin

`tinsel::try_spin` · fn

```rust
pub fn try_spin<T, E: Display>(label: &str, f: impl FnOnce() -> Result<T, E>) -> Result<T, E>
```

Like `spin`, but an `Err` ends on `✕` with the error under it.

**Errors**

Whatever `f` fails with, once the spinner has ended on its ✕ line.

## BarStyle

`tinsel::BarStyle` · enum

```rust
pub enum BarStyle
```

How a progress bar is drawn, for `Live::bar` and
`Progress::bar`.

**Variants**

```rust
Line,
```

A thin line with a glint running along it: `bar` and `anim::bar`. The default.

```rust
Waveform,
```

A row of bars like an audio track, lit up as it plays through: `waveform` and
`live_waveform`.

## Card

`tinsel::Card` · struct

```rust
pub struct Card
```

A rounded box with a thin border, for summing up a run: a headline, then details.

Printed, a card is as wide as what's inside it (never wider than the terminal), so a
one-line result gets a snug box; `fill` stretches it across the content
width instead, and `width` sets one. Drawn as a widget in an app, it fills
the area it's given unless it was given a width of its own or `fit`.

```rust
use tinsel::Card;

Card::success("deployed")
    .aside("in 10.0s")
    .kv("url", "https://my-app.example.com")
    .kv("commands", "14 registered")
    .print();
```

**Methods**

```rust
pub fn new() -> Self
```

An empty card. Most cards start from `Card::success` or `Card::failure` instead.

```rust
pub fn success(headline: &str) -> Self
```

A card headed `● headline` in rose.

```rust
pub fn failure(headline: &str) -> Self
```

A card headed `✕ headline` in red.

```rust
pub fn headline(mut self, line: Line) -> Self
```

Use any line as the headline. A blank line separates it from the rows below.

```rust
pub fn aside(mut self, text: &str) -> Self
```

Quieter text after the headline, like how long something took.

```rust
pub fn line(mut self, line: Line) -> Self
```

A row of any styled line.

```rust
pub fn blank(self) -> Self
```

An empty row.

```rust
pub fn kv(self, key: &str, value: &str) -> Self
```

A `key  value` row with the key muted.

```rust
pub fn kv_with(self, color: Rgb, key: &str, value: &str) -> Self
```

A `key  value` row with the value in a colour of your choosing.

```rust
pub fn width(mut self, cols: usize) -> Self
```

Columns wide, border included (default: as wide as what's inside, when printed).

```rust
pub fn title(mut self, title: impl Into<Label>) -> Self
```

Text set into the top border, at the left: `╭─ title ───╮`. Bold unless styled otherwise.

```rust
use tinsel::Card;

Card::new()
    .title("ready to ship")
    .footer("12s")
    .kv("target", "staging")
    .fit()
    .print();
```

```text
  ╭─ ready to ship ─────╮
  │  target    staging  │
  ╰─────────────── 12s ─╯
```

```rust
pub fn footer(mut self, footer: impl Into<Label>) -> Self
```

Text set into the bottom border, at the right: `╰─── 12s ─╯`. A time, a count down, a
note. Muted unless styled otherwise.

```rust
pub fn border(mut self, color: Rgb) -> Self
```

Draw the border in this colour, to say how things went at a glance.

```rust
pub fn fit(mut self) -> Self
```

Only as wide as what's inside. Printed cards are already; this is for a card drawn in
an app, which otherwise fills the area it's given.

```rust
pub fn fill(mut self) -> Self
```

As wide as the content width when printed, however little is inside: for a card that
should line up with the full-width output around it.

```rust
use tinsel::Card;

Card::success("deployed").kv("url", "https://my-app.example.com").fill().print();
```

```rust
pub fn lines(&self) -> Block
```

The card as lines, with a blank line above so it sits apart from what came before.

```rust
pub fn print(&self)
```

Print the card.

## Label

`tinsel::Label` · struct

```rust
pub struct Label(LabelText)
```

Text for a card's border, from a `&str`, a `String` or a `Line`. Plain text takes the
border's usual style; a `Line` keeps its own.

## Spinner

`tinsel::Spinner` · enum

```rust
pub enum Spinner
```

How a step looks while it's running. Every style keeps to the pink palette and
eases its brightness rather than snapping, so none of them feel mechanical.

**Variants**

```rust
Sparkle,
```

Three little stars twinkling out of step - the tinsel one.

```rust
Dots,
```

Three dots with a brightness wave rolling through them, like a typing indicator.

```rust
Comet,
```

A star gliding back and forth along a short track, leaving a fading trail.

```rust
Wave,
```

Five bars rising and falling like a live audio waveform, brighter as they peak.

```rust
Arc,
```

A single arc turning smoothly.

```rust
Orbit,
```

A gap travelling around a braille ring, its colour drifting berry → blush.

```rust
Pulse,
```

One dot slowly breathing in size and colour, flashing a star at its brightest.

```rust
Glitter,
```

Five cells of glitter, each catching the light now and then.

```rust
Heartbeat,
```

A heart beating twice, then resting.

```rust
Braille,
```

A dot running round a braille cell.

```rust
Line,
```

`- \ | /`, a line turning.

```rust
Bounce,
```

A dot dropping down a braille cell and climbing back up.

```rust
Pipe,
```

A box-drawing joint turning: `┤ ┘ ┴ └ ├ ┌ ┬ ┐`.

```rust
Corners,
```

A filled quarter going round a square.

```rust
Halves,
```

A circle half dark, the dark half turning.

```rust
Triangle,
```

A triangle turning in its cell.

```rust
Arrows,
```

An arrow turning round the compass.

```rust
Grow,
```

A bar growing to full height and shrinking again.

```rust
Fill,
```

A cell filling from the left and emptying again.

```rust
Shade,
```

A cell fading through shades of grey and back.

```rust
Quadrants,
```

A quarter of a cell going round its corners.

```rust
Star,
```

A star with its points growing and shrinking.

```rust
Bar,
```

`[=   ]`: a block bouncing between brackets.

```rust
Ellipsis,
```

Dots appearing one by one: `.`, `..`, `...`.

```rust
Point,
```

A dot travelling along three.

```rust
Blocks,
```

A row of blocks filling up and starting over.

```rust
Flip,
```

A line flipping over: `_ - ' ´ - _`.

```rust
Balloon,
```

A balloon blowing up and popping: `. o O @ *`.

```rust
Letters,
```

`d q p b`, a letter turning over and over.

```rust
Custom(SpinnerFrames),
```

A spinner of your own frames: see `Spinner::custom`.

**Methods**

```rust
pub const ALL: [Spinner; 7] = [
        Spinner::Sparkle,
        Spinner::Dots,
        Spinner::Comet,
        Spinner::Wave,
        Spinner::Arc,
        Spinner::Orbit,
        Spinner::Pulse,
    ]
```

tinsel's own spinners, in the order the showcase lists them. The classics are in
`CLASSIC`, and `named` gives both.

```rust
pub const CLASSIC: &'static [Spinner] = &[
        Spinner::Glitter,
        Spinner::Heartbeat,
        Spinner::Braille,
        Spinner::Line,
        Spinner::Bounce,
        Spinner::Pipe,
        Spinner::Corners,
        Spinner::Halves,
        Spinner::Triangle,
        Spinner::Arrows,
        Spinner::Grow,
        Spinner::Fill,
        Spinner::Shade,
        Spinner::Quadrants,
        Spinner::Star,
        Spinner::Bar,
        Spinner::Ellipsis,
        Spinner::Point,
        Spinner::Blocks,
        Spinner::Flip,
        Spinner::Balloon,
        Spinner::Letters,
    ]
```

The classic spinners (`Braille`, `Line`,
`Bar` and the rest), drawn in tinsel's colours, after tinsel's own in
`ALL` and `Glitter` and `Heartbeat`.

```rust
pub const fn custom(frames: &'static [&'static str], fps: u16) -> Spinner
```

A spinner showing `frames` in turn, `fps` of them a second, in tinsel's colours. Frames
narrower than the widest are padded, so what follows the spinner never shifts.

```rust
use tinsel::Spinner;

tinsel::set_color_mode(tinsel::ColorMode::None);
let moon = Spinner::custom(&["(", "|", ")", "|"], 4);
assert_eq!(moon.frame(0.3).to_string(), "|");
```

**Panics**

If `frames` is empty.

```rust
pub fn named() -> impl Iterator<Item = Spinner>
```

Every spinner with a name: `ALL`, then `CLASSIC`.

```rust
pub fn name(self) -> &'static str
```

The spinner's lowercase name, as used by `--spinner` flags.

```rust
pub fn from_name(name: &str) -> Option<Spinner>
```

The spinner with this name, if there is one: handy for a `--spinner` flag.

```rust
pub fn width(self) -> usize
```

Columns the spinner occupies; step marks are centred in the same space so labels never shift.

```rust
pub fn frame(self, t: f64) -> Line
```

What the spinner looks like `t` seconds in. Call it every frame with the time so far.

## SpinnerFrames

`tinsel::SpinnerFrames` · struct

```rust
pub struct SpinnerFrames
```

The frames of a spinner of your own, from `Spinner::custom`.

## bar

`tinsel::bar` · fn

```rust
pub fn bar(fraction: f32, width: usize) -> Line
```

A thin line that fills berry → blush, its leading cell fading in as it fills so the line
grows smoothly and never breaks.

## waveform

`tinsel::waveform` · fn

```rust
pub fn waveform(fraction: f32, width: usize) -> Line
```

Progress as an audio waveform: played columns in berry → blush, the rest dim.

```rust
println!("{}", tinsel::waveform(0.4, 30));
```

## timings

`tinsel::timings` · fn

```rust
pub fn timings(app: Option<&str>) -> Block
```

What `Live` displays have learned about how long steps take, as a table per program:
recent runs as a sparkline, the usual time, the last run, and whether it was unusually
slow or fast. Pass a name given to `Live::remember_as` (or a program's own name), or
`None` for every program with history.

```rust
tinsel::timings(Some("my-app")).print();
```

```text
  my-app
  step      recent        usual    last   trend
  ─────────────────────────────────────────────────────
  Build     ▃▃▄▃▃▄▃█      41.2s   1m12s   74% slower
  Upload    ▅▄▅▅▄▅▅▄       8.1s    7.9s   steady
```

