<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# Settings

On this page: `doctor`, `fps`, `set_fps`, `Glyphs`, `ambiguous_wide`, `glyphs`, `set_ambiguous_wide`, `set_glyphs`, `with_ambiguous_wide`, `with_glyphs`, `set_history`, `Output`, `Target`, `capture`, `output`, `set_output`, `set_target`, `target`, `with_output`, `with_target`, `terminal_width`, `CtrlC`, `set_ctrl_c`, `set_focus`.

## doctor

`tinsel::doctor` · fn

```rust
pub fn doctor() -> Block
```

What tinsel decided about the terminal it's drawing on, and why: the colour mode, theme,
size, output shape, target, accent, frame rate, glyphs, ambiguous width, pictures,
focus, history and notifications, each
with what decided it (`stdout isn't a terminal`, `COLORFGBG=15;0`, `set in code`). Then
a warning for each setting in the environment it can't use: a misspelt `TINSEL_` name,
or a value it doesn't understand, which would otherwise be ignored without a word.

`tinsel doctor` prints it. Print it from a hidden flag of your own too, so someone whose
colours look wrong can tell you why:

```rust
if std::env::args().any(|a| a == "--debug-terminal") {
    tinsel::doctor().print();
    return;
}
```

Finding the theme can mean asking the terminal, which takes a moment the first time.

## fps

`tinsel::fps` · fn

```rust
pub fn fps() -> u32
```

The frames a second animations draw at, as `set_fps` describes.

## set_fps

`tinsel::set_fps` · fn

```rust
pub fn set_fps(fps: u32)
```

Set how many frames a second every animation draws: spinners, progress bars, `Live`
displays and full-screen apps. 60 unless set, or `TINSEL_FPS` set; one display can still
choose its own (`Live::fps`, `Progress::fps`, `App::fps`). Animations are timed by
the clock, so this changes how smooth they look, not how fast they go. Kept between 1
and 240.

`Live`: crate::Live
`Live::fps`: crate::Live::fps
`Progress::fps`: crate::Progress::fps
`App::fps`: crate::app::App::fps

```rust
tinsel::set_fps(30);
assert_eq!(tinsel::fps(), 30);
```

## Glyphs

`tinsel::Glyphs` · enum

```rust
pub enum Glyphs
```

The characters tinsel draws its lines, blocks, dots and spinners with.

**Variants**

```rust
Unicode,
```

Unicode's: `╭─╮ ● ▁▄█ ✧`.

```rust
Ascii,
```

Plain ASCII, for a terminal whose font hasn't those: `+-+ * .:# +`.

## ambiguous_wide

`tinsel::ambiguous_wide` · fn

```rust
pub fn ambiguous_wide() -> bool
```

