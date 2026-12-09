<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::style

On this page: `Rgb`, `RAMP`, `ColorMode`, `color_mode`, `with_color_mode`, `with_theme`, `with_accent`, `set_color_mode`, `Theme`, `theme`, `set_theme`, `mix`, `sample`, `Accent`, `set_accent`, `paint`, `paint_on`, `paint_bg`, `bold`, `dim`, `italic`, `underline`, `blink`, `gradient`, `Line`.

Colour and type: the palette, painting text, gradients, and how colour is chosen (the
terminal's colour support, a light or dark theme, an accent). The everyday parts are at
the crate root too: `paint`, `bold`, `palette`, `Rgb` and friends.

## Rgb

`tinsel::style::Rgb` · struct

```rust
pub struct Rgb(pub u8, pub u8, pub u8)
```

A colour as red, green and blue, 0-255 each.

## RAMP

`tinsel::style::RAMP` · const

```rust
pub const RAMP: &[Rgb] = &[palette::BERRY, palette::ROSE, palette::BLUSH]
```

Berry → rose → blush, for titles and filled progress.
A slice, so the stops can change without breaking code that uses it.

## ColorMode

`tinsel::style::ColorMode` · enum

```rust
pub enum ColorMode
```

How much colour tinsel draws with.

**Variants**

```rust
None,
```

Plain text, no escape codes at all: piped output, `NO_COLOR`, or tests.

```rust
Ansi16,
```

The 16 colours every terminal has, in whatever shades its theme gives them: for a
`TERM` without `256color` (the Linux console, plain `xterm`), or `FORCE_COLOR=1`.
Pinks become magenta and greys become black and white.

```rust
Ansi256,
```

The 256-colour palette, for terminals that don't advertise truecolor.

```rust
TrueColor,
```

Full 24-bit colour.

## color_mode

`tinsel::style::color_mode` · fn

```rust
pub fn color_mode() -> ColorMode
```

The colour mode in use. Decided once, from `NO_COLOR`, `FORCE_COLOR`, `CLICOLOR_FORCE`,
whether stdout (or the `Target`) is a terminal, `TERM`, `CLICOLOR` and
`COLORTERM`, unless `set_color_mode` has chosen one.

## with_color_mode

`tinsel::style::with_color_mode` · fn

```rust
pub fn with_color_mode<T>(mode: ColorMode, f: impl FnOnce() -> T) -> T
```

Run `f` in a colour mode on this thread alone, leaving the rest of the program as it
was. Tests run side by side on threads of one process, so this is how a test that wants
real colour codes gets them without turning colour on, or off, for the tests beside it.
Anything drawn on other threads meanwhile uses the program's mode.

```rust
use tinsel::{ColorMode, palette, paint, with_color_mode};

let lit = with_color_mode(ColorMode::TrueColor, || paint(palette::ROSE, "hi"));
assert!(lit.starts_with("\x1b[38;2;"));
assert_eq!(with_color_mode(ColorMode::None, || paint(palette::ROSE, "hi")), "hi");
```

## with_theme

`tinsel::style::with_theme` · fn

```rust
pub fn with_theme<T>(theme: Theme, f: impl FnOnce() -> T) -> T
```

Run `f` in a theme on this thread alone, as `with_color_mode` does for the colour mode:
to check how something looks on a light background without changing it for anything else.

```rust
use tinsel::style::{ColorMode, Theme, with_color_mode, with_theme};
use tinsel::{paint, palette};

let dark = with_color_mode(ColorMode::TrueColor, || with_theme(Theme::Dark, || paint(palette::TEXT, "hi")));
let light = with_color_mode(ColorMode::TrueColor, || with_theme(Theme::Light, || paint(palette::TEXT, "hi")));
assert_ne!(dark, light);
```

## with_accent

`tinsel::style::with_accent` · fn

```rust
pub fn with_accent<T>(accent: Accent, f: impl FnOnce() -> T) -> T
```

Run `f` in an accent on this thread alone, as `with_color_mode` does for the colour
mode.

```rust
use tinsel::style::{Accent, ColorMode, with_accent, with_color_mode};
use tinsel::{paint, palette};

let pink = with_color_mode(ColorMode::TrueColor, || with_accent(Accent::Pink, || paint(palette::ROSE, "hi")));
let blue = with_color_mode(ColorMode::TrueColor, || with_accent(Accent::Blue, || paint(palette::ROSE, "hi")));
assert_ne!(pink, blue);
```

## set_color_mode

`tinsel::style::set_color_mode` · fn

```rust
pub fn set_color_mode(mode: ColorMode)
```

Choose the colour mode yourself, for a `--color` flag or to get plain text in tests.

```rust
tinsel::set_color_mode(tinsel::ColorMode::None);
assert_eq!(tinsel::paint(tinsel::palette::ROSE, "hi"), "hi");
```

## Theme

`tinsel::style::Theme` · enum

```rust
pub enum Theme
```

Whether the terminal's background is dark or light. tinsel's palette is designed for dark
backgrounds; on light ones every colour is redrawn darker, keeping its hue, so pinks stay
pink and text stays readable.

**Variants**

```rust
Dark,
```

Light text on a dark background.

```rust
Light,
```

Dark text on a light background.

## theme

`tinsel::style::theme` · fn

```rust
pub fn theme() -> Theme
```

The theme in use. Decided once: from `TINSEL_THEME` (`light` or `dark`) if set, then the
`COLORFGBG` variable some terminals export, then by asking the terminal for its background
colour. Falls back to `Theme::Dark`.

## set_theme

`tinsel::style::set_theme` · fn

```rust
pub fn set_theme(theme: Theme)
```

Choose the theme yourself, for a `--theme` flag or to preview the other one.

## mix

`tinsel::style::mix` · fn

```rust
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb
```

Blend two colours: `t = 0` is all `a`, `t = 1` is all `b`.

## sample

`tinsel::style::sample` · fn

```rust
pub fn sample(stops: &[Rgb], t: f32) -> Rgb
```

Sample a multi-stop gradient at t in 0..=1.

## Accent

`tinsel::style::Accent` · enum

```rust
pub enum Accent
```

The colour family tinsel's accents are drawn in. Pink is tinsel's own; the others redraw
every pink (accents, the spinner, the faint tint in the greys) in another hue, so a CLI can
match its brand. Red, amber and sage keep their meaning whatever the accent.

```rust
tinsel::set_accent(tinsel::Accent::Blue);
```

**Variants**

```rust
Pink,
```

tinsel's own: rose, blush and berry.

```rust
Violet,
```

Lavender and plum.

```rust
Blue,
```

Cornflower and navy.

```rust
Teal,
```

Aqua and deep teal.

```rust
Orange,
```

Apricot and rust.

```rust
Hue(f32),
```

Any hue, in degrees around the colour wheel (pink is about 338°).

**Methods**

```rust
pub fn from_name(name: &str) -> Option<Accent>
```

The accent with this name (`pink`, `violet`, `blue`, `teal`, `orange`), or a hue in
degrees. Case and surrounding spaces don't matter.

## set_accent

`tinsel::style::set_accent` · fn

```rust
pub fn set_accent(accent: Accent)
```

Choose the accent colour, for a brand or a `--accent` flag.

## paint

`tinsel::style::paint` · fn

```rust
pub fn paint(rgb: Rgb, s: &str) -> String
```

Colour the text. Resets only the foreground, so it nests inside bold, backgrounds and so on.

Colours come before the text they colour throughout tinsel: `paint(ROSE, "hi")`,
`paint_on`, `paint_bg`, `badge`, `Line::push`.

## paint_on

`tinsel::style::paint_on` · fn

```rust
pub fn paint_on(fg: Rgb, bg: Rgb, s: &str) -> String
```

Colour both the text and the cells behind it: `fg` text on `bg`.

```rust
use tinsel::{Rgb, paint_on};

let lit = tinsel::with_color_mode(tinsel::ColorMode::TrueColor, || paint_on(Rgb(0, 0, 0), Rgb(255, 255, 255), "hi"));
assert_eq!(lit, "\x1b[38;2;0;0;0;48;2;255;255;255mhi\x1b[39;49m");
```

## paint_bg

`tinsel::style::paint_bg` · fn

```rust
pub fn paint_bg(bg: Rgb, s: &str) -> String
```

Tint the cells behind the text, leaving its own colours alone.

```rust
use tinsel::{Rgb, paint_bg};

let lit = tinsel::with_color_mode(tinsel::ColorMode::TrueColor, || paint_bg(Rgb(40, 30, 36), "hi"));
assert_eq!(lit, "\x1b[48;2;40;30;36mhi\x1b[49m");
```

## bold

`tinsel::style::bold` · fn

```rust
pub fn bold(s: &str) -> String
```

Bold text.

## dim

`tinsel::style::dim` · fn

```rust
pub fn dim(s: &str) -> String
```

Faint text.

## italic

`tinsel::style::italic` · fn

```rust
pub fn italic(s: &str) -> String
```

Italic text, where the terminal's font has it.

## underline

`tinsel::style::underline` · fn

```rust
pub fn underline(s: &str) -> String
```

Underlined text.

## blink

`tinsel::style::blink` · fn

```rust
pub fn blink(s: &str) -> String
```

Blinking text, animated by the terminal itself, so it keeps blinking after your program
has exited. Most terminals support it (iTerm2, kitty, WezTerm, Ghostty, GNOME Terminal,
macOS Terminal); where it's turned off or unsupported, the text simply stays still. Best
kept to a single mark: a whole line blinking is hard to read.

```rust
println!("  {} ready", tinsel::style::blink(&tinsel::paint(tinsel::palette::ROSE, "✦")));
```

## gradient

`tinsel::style::gradient` · fn

```rust
pub fn gradient(s: &str, stops: &[Rgb], shift: f32) -> String
```

Colour s across the stops; a non-zero shift slides the gradient back and forth.

## Line

`tinsel::style::Line` · struct

```rust
pub struct Line
```

A painted string that remembers its visible width, so it can be padded and aligned.

**Methods**

```rust
pub fn new() -> Self
```

An empty line.

```rust
pub fn push(mut self, rgb: Rgb, s: &str) -> Self
```

Add text in a colour.

```rust
pub fn raw(mut self, styled: &str) -> Self
```

Append text that's already styled (a badge, a link); its width is measured without the codes.

```rust
pub fn append(mut self, other: Line) -> Self
```

Add another line's text to the end of this one.

```rust
pub fn space(mut self, n: usize) -> Self
```

Add `n` spaces.

```rust
pub fn kv(color: Rgb, key: &str, value: &str) -> Self
```

A muted, aligned key followed by a value - the row shape cards are built from.

```rust
pub fn width(&self) -> usize
```

How many columns the line takes up on screen.

```rust
pub fn wrap(&self, cols: usize) -> Vec<Line>
```

The line cut into pieces no wider than `cols`, its colours and links carried across
each cut. It breaks at a space where it can and mid-word where it must (a long URL), and
a `kv` line hangs the pieces after the first under its value.

```rust
use tinsel::{Line, palette};

let line = Line::kv(palette::TEXT, "url", "https://example.com/a/rather/long/path");
assert!(line.wrap(30).iter().all(|piece| piece.width() <= 30));
```

