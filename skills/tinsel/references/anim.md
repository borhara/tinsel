<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::anim

On this page: `bar`, `waveform`, `pop`, `shimmer`, `Glide`, `Glider`.

The pieces tinsel animates with, for drawing your own: a light passing over a label, the
twinkle a finished step shows, and bars still on the move. Each takes the seconds since
the animation started, so it can be drawn at any moment, as often as you like.

For values that move, a `Glide` eases from one to another, and a `Glider` glides
to wherever it's told to be next, asking an app's frames for more until it
lands.

```rust
use tinsel::anim;

let t = 1.5;
println!("{} uploading {}", tinsel::Spinner::Sparkle.frame(t), anim::bar(0.4, 20, t));
println!("{}", anim::shimmer("thinking", t));
```

## bar

`tinsel::anim::bar` · fn

```rust
pub fn live_bar(fraction: f32, width: usize, t: f64) -> Line
```

`tinsel::bar` with a soft glint running along the filled part, for bars
that are still moving.

## waveform

`tinsel::anim::waveform` · fn

```rust
pub fn live_waveform(fraction: f32, width: usize, t: f64) -> Line
```

`tinsel::waveform` still playing: the bars just behind the playhead bounce, and the playhead
itself glows.

## pop

`tinsel::anim::pop` · fn

```rust
pub fn pop(age: f64) -> Option<Line>
```

The mark a step shows in the moment after it finishes: a quick twinkle that settles into
`●`. `None` once settled.

## shimmer

`tinsel::anim::shimmer` · fn

```rust
pub fn shimmer(label: &str, t: f64) -> Line
```

A soft light passing slowly across the label, with a little glitter: letters near the
light now and then catch it and flash.

## Glide

`tinsel::anim::Glide` · struct

```rust
pub struct Glide
```

An eased move from one value to another, starting quickly and settling gently into
place: a scroll position, a column sliding over, a marker moving along a bar. Ask it where
the value is at any moment with `at`.

```rust
use tinsel::anim::Glide;

let glide = Glide::new(0.0, 10.0, 1.0, 0.5);
assert_eq!(glide.at(0.0), 0.0);
assert!(glide.at(1.25) > 5.0, "more than halfway by half time");
assert_eq!(glide.at(1.5), 10.0);
assert_eq!(glide.end(), 1.5);
```

**Methods**

```rust
pub fn new(from: f64, to: f64, start: f64, seconds: f64) -> Self
```

A glide from `from` to `to`, starting at `start` seconds and taking `seconds`.

```rust
pub fn at(&self, t: f64) -> f64
```

Where the value is at `t` seconds: `from` before it starts, `to` once it's over.

```rust
pub fn end(&self) -> f64
```

When it's over, in seconds.

```rust
pub fn moving(&self, t: f64) -> bool
```

Whether it's still on its way at `t` seconds.

```rust
pub fn from(&self) -> f64
```

Where it started from.

```rust
pub fn to(&self) -> f64
```

Where it's going.

```rust
pub fn towards(self, to: f64) -> Self
```

The same glide, on its way somewhere else instead: for a target that moves while
it's gliding, like a column sliding to wherever the text now starts.

```rust
use tinsel::anim::Glide;

let glide = Glide::new(0.0, 10.0, 0.0, 1.0).towards(20.0);
assert_eq!(glide.at(1.0), 20.0);
```

## Glider

`tinsel::anim::Glider` · struct

```rust
pub struct Glider
```

A value that glides to wherever it's told to be, rather than jumping: a list scrolling to
its new top, a marker following a cursor. Tell it where the value should be each frame
with `follow`; when that changes, it glides there from wherever it was
showing, even partway through another glide, and asks for frames until it lands.

It keeps what it last saw inside, so it can be kept in an app and followed from
`App::view`, which only borrows the app. A frame at time 0, as in
`snapshot` and most tests, always shows where it lands.

```rust
use tinsel::anim::Glider;
use tinsel::app::Frame;

let top = Glider::new().snap(2.0);
let mut frame = Frame::new(10, 10).at(1.0);
assert_eq!(top.follow(0.0, 10.0, &mut frame), 0.0);

// the list scrolls down a page: on its way there, and asking for frames until it lands
let mut frame = Frame::new(10, 10).at(1.05);
let shown = top.follow(10.0, 10.0, &mut frame);
assert!(shown > 0.0 && shown < 10.0 && frame.wants_redraw());

let mut frame = Frame::new(10, 10).at(2.0);
assert_eq!(top.follow(10.0, 10.0, &mut frame), 10.0);
assert!(!frame.wants_redraw());
```

**Methods**

```rust
pub fn new() -> Self
```

A glider with nothing seen yet, which glides any move, in 0.12 seconds for a short one
up to 0.18 for one as far as the span.

```rust
pub fn snap(mut self, distance: f64) -> Self
```

Jump straight to a new value no further away than `distance`, rather than gliding:
so holding a key down to scroll a line at a time never lags behind.

```rust
pub fn duration(mut self, short: f64, long: f64) -> Self
```

How long a glide takes: `short` seconds for the smallest move, up to `long` for one
as far as the span or further.

```rust
pub fn step(&self, to: f64, span: f64, t: f64) -> f64
```

Where the value shows at `t` seconds, now that it should be `to`. `span` is how far
counts as a long way, such as the rows a page shows: a glide over the whole span takes
the longest, and when the span itself changes (the screen was resized) the value
jumps instead.

```rust
use tinsel::anim::Glider;

let g = Glider::new();
assert_eq!(g.step(5.0, 20.0, 1.0), 5.0);
assert!(g.step(25.0, 20.0, 1.0) < 25.0);
assert!(g.moving(1.1));
assert_eq!(g.step(25.0, 20.0, 2.0), 25.0);
```

```rust
pub fn follow(&self, to: f64, span: f64, frame: &mut Frame) -> f64
```

Where the value shows in `frame`, now that it should be `to`, as `step`
says, asking the frame for another while it moves. At time 0 it shows where it
lands.

```rust
pub fn jump(&self, to: f64, span: f64) -> f64
```

Show `to` straight away, and glide from there next time it changes: for when gliding
is turned off.

```rust
pub fn reset(&self)
```

Forget what it's seen, so the next value shows straight away: for a list showing
something else entirely.

```rust
pub fn glide(&self) -> Option<Glide>
```

The glide it's on, if any, finished or not.

```rust
pub fn moving(&self, t: f64) -> bool
```

Whether it's still gliding at `t` seconds.