Whether the terminal draws Unicode's ambiguous characters two columns wide, as one set up
for Chinese, Japanese or Korean can (iTerm2's "Ambiguous characters are double-width",
GNOME Terminal's "Ambiguous-width characters: Wide"). Then tinsel measures text that has
them as wide, and draws its own symbols in ASCII. From `TINSEL_AMBIGUOUS` (`wide` or
`narrow`); narrow otherwise, as most terminals are.

## glyphs

`tinsel::glyphs` · fn

```rust
pub fn glyphs() -> Glyphs
```

The characters tinsel draws with. Decided once: from `TINSEL_GLYPHS` (`unicode` or
`ascii`) if set, and ASCII on the Linux console (`TERM=linux`), whose font has few
symbols. Unicode otherwise. Wide ambiguous characters (see `ambiguous_wide`) mean ASCII too.

## set_ambiguous_wide

`tinsel::set_ambiguous_wide` · fn

```rust
pub fn set_ambiguous_wide(wide: bool)
```

Say yourself whether the terminal draws ambiguous characters wide.

## set_glyphs

`tinsel::set_glyphs` · fn

```rust
pub fn set_glyphs(g: Glyphs)
```

Choose the characters yourself, for a `--ascii` flag say.

## with_ambiguous_wide

`tinsel::with_ambiguous_wide` · fn

```rust
pub fn with_ambiguous_wide<T>(wide: bool, f: impl FnOnce() -> T) -> T
```

Runs `f` as if the terminal drew ambiguous characters wide or not, on this thread only,
for tests.

## with_glyphs

`tinsel::with_glyphs` · fn

```rust
pub fn with_glyphs<T>(g: Glyphs, f: impl FnOnce() -> T) -> T
```

Runs `f` drawing with `g`, on this thread only, for tests.

## set_history

`tinsel::set_history` · fn

```rust
pub fn set_history(on: bool)
```

Turn remembered step timings on or off for every `Live` display: with it
off, nothing is read from or written to the cache, and steps show no estimates. Without
this, setting `TINSEL_NO_HISTORY` to anything but an empty value turns it off.
`Live::no_history` turns it off for one display.

```rust
tinsel::set_history(false);
```

## Output

`tinsel::Output` · enum

```rust
pub enum Output
```

What shape tinsel's output takes. Set it from a `--json` or `--quiet` flag with
`set_output`, or with `TINSEL_OUTPUT=json|quiet`.

```rust
tinsel::set_output(tinsel::Output::Json);
tinsel::success("deployed");    // {"event":"message","level":"success","text":"deployed"}
```

**Variants**

```rust
Pretty,
```

For people: colour and animation on a terminal, plain `[ok] Build (1.2s)` lines elsewhere.

```rust
Json,
```

For programs: one JSON object per line on stdout (or the `Target`), for every message, step, report and
block. Each has an `"event"` field saying what it is. Prompts still ask on the terminal.

```rust
Quiet,
```

Only what needs attention: warnings, errors, failed steps and anything printed
explicitly (tables, trees and other blocks). Progress, spinners and success messages
stay silent.

## Target

`tinsel::Target` · enum

```rust
pub enum Target
```

Where tinsel draws: stdout (the default) or stderr. Choose stderr when stdout belongs to
something else, like the output of a command your tool runs or data piped to another
program. Set it with `set_target` or `TINSEL_TARGET=stderr`.

```rust
tinsel::set_target(tinsel::Target::Stderr);
tinsel::success("checked");    // on stderr, coloured if stderr is a terminal
```

**Variants**

```rust
Stdout,
```

Standard output.

```rust
Stderr,
```

Standard error.

## capture

`tinsel::capture` · fn

```rust
pub fn capture(f: impl FnOnce()) -> String
```

What `f` prints through tinsel, instead of printing it: for testing your own program's
output, not just tinsel's pieces. Messages, steps, spinners, printed blocks and errors
are all caught, stdout and stderr together, in the order they were printed.

It's printed as it would be into a pipe: no animation, a `Live` display
as plain `[ok] Build (1.2s)` lines, and no colour, unless `f` runs inside
`with_color_mode`. `Output::Json` and `Output::Quiet` still
apply, so a `--json` flag can be tested too.

Prints from every thread are caught, so steps finished on worker threads are too. That
also means one capture runs at a time, and anything another test prints through tinsel
meanwhile lands in it as well: capture in every test that prints, or look for what you
expect rather than comparing the whole thing. A capture inside another, on the same
thread, gets what's printed inside it, and the outer one carries on afterwards.

```rust
fn deploy() {
    tinsel::success("deployed");
    tinsel::Table::new(["app", "size"]).row(["core", "34 MB"]).print();
}

let printed = tinsel::capture(deploy);
assert_eq!(printed, "  ●  deployed\n  app     size\n  ┈┈┈┈┈┈┈┈┈┈┈┈\n  core   34 MB\n");
```

## output

`tinsel::output` · fn

```rust
pub fn output() -> Output
```

The output shape in use. Decided once from `TINSEL_OUTPUT`, unless `set_output` has chosen one.

## set_output

`tinsel::set_output` · fn

```rust
pub fn set_output(out: Output)
```

Choose the output shape, for a `--json` or `--quiet` flag.

## set_target

`tinsel::set_target` · fn

```rust
pub fn set_target(target: Target)
```

Send everything tinsel draws to stdout or stderr: `Live` displays,
`Region`s, spinners and `Progress` bars, messages,
printed `Block`s and JSON events. Whether to draw in colour and animate
is then decided by whether that stream is a terminal. Errors and
`Report`s go to stderr either way, and prompts still ask on the terminal.

Call it early, before anything is drawn.

```rust
tinsel::set_target(tinsel::Target::Stderr);
tinsel::spin("Checking", || std::thread::sleep(std::time::Duration::from_millis(10)));
```

## target

`tinsel::target` · fn

```rust
pub fn target() -> Target
```

Where tinsel draws. Decided once from `TINSEL_TARGET` (`stderr` or `stdout`), unless
`set_target` has chosen.

## with_output

`tinsel::with_output` · fn

```rust
pub fn with_output<T>(out: Output, f: impl FnOnce() -> T) -> T
```

Run `f` with an output shape on this thread alone, leaving the rest of the program as it
was: for a library that wants quiet output from one call, or a test that wants JSON
without turning it on for the tests beside it. Displays started inside keep the shape
they started with; anything drawn on other threads meanwhile uses the program's.

```rust
use tinsel::{Output, capture, with_output};

let printed = capture(|| with_output(Output::Quiet, || tinsel::success("deployed")));
assert_eq!(printed, "");
```

## with_target

`tinsel::with_target` · fn

```rust
pub fn with_target<T>(target: Target, f: impl FnOnce() -> T) -> T
```

Run `f` drawing on `target` on this thread alone, as `with_output` does for the output
shape: messages and blocks printed inside go there, and the colour mode follows that
stream. Displays that draw from a thread of their own (`Live`,
`Region`, spinners and `Progress` bars) draw where
the program is set to, so set that with `set_target` for them.

```rust
use tinsel::{Target, with_target};

with_target(Target::Stderr, || tinsel::info("progress notes go to stderr"));
```

## terminal_width

`tinsel::terminal_width` · fn

```rust
pub fn width() -> usize
```

Columns in the terminal tinsel draws on (stdout, or the `Target`), falling
back to `$COLUMNS`, then 80. For the width of a piece of text, see
`text::width`.

## CtrlC

`tinsel::CtrlC` · enum

```rust
pub enum CtrlC
```

What Ctrl-C does while tinsel draws something live: a spinner, progress bar, steps, a
`Region` or the help pager. Set with `set_ctrl_c`.

On Unix, a Ctrl-C handler the program set before the drawing started (with the `ctrlc`
crate or `tokio::signal`, say) is left in place, whatever this says, as is a Ctrl-C the
program ignores; tinsel only steps in where Ctrl-C would otherwise end the program.

**Variants**

```rust
Exit,
```

Put the terminal back and end the program as Ctrl-C would have: on Unix by the signal
itself, so a shell sees it was interrupted (status 130) and stops a loop running it,
and on Windows with exit code 130. The default.

```rust
ExitWith(String),
```

The same, printing this line on the way out, so the program can say what was stopped.

```rust
Leave,
```

Leave Ctrl-C to the program's own handler, so it can stop its work its own way. The
terminal is put back when the drawing ends, as usual.

## set_ctrl_c

`tinsel::set_ctrl_c` · fn

```rust
pub fn set_ctrl_c(how: CtrlC)
```

Choose what Ctrl-C does while tinsel draws something live. Call it early in `main`.

```rust
tinsel::set_ctrl_c(tinsel::CtrlC::ExitWith("stopped: nothing was changed".into()));
```

## set_focus

`tinsel::set_focus` · fn

```rust
pub fn set_focus(on: bool)
```

Turn focus awareness on or off for every `Live` display: calmer animation
while you're in another window, a notification when a long run finishes unseen, and a
twinkle for what finished when you come back. Reading focus reports means reading stdin
while a display runs, so turn it off in tests, or in a tool that hands stdin to something
else. Without this, setting `TINSEL_NO_FOCUS` to anything but an empty value turns it off. `Live::no_focus`
turns it off for one display.

```rust
tinsel::set_focus(false);
```

