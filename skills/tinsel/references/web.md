<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::web

On this page: `SCRIPT`, `touch`, `web_app!`.

Full-screen apps on a web page, with the `web` feature: the app built for wasm, and drawn
in the browser as `Frame::html_pre` draws it, the keys, the
mouse and the window's size passed in. `web_app!` names the app, in a
crate built as a `cdylib`:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
tinsel = { version = "1.2", features = ["web"] }
```

```rust
tinsel::web_app!(Counter::default());
```

Built with `cargo build --release --target wasm32-wasip1`, it's run in a page by
`SCRIPT`, which a page imports:

```html
<div id="app" style="height: 100vh"></div>
<script type="module">
  import { run } from './tinsel.js';
  run(document.getElementById('app'), 'counter.wasm');
</script>
```

The app runs as it would in a terminal: told its size first, sent `Event::Tick` when a
frame it asked for comes due, and drawn only when something changes, with
`app::time` and `app::size` as they'd be there.
What a page can't do, it doesn't: there are no threads, so no `Job` or
`Waker`; no files, processes or clipboard; and pictures aren't shown.

## SCRIPT

`tinsel::web::SCRIPT` · const

```rust
pub const SCRIPT: &str = include_str!("web.js")
```

The page's side, as an ES module: it loads the app's wasm, gives it the little of WASI it
needs (a clock, randomness and an empty environment), passes in the keys, the mouse, the
window's size and whether it's in view, and puts each frame in place, a row at a time.
Write it next to the page, as `tinsel.js` say, and call its `run(element, wasm, options)`;
the options are `light` for tinsel's light colours, `fontSize` in pixels, and `onQuit`,
called with the browser's name for the key that quit the app (`"q"`, `"Escape"`). The app
follows the element's size, however it changes, and `run` gives back `stop()` to end it.

## touch

`tinsel::web::touch` · fn

```rust
pub fn touch() -> bool
```

Whether the page is on a touch screen, with no keyboard to speak of: for an app to leave
out the keys' hints a touch screen has no use for. Known once `web_app!`
is starting the app, so it can be asked while the app is made.

## web_app!

`tinsel::web_app!` · macro

```rust
web_app!(…)
```

Run `app` on a web page: makes the functions the page's `SCRIPT` calls, in a crate built
as a `cdylib` for wasm. `app` is made as the page starts, after `touch` is known.

```rust
tinsel::web_app!(Counter::default());
```
