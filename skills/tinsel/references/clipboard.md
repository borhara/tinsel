<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::clipboard

On this page: `copy`, `paste`.

The system clipboard: copying text to it and pasting from it, by whatever this computer
offers.

`copy` uses the system's own tool where there is one (`pbcopy` on a Mac, `wl-copy` on
Wayland, `xclip` or `xsel` on X, PowerShell on Windows and WSL), and otherwise asks the
terminal to copy with an OSC 52 escape, which works over ssh too. Over ssh the terminal is
asked first, since a tool on the far end would copy to the far end's clipboard.
`paste` uses the tools alone, as terminals rarely answer a request to read the
clipboard, and gives up on one that takes more than a couple of seconds.

```rust
if tinsel::clipboard::copy("https://example.com/build/412") {
    tinsel::success("link copied");
}
let pasted = tinsel::clipboard::paste().unwrap_or_default();
```

## copy

`tinsel::clipboard::copy` · fn

```rust
pub fn copy(text: &str) -> bool
```

Copy `text` to the clipboard. Gives whether it got there: a tool said it copied, or the
terminal was asked to (which it may decline, unseen). False when there's neither a tool
nor a terminal.

## paste

`tinsel::clipboard::paste` · fn

```rust
pub fn paste() -> Option<String>
```

The text on the clipboard, if a tool can read it, with Windows line endings made `\n`.
A tool that hasn't answered in two seconds is stopped, and the next one tried.

