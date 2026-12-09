# Contributing to tinsel

Thanks for wanting to help. tinsel is small on purpose, so the bar for new things is "does
it look like it belongs, and would most CLIs want it?"

## Ground rules

- **Zero dependencies.** Not even dev-dependencies. If something needs a platform call, call
  it directly (see `src/term.rs`) and say why in a comment.
- **One visual language.** New components draw from `palette`, use the same two-space
  indent, and sit in the same columns as everything else. Run `cargo run -- showcase` and
  check yours doesn't stand out.
- **Every component degrades.** Without colour (`NO_COLOR`, pipes) it should still read well
  as plain text; with `Output::Json` anything that prints should emit an event; with
  `Output::Quiet` only things that need attention print.
- **Builders read like the output.** `Card::success("deployed").kv("url", …)`, not option
  structs.
- **Docs for every public item.** `#![warn(missing_docs)]` is on; CI treats warnings as errors.
  Prefer a short runnable example over a long explanation.

## Working on it

```bash
cargo test --all-targets && cargo test --doc   # everything CI runs
cargo clippy --all-targets
cargo fmt
cargo run -- showcase [SECTION]               # see what you changed
cargo run -- showcase --theme light            # and on a light background
cargo run -- prompts                           # the interactive questions
```

Tests compare plain text: assert on `.plain()`, or on what `tinsel::capture` caught.
Tests that need real escape codes wrap themselves in `tinsel::with_color_mode`, which sets
the mode for that thread alone (see `tests/capture.rs`). For `Live`, use `Live::headless`
and `advance` its clock, then compare `snapshot()`s (see `tests/live.rs`).

Prompts read keys through a `Ui`, so their tests type a script of keys with `Ui::script` (or
the public `prompt::script`) and check what was drawn last (see the tests in `src/prompt.rs`).
The live redraw can't be unit-tested in a pipe. Try both in a real terminal, and if you can,
on macOS, Linux and Windows. CI runs the tests on all three (Windows and macOS on the
GitHub mirror, `.github/workflows/ci.yml`). On Windows, the tests on a real terminal
(`src/processes.rs`) don't run, since they need a pseudo-terminal.

## Recording the demo

`demo.tape` records `demo.gif` with [VHS](https://github.com/charmbracelet/vhs):

```bash
cargo build --release && vhs demo.tape
```

## Redrawing the README's pictures

`docs/dashboard.png` and `docs/services.png` are drawn by tinsel itself: the `dashboard` and
`services` examples write one frame as a web page with `--html COLSxROWS`, and headless
Chrome turns each page into a PNG:

```bash
scripts/screenshots.sh
```

## The API reference

The Reference tab in `tinsel docs` is `src/bin/tinsel/reference.md`, written from tinsel's own
source by `scripts/reference.mjs`: every public item's signature and doc comment, from
rustdoc's JSON. Run it again whenever the public API or its docs change; CI fails while it's
out of date. rustdoc's JSON is only on nightly, so the script pins one:

```bash
rustup toolchain install nightly-2026-11-25 --profile minimal
node scripts/reference.mjs
```

## The agent skill

`skills/tinsel` is an [Agent Skill](https://agentskills.io) that teaches coding agents to write
code with tinsel. Its `SKILL.md` is written by hand, and its `references/` are
`src/bin/tinsel/reference.md` cut into a file per page. `tests/skill.rs` keeps both true to the
code: it compiles the skill's examples, copied into it as `tests/readme.rs` copies the
README's, and fails while the references are out of date. After running `scripts/reference.mjs`,
write them again:

```bash
TINSEL_WRITE_SKILL=1 cargo test --test skill
```

A new page in the reference also needs a line in `SKILL.md`'s list, which the test checks for.

Releases need nothing more. A release changes only the version and the changelog, which the
reference doesn't show, and it's cut from a `main` where CI has already checked the skill. Each
release's tag then holds the skill as it was for that version, which is what the README tells
people to copy.

## The docs on the web

[tinsel.shiv.mov](https://tinsel.shiv.mov) runs `tinsel docs` in a browser, as the `web_docs`
example: the reader run with `web_app!` (`src/web.rs`), and drawn in the page by `src/web.js`.

```bash
rustup target add wasm32-wasip1
cargo build --release --example web_docs --features web --target wasm32-wasip1
```

`tests/web.mjs` checks the page's side and the app's still agree (the exports, the keys'
numbers, and what's asked of WASI), with Node's own test runner, after that build:

```bash
node --test tests/web.mjs
```

The page lives in the [shiv.mov](https://shiv.mov) site, whose `npm run tinsel-wasm` runs this
and copies in `target/wasm32-wasip1/release/examples/web_docs.wasm` and `src/web.js`. Run it
again after a release, so the page has the new guides and version.

## Changes

Don't edit `CHANGELOG.md`: release-plz writes it from commit messages when it prepares a
release. Write each commit as a one-line conventional commit (`feat(app): …`, `fix(table): …`,
`docs: …`) that says what a user would notice; `feat` and `fix` commits are what end up in it.

## Breaking changes

tinsel is on 1.x, so nothing public breaks before a 2.0. A name that should change gets the
new name beside it, and the old one is marked `#[deprecated(since = "…", note = "…")]` and
left working; the API reference leaves deprecated items out. What can only change in 2.0
goes here:

- Remove the deprecated names: `TextInput::focus`, `TextArea::focus` and
  `app::Dropdown::focus` (now `set_focused`), `Radio::at` (`option_at`), `Tabs::at`
  (`tab_at`), `Code::highlight` (`highlight_line`), `Table::highlight` (`highlight_row`)
  and `Frame::animate_at` (`animate_fps`).
- `Key` as a key and its modifiers, in place of `Ctrl`, `Alt`, `Chord`, `Mod` and `BackTab`.
- Drop the stand-in `app` module that builds with `prompt` but not `app` get; `tinsel::keys`
  has the same keys.
- `Spinner::ALL` and `Shell::ALL` as slices, so a spinner or shell can be added.
- `app::Flow` and `app::Choice` `#[non_exhaustive]`.
- Error types in place of `String` for `Image::new` and `Support::check`, and a `Result`
  from `clipboard::copy`.
- Named sizes in place of `(usize, usize)` from `app::size`, `Widget::size` and
  `TextInput::cursor_cell`.
- One kind of styled text: `Line` (escape codes) and `Spans` (pens) do the same job.
- One way for widgets to keep their state: some take a state struct (`GridState`,
  `TreeState`, `Scroll`), some change a value they're handed (`Checkbox`, `Radio`,
  `Calendar`), and some keep it themselves (`app::Dropdown`, `TextInput`, `Menu`).
- Colour first in `Canvas`'s shapes, as everywhere else.
- `Spinner::custom` taking its rate as a `u32`, like every other fps.

## Releasing

Releases are cut by hand, on an up-to-date `main` once CI has passed:

```bash
scripts/release.sh
```

It shows the changelog release-plz wrote and asks before it commits, tags, publishes to
crates.io, pushes and makes a GitHub release. It needs `brew install release-plz`, `cargo login`
and `gh auth login`.
