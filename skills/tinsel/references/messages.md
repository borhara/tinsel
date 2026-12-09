<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# Messages

On this page: `Callout`, `Report`, `Tone`, `callout`, `counter`, `error`, `hint`, `info`, `rule`, `success`, `title`, `warn`, `notify`, `install_panic_hook`.

## Callout

`tinsel::Callout` · enum

```rust
pub enum Callout
```

The tone of a `callout` block, which sets its colour.

**Variants**

```rust
Note,
```

Rose: worth knowing.

```rust
Tip,
```

Sage: a helpful suggestion.

```rust
Warning,
```

Amber: be careful.

```rust
Danger,
```

Red: something destructive or broken.

## Report

`tinsel::Report` · struct

```rust
pub struct Report
```

An error, what caused it (outermost first), and a hint at the fix.

```rust
use tinsel::Report;

let report = Report::new("couldn't deploy my-app")
    .cause("AccessDenied: iam:PassRole")
    .cause("the role has no trust policy for Lambda")
    .hint("attach one with `my-app role fix`");
report.eprint();
assert!(report.lines().plain().contains("╰─ AccessDenied"));
```

```text
  ✕  couldn't deploy my-app
     ╰─ AccessDenied: iam:PassRole
        ╰─ the role has no trust policy for Lambda
  →  attach one with `my-app role fix`
```

**Methods**

```rust
pub fn new(title: impl Into<String>) -> Self
```

A report headed by what went wrong.

```rust
pub fn from_error(title: impl Into<String>, err: &dyn std::error::Error) -> Self
```

A report for any error, with its whole `source()` chain as causes.

```rust
let err = std::io::Error::other("disk full");
let report = tinsel::Report::from_error("couldn't save", &err);
assert!(report.lines().plain().contains("disk full"));
```

```rust
pub fn cause(mut self, cause: impl Into<String>) -> Self
```

Add the next cause, one level deeper than the last.

```rust
pub fn code(mut self, code: crate::layout::Code) -> Self
```

Show where the problem is, as a `Code` excerpt under the causes.

```rust
use tinsel::{Code, Report};

let config = "[server]\nport = \"eighty\"\n";
Report::new("couldn't read app.toml")
    .cause("port must be a number")
    .code(Code::around(config, 2, 1).path("app.toml").caret(8, 8, "not a number"))
    .hint("use a port like 8080")
    .eprint();
```

```rust
pub fn hint(mut self, hint: impl Into<String>) -> Self
```

What to do about it.

```rust
pub fn lines(&self) -> Block
```

The report as lines.

```rust
pub fn eprint(&self)
```

Print the report to stderr, where errors belong. As JSON it's an `"error"` event
with `title`, `causes` and `hint`.

## Tone

`tinsel::Tone` · enum

```rust
pub enum Tone
```

The kind of a one-line message. The free functions (`success`, `info`, …) print
straight away; use a `Tone` when you want the line as a string instead.

```rust
use tinsel::Tone;

let line = Tone::Success.line("Deployed my-app");
assert!(tinsel::text::strip_ansi(&line).contains("Deployed my-app"));
```

**Variants**

```rust
Success,
```

`●` in rose: something finished.

```rust
Info,
```

`›` in blush: something worth knowing.

```rust
Warn,
```

`▲` in amber: something to look at.

```rust
Error,
```

`✕` in red: something went wrong.

```rust
Hint,
```

`→` in muted grey: what to do next.

**Methods**

```rust
pub fn line(self, msg: &str) -> String
```

The message as a styled line, without printing it.

```rust
pub fn print(self, msg: &str)
```

Print the message: errors to stderr, everything else to stdout (or the
`Target`). In
`Output::Quiet` only warnings and errors print.

## callout

`tinsel::callout` · fn

```rust
pub fn callout(kind: Callout, title: &str, body: &str) -> Block
```

A block set off by a coloured bar on the left, with a title and a body wrapped to fit.

```rust
use tinsel::{Callout, callout};

callout(Callout::Tip, "Faster rebuilds", "Pass --incremental to reuse the last build.").print();
```

## counter

`tinsel::counter` · fn

```rust
pub fn counter(n: usize, total: usize, msg: &str)
```

Prints `2/5  Building`, for scripts that announce steps as they go rather than drawing a
live list.

## error

`tinsel::error` · fn

```rust
pub fn error(msg: &str)
```

Prints `✕  msg` to stderr: something went wrong.

## hint

`tinsel::hint` · fn

```rust
pub fn hint(msg: &str)
```

Prints `→  msg`, quieter than the rest: what to do next.

## info

`tinsel::info` · fn

```rust
pub fn info(msg: &str)
```

Prints `›  msg`: something worth knowing.

## rule

`tinsel::rule` · fn

```rust
pub fn rule(label: &str) -> String
```

A thin divider across the content width, with an optional label in it.

```rust
let line = tinsel::rule("build");
assert!(tinsel::text::strip_ansi(&line).starts_with("  ── build ──"));
```

## success

`tinsel::success` · fn

```rust
pub fn success(msg: &str)
```

Prints `●  msg`: something finished.

## title

`tinsel::title` · fn

```rust
pub fn title(text: &str, subtitle: Option<&str>)
```

Prints a heading with an optional quieter subtitle beside it, with a blank line either side.

## warn

`tinsel::warn` · fn

```rust
pub fn warn(msg: &str)
```

Prints `▲  msg`: something to look at.

## notify

`tinsel::notify` · fn

```rust
pub fn notify(title: &str, body: &str)
```

Send a desktop notification. tinsel's `Live` does this for you when a long
run finishes while you're looking at another window; call it yourself for anything else.

Uses whatever the terminal understands (OSC 9, kitty's OSC 99, OSC 777, or Notification
Center for macOS Terminal), passed through tmux if needed, and falls back to the bell.
Does nothing when stdout (or the `Target`) isn't a terminal.

```rust
tinsel::notify("backup", "● finished in 12m04s");
```

## install_panic_hook

`tinsel::install_panic_hook` · fn

```rust
pub fn install_panic_hook()
```

Show panics as a tinsel `Report` instead of Rust's default message, and put the terminal
back first if a `Live` display or a `Region` was mid-draw: running steps are marked as
interrupted, the last frame is left on screen, and the cursor comes back. That's for a
panic that ends the program (one on the main thread, or any with `panic = "abort"`); one
on another thread, which the program may well survive, is reported above the displays and
they carry on.

Call it once, early in `main`; calling it again does nothing. A hook set before it still
runs, after the report. With `RUST_BACKTRACE` set the backtrace is printed under the
report, dimmed.

```rust
tinsel::install_panic_hook();
```

```text
  ✕  my-app panicked
     ╰─ index out of bounds: the len is 3 but the index is 7
        ╰─ at src/main.rs:42:13
  →  run with RUST_BACKTRACE=1 to see where it came from
```

