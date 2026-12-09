<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::app

On this page: `Date`, `Calendar`, `Canvas`, `Checkbox`, `Dropdown`, `Radio`, `Stopwatch`, `Timer`, `Edit`, `History`, `TextInput`, `FilePicker`, `Focus`, `CursorShape`, `Frame`, `Pen`, `Spans`, `TerminalCursor`, `Grid`, `GridState`, `Key`, `Mods`, `Mouse`, `MouseKind`, `NamedKey`, `Job`, `Keys`, `Rect`, `Size`, `Choice`, `Menu`, `MenuBar`, `ParseKeyError`, `Modal`, `Toasts`, `Pages`, `Palette`, `Scroll`, `ScrollView`, `Split`, `Position`, `TextArea`, `TreeState`, `TreeView`, `Footer`, `List`, `Loading`, `Panel`, `Plot`, `Scrollbar`, `Sparkles`, `Stat`, `Tabs`, `Widget`, `big`, `hints`, `Event`, `Flow`, `App`, `run`, `run_inline`, `Waker`, `size`, `redraw`, `time`, `snapshot`, `Keymap`, `navigate`, `keep_in_view`, `suspend`.

Full-screen terminal apps: dashboards, pickers, little toys, in the same pink as
everything else.

An app is a struct with your state, and two methods: `view` draws the state
into a `Frame`, and `event` changes it when a key is pressed, the mouse
moves or time passes. `run` takes over the screen, calls them in turn, and puts the
terminal back when you're done (or if anything panics).

```rust
use tinsel::app::{self, App, Event, Flow, Frame, Key, Keymap, List, Panel, Size::*, hints};

struct Picker {
    flavours: Vec<&'static str>,
    selected: usize,
}

impl App for Picker {
    fn view(&self, frame: &mut Frame) {
        let [main, footer] = frame.area().rows([Fill(1), Fixed(1)]);
        let list = List::new(self.flavours.clone()).selected(self.selected);
        frame.render(main, Panel::new("ice cream").body(list).focused(true));
        frame.render(footer.shrink(1, 0), hints(&[("↑↓", "choose"), ("enter", "done")]));
    }

    fn event(&mut self, event: &Event) -> Flow {
        app::navigate(&mut self.selected, self.flavours.len(), event, Keymap::Vim);
        match event {
            Event::Key(Key::Enter | Key::Esc | Key::Char('q')) => Flow::Quit,
            _ => Flow::Continue,
        }
    }
}

fn main() -> std::io::Result<()> {
    let picker = app::run(Picker { flavours: vec!["strawberry", "pistachio", "mint"], selected: 0 })?;
    println!("one scoop of {}", picker.flavours[picker.selected]);
    Ok(())
}
```

**Laying things out**

`Frame::area` is the whole screen as a `Rect`; `Rect::rows` and `Rect::columns`
cut it up by `Size`, and `Frame::render` draws a `Widget` into a piece. Everything
tinsel prints (`Table`, `Tree`, `Card`,
any `Block`) is a widget already; on top of those there's `Panel`, `List`,
`Grid` (a table with a cursor), `ScrollView` (lines to scroll through, or follow as
they grow), `TextInput` (a box to type into) and `TextArea` (several lines of it),
`Tabs`, `Plot`, `Stat`, `Loading` (a spinner, and a bar once there's progress),
`big` text, `hints` for the footer and `Sparkles` for the background.

**Time**

`Frame::time` is the seconds since the app started, for anything animated, and
`time` the same clock read in `App::event`. Both are `f64`, so they stay precise
however long an app runs. Whatever animates from a moment is told that moment, rather
than reading the clock itself: `Modal::opened`, `Toasts::push` and
`Toasts::showing` all take it, so they can be drawn at any time in tests.

**Drawing only when needed**

An app is drawn when something happens: a key, a click, a paste, a resize, a `Waker`
waking it, or the terminal gaining or losing focus. Between those it sleeps, and costs
nothing, unless the last frame asked to be drawn again:

- `Frame::animate` while something moves, for the next frame at the app's full
  `fps`;
- `Frame::animate_fps` for ambient animation (stars twinkling, a light running round a
  border) at a slower rate, which rests while the terminal is in the background and is
  timed by `Frame::ambient_time`, a clock that rests with it;
- `Frame::redraw_in` and `Frame::redraw_at` for something that changes at a known
  moment, like a clock on the screen at the turn of the minute.

Every frame asks afresh, so whatever stops asking stops costing. tinsel's own animated
widgets (`Panel` when focused, `Toasts`, `Modal::opened`, `Loading`,
`Sparkles`, a `Spinner` and `Grid` while it loads) ask for their
own frames. When a frame that was asked for comes due, the app is sent an `Event::Tick`
first, for polling whatever a dashboard shows. Work done on other threads can wake the
app the moment it's ready with a `Waker`, so it needn't poll at all; a `Job` runs
work on a thread of its own and wakes the app with its result.

**Typing**

The terminal's cursor is hidden while an app runs. A frame that wants it, to show where
typing goes, puts it somewhere with `Frame::set_cursor`, in a `CursorShape`. An app
that shouldn't end on Ctrl-C says so with `App::ctrl_c_quits`.

**Leaving for a moment**

`suspend` hands the terminal back while something else uses it (a sign-in command, an
editor, a shell), then takes it again and redraws.

**Tests**

`snapshot` draws one frame of an app at any size, without a terminal, so you can check
exactly what it shows. When stdout isn't a terminal, `run` prints that one frame and
returns.

## Date

`tinsel::app::Date` · struct

```rust
pub struct Date
```

A calendar date, as returned by `prompt::date` and shown by
`app::Calendar`. Shown and parsed as `YYYY-MM-DD`.

Always a day that exists: make one with `Date::new`, which turns down a 13th month or a
February 30th, or parse one from text.

```rust
use tinsel::prompt::Date;

let pi_day = Date::new(2026, 3, 14).unwrap();
assert_eq!((pi_day.year(), pi_day.month(), pi_day.day()), (2026, 3, 14));
assert_eq!("2026-03-14".parse(), Ok(pi_day));
assert_eq!(Date::new(2026, 2, 30), None);
```

**Methods**

```rust
pub fn new(year: i32, month: u8, day: u8) -> Option<Date>
```

A date, if it exists (no February 30th).

```rust
pub fn year(self) -> i32
```

The year, e.g. 2026.

```rust
pub fn month(self) -> u8
```

The month, 1-12.

```rust
pub fn day(self) -> u8
```

The day of the month, from 1.

```rust
pub fn today() -> Date
```

Today, in the local time zone where that can be found (Unix), otherwise in UTC.

```rust
pub fn unix_days(self) -> i64
```

Days since 1970-01-01, less than 0 before it: a day as a number, to count between,
keep or group by.

```rust
use tinsel::prompt::Date;

assert_eq!(Date::new(1970, 1, 2).unwrap().unix_days(), 1);
let (a, b) = (Date::new(2026, 2, 27).unwrap(), Date::new(2026, 3, 2).unwrap());
assert_eq!(b.unix_days() - a.unix_days(), 3);
```

```rust
pub fn from_unix_days(z: i64) -> Option<Date>
```

The date `z` days after 1970-01-01 (before, for less than 0), unless its year doesn't
fit in an `i32`.

```rust
use tinsel::prompt::Date;

assert_eq!(Date::from_unix_days(20_791), Date::new(2026, 12, 4));
assert_eq!(Date::from_unix_days(-1), Date::new(1969, 12, 31));
```

```rust
pub fn add_days(self, n: i64) -> Date
```

`n` days on (back, for less than 0), or the same day if that would leave the years an
`i32` can hold.

```rust
use tinsel::prompt::Date;

let day = Date::new(2026, 12, 31).unwrap();
assert_eq!(day.add_days(1), Date::new(2027, 1, 1).unwrap());
```

```rust
pub fn add_months(self, n: i32) -> Date
```

The same day `n` months on, or the month's last day if it's shorter. Stays put if
that would leave the years an `i32` can hold.

```rust
use tinsel::prompt::Date;

let day = Date::new(2026, 1, 31).unwrap();
assert_eq!(day.add_months(1), Date::new(2026, 2, 28).unwrap());
```

```rust
pub fn weekday(self) -> usize
```

The day of the week, 0 for Monday through 6 for Sunday.

## Calendar

`tinsel::app::Calendar` · struct

```rust
pub struct Calendar
```

A month laid out Monday to Sunday, as `prompt::date` shows it: the
chosen day as a pill, today underlined, and any days you `mark` in a
colour of their own, for what's on. Keep the chosen `Date` in your app and move it with
`Calendar::handle`.

```rust
use tinsel::app::{Calendar, Date, Event, Frame, Key, Keymap};
use tinsel::Rgb;

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut day = Date::new(2026, 12, 4).unwrap();
Calendar::handle(&mut day, &Event::Key(Key::Down), Keymap::Vim);
assert_eq!(day, Date::new(2026, 12, 11).unwrap());

let release = Date::new(2026, 12, 18).unwrap();
let calendar = Calendar::new(day).mark(release, Rgb(140, 200, 160));
let mut frame = Frame::new(28, 8);
frame.render(frame.area(), calendar);
assert_eq!(frame.snapshot().plain().lines().next(), Some("   December 2026"));
```

**Methods**

```rust
pub fn new(at: Date) -> Self
```

The month `at` is in, with `at` chosen.

```rust
pub fn today(mut self, today: Date) -> Self
```

Which day is underlined as today: `Date::today` unless this says otherwise, for tests
and for calendars somewhere else in the world.

```rust
pub fn mark(mut self, day: Date, color: Rgb) -> Self
```

Show `day` in `color`. A day marked twice takes the colour it was marked with last.

```rust
pub fn handle(day: &mut Date, event: &Event, keymap: Keymap) -> bool
```

Move `day` in response to an event, as `prompt::date` does: ←→ a
day, ↑↓ a week, Page Up/Down a month, Home and End to the month's first and last
days, and with `Keymap::Vim` h/j/k/l, `` `` a month and `t` back to today. Returns
whether it moved.

## Canvas

`tinsel::app::Canvas` · struct

```rust
pub struct Canvas
```

A surface to draw on in braille, each cell two dots across and four down, so a line can
slope smoothly where whole cells would step. Shapes are placed in the canvas's own units,
from `x_bounds` on the left to the right edge and from
`y_bounds` at the bottom to the top, so the same drawing fits any
area. A cell takes the colour of whatever was drawn in it last.

```rust
use tinsel::app::{Canvas, Frame};
use tinsel::Rgb;

tinsel::set_color_mode(tinsel::ColorMode::None);
let canvas = Canvas::new()
    .x_bounds(0.0, 3.0)
    .y_bounds(0.0, 3.0)
    .line((0.0, 0.0), (3.0, 3.0), Rgb(255, 120, 180));
let mut frame = Frame::new(2, 1);
frame.render(frame.area(), canvas);
assert_eq!(frame.snapshot().plain(), "⡠⠊");
```

**Methods**

```rust
pub fn new() -> Self
```

An empty canvas running from 0 to 1 across and up.

```rust
pub fn x_bounds(mut self, left: f64, right: f64) -> Self
```

The units at the left and right edges.

```rust
pub fn y_bounds(mut self, bottom: f64, top: f64) -> Self
```

The units at the bottom and top edges: up is up, as on a chart.

```rust
pub fn line(mut self, from: (f64, f64), to: (f64, f64), color: Rgb) -> Self
```

A straight line from `from` to `to`.

```rust
pub fn path(mut self, points: impl IntoIterator<Item = (f64, f64)>, color: Rgb) -> Self
```

Lines joining each point to the next, as a chart's series.

```rust
pub fn points(mut self, points: impl IntoIterator<Item = (f64, f64)>, color: Rgb) -> Self
```

A dot at each point.

```rust
pub fn circle(mut self, center: (f64, f64), radius: f64, color: Rgb) -> Self
```

The outline of a circle around `center`, `radius` units across in x. A cell is about
twice as tall as it is wide, so it's round on screen when the bounds keep that shape.

```rust
pub fn rect(mut self, from: (f64, f64), to: (f64, f64), color: Rgb) -> Self
```

The outline of a box from one corner to the other.

```rust
pub fn label(mut self, at: (f64, f64), text: impl Into<String>, color: Rgb) -> Self
```

Text with its first letter in the cell at `at`, drawn over the dots. Styled text is
fine, and `color` is for what isn't styled.

## Checkbox

`tinsel::app::Checkbox` · struct

```rust
pub struct Checkbox
```

A box to tick, `◉ label` when ticked and `○ label` when not. Keep whether it's ticked in
your app, and flip it with `Checkbox::handle` while it has the focus.

```rust
use tinsel::app::{Checkbox, Event, Frame, Key};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut notify = false;
Checkbox::handle(&mut notify, &Event::Key(Key::Char(' ')));
assert!(notify);

let mut frame = Frame::new(16, 1);
frame.render(frame.area(), Checkbox::new("email me", notify));
assert_eq!(frame.snapshot().plain(), "◉ email me");
```

**Methods**

```rust
pub fn new(label: impl Into<String>, checked: bool) -> Self
```

A box labelled `label`, ticked or not.

```rust
pub fn focused(mut self, focused: bool) -> Self
```

Whether it has the keys, which lights it up.

```rust
pub fn handle(checked: &mut bool, event: &Event) -> bool
```

Flip `checked` on Space or Enter. Returns whether it flipped.

```rust
pub fn click(checked: &mut bool, area: Rect, event: &Event) -> bool
```

Flip `checked` on a click anywhere in `area`, where it was drawn. Returns whether it
flipped.

## Dropdown

`tinsel::app::Dropdown` · struct

```rust
pub struct Dropdown
```

One of a list, shown as the choice and a `▾`, that drops the list down to choose from
when opened with Enter, Space, ↓ or a click. Keep one in your app and hand it events
while it has the focus; while it's open it takes them all. Draw it after whatever's
below it, so the list lies on top.

```rust
use tinsel::app::{Dropdown, Event, Frame, Key};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut region = Dropdown::new(["eu-west-2", "us-east-1", "ap-south-1"]);
region.handle(&Event::Key(Key::Enter));
assert!(region.is_open());
let mut frame = Frame::new(16, 6);
frame.render(frame.area(), &region);
assert_eq!(frame.snapshot().plain().lines().nth(2), Some("│ › eu-west-2  │"));

region.handle(&Event::Key(Key::Down));
assert!(region.handle(&Event::Key(Key::Enter)));
assert_eq!(region.selected(), 1);
let mut frame = Frame::new(16, 1);
frame.render(frame.area(), &region);
assert_eq!(frame.snapshot().plain(), "us-east-1    ▾");
```

**Methods**

```rust
pub fn new<S: Into<String>>(options: impl IntoIterator<Item = S>) -> Self
```

These options, the first chosen.

```rust
pub fn with_selected(mut self, index: usize) -> Self
```

Start with option `index` chosen.

```rust
pub fn selected(&self) -> usize
```

Which option is chosen.

```rust
pub fn value(&self) -> &str
```

The chosen option's text.

```rust
pub fn set_selected(&mut self, index: usize)
```

Choose option `index`.

```rust
pub fn set_focused(&mut self, focused: bool)
```

Whether it has the keys, which lights it up. Losing the focus closes it.

```rust
pub fn is_open(&self) -> bool
```

Whether the list is down, and taking every event.

```rust
pub fn handle(&mut self, event: &Event) -> bool
```

Open, move through and choose from the list in response to an event. Returns whether
the choice changed.

## Radio

`tinsel::app::Radio` · struct

```rust
pub struct Radio
```

One of a few options, one to a row with the chosen one marked: `● weekly` among
`○ daily` and `○ monthly`. Keep the chosen index in your app and move it with
`Radio::handle` while it has the focus; ↑↓ choose as they move, as radio buttons do.

```rust
use tinsel::app::{Event, Frame, Key, Radio};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut often = 0;
Radio::handle(&mut often, 3, &Event::Key(Key::Down));

let mut frame = Frame::new(12, 3);
frame.render(frame.area(), Radio::new(["daily", "weekly", "monthly"]).selected(often));
assert_eq!(frame.snapshot().plain(), "○ daily\n● weekly\n○ monthly");
```

**Methods**

```rust
pub fn new<S: Into<String>>(options: impl IntoIterator<Item = S>) -> Self
```

These options, the first chosen.

```rust
pub fn selected(mut self, index: usize) -> Self
```

Which option is chosen.

```rust
pub fn focused(mut self, focused: bool) -> Self
```

Whether it has the keys, which lights up the chosen option.

```rust
pub fn handle(selected: &mut usize, len: usize, event: &Event) -> bool
```

Choose another of `len` options in response to an event: ↑↓ (or ←→, or k/j) one
at a time, going round at the ends, Home and End to the first and last. Returns
whether the choice changed.

```rust
pub fn option_at(&self, area: Rect, x: usize, y: usize) -> Option<usize>
```

Which option a click at `x`, `y` lands on, for a radio drawn at `area`.

## Stopwatch

`tinsel::app::Stopwatch` · struct

```rust
pub struct Stopwatch
```

Time counted up while it runs, kept as seconds on the app's clock (`app::time`)
so it carries on counting between frames without the app doing anything. Start and stop
it in `event` and draw it in `view`: it reads
`0:07.3`, large when there's room, and asks for frames only while it's running.

```rust
use tinsel::app::{Frame, Stopwatch};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut watch = Stopwatch::new();
watch.start_at(0.0);
let mut frame = Frame::new(10, 1).at(7.35);
frame.render(frame.area(), &watch);
assert_eq!(frame.snapshot().plain(), "0:07.3");
assert!(frame.wants_redraw());
```

**Methods**

```rust
pub fn new() -> Self
```

A stopwatch at zero, stopped.

```rust
pub fn start(&mut self)
```

Start counting from now, carrying on from wherever it stopped.

```rust
pub fn stop(&mut self)
```

Stop counting, keeping the time so far.

```rust
pub fn toggle(&mut self)
```

Start it if it's stopped and stop it if it's running, as a space bar would.

```rust
pub fn reset(&mut self)
```

Back to zero, stopped.

```rust
pub fn running(&self) -> bool
```

Whether it's counting.

```rust
pub fn elapsed(&self) -> Duration
```

How long it's counted, up to now.

```rust
pub fn start_at(&mut self, now: f64)
```

`start` at `now` seconds on the app's clock, for tests.

```rust
pub fn stop_at(&mut self, now: f64)
```

`stop` at `now` seconds on the app's clock, for tests.

```rust
pub fn toggle_at(&mut self, now: f64)
```

`toggle` at `now` seconds on the app's clock, for tests.

```rust
pub fn seconds_at(&self, now: f64) -> f64
```

Seconds counted by `now` on the app's clock.

## Timer

`tinsel::app::Timer` · struct

```rust
pub struct Timer
```

Time counted down from a length you give it, then done: a `Stopwatch` that knows when
to stop. It reads what's left (`4:59.9`), large when there's room, with a bar under it
emptying as it goes, and turns sage when it's done. Like a stopwatch, it asks for frames
only while it runs, and asks for the one where it finishes, so an app's
`view` sees `done` on time.

```rust
use std::time::Duration;
use tinsel::app::{Frame, Timer};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut tea = Timer::new(Duration::from_secs(180));
tea.start_at(0.0);
let mut frame = Frame::new(10, 1).at(60.0);
frame.render(frame.area(), &tea);
assert_eq!(frame.snapshot().plain(), "2:00.0");
assert!(!tea.done_at(179.9) && tea.done_at(180.0));
```

**Methods**

```rust
pub fn new(length: Duration) -> Self
```

A timer for `length`, stopped at the start.

```rust
pub fn start(&mut self)
```

Start counting down from now, carrying on from wherever it stopped.

```rust
pub fn stop(&mut self)
```

Stop counting down, keeping what's left.

```rust
pub fn toggle(&mut self)
```

Start it if it's stopped and stop it if it's running.

```rust
pub fn reset(&mut self)
```

Back to its whole length, stopped.

```rust
pub fn running(&self) -> bool
```

Whether it's counting down: not once it's done.

```rust
pub fn done(&self) -> bool
```

Whether it's run its whole length.

```rust
pub fn remaining(&self) -> Duration
```

What's left of it, now.

```rust
pub fn start_at(&mut self, now: f64)
```

`start` at `now` seconds on the app's clock, for tests.

```rust
pub fn stop_at(&mut self, now: f64)
```

`stop` at `now` seconds on the app's clock, for tests.

```rust
pub fn done_at(&self, now: f64) -> bool
```

`done` at `now` seconds on the app's clock.

```rust
pub fn remaining_at(&self, now: f64) -> f64
```

Seconds left at `now` on the app's clock.

## Edit

`tinsel::app::Edit` · enum

```rust
pub enum Edit
```

What a key or paste did to a `TextInput`, from `TextInput::edit`.

**Variants**

```rust
Changed,
```

The text changed.

```rust
Moved,
```

Only the cursor moved, or the key was one the box uses that had nothing to do
(Backspace at the start).

```rust
Submitted,
```

Enter was pressed: the text is ready.

```rust
Cancelled,
```

Esc was pressed: whatever it's for is off.

```rust
Ignored,
```

Not something the box uses, or it hasn't focus: the app's to handle.

## History

`tinsel::app::History` · struct

```rust
pub struct History
```

Lines entered before, to go back to with ↑ and ↓ in a `TextInput`: a command line's
history. A line entered again moves to the newest, blank lines aren't kept, and the
oldest go once there are more than its `limit`.

```rust
use tinsel::app::History;

let mut history = History::from(vec!["ls".to_string(), "git status".into()]);
history.push("ls");
assert_eq!(history.entries(), ["git status", "ls"]);
```

**Methods**

```rust
pub fn new() -> Self
```

No lines yet, and no limit.

```rust
pub fn limit(mut self, lines: usize) -> Self
```

Keep only the newest `lines`.

```rust
pub fn push(&mut self, line: &str)
```

Remember a line entered, as the newest.

```rust
pub fn entries(&self) -> &[String]
```

Every line, oldest first.

```rust
pub fn back(&mut self) -> Option<&str>
```

One line further back, or `None` with nothing to go back to: the newest at first,
then older ones, stopping at the oldest.

```rust
pub fn forward(&mut self) -> Option<&str>
```

One line nearer now, or `None` once past the newest, back where it started.

```rust
pub fn is_browsing(&self) -> bool
```

Whether it's partway back through its lines.

```rust
pub fn reset(&mut self)
```

Stop going back through its lines, so the next `back` starts from
the newest again.

## TextInput

`tinsel::app::TextInput` · struct

```rust
pub struct TextInput
```

A box to type into: a filter, a search, a name. Keep one in your app, pass it every
event while it has focus, and read what's typed with `value`.

```rust
use tinsel::app::{Event, Frame, TextInput, Key};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut filter = TextInput::new().prompt("/").placeholder("filter by name");
let mut frame = Frame::new(20, 1);
frame.render(frame.area(), &filter);
assert_eq!(frame.snapshot().plain(), "/ filter by name");

filter.set_focused(true);
for c in "api".chars() {
    filter.handle(&Event::Key(Key::Char(c)));
}
assert_eq!(filter.value(), "api");
```

**Methods**

```rust
pub fn new() -> Self
```

An empty box, without focus.

```rust
pub fn word(mut self, is_word: fn(char) -> bool) -> Self
```

Which characters make up a word, for Ctrl-W and moving a word at a time: anything
but a space unless changed. Deleting a word back takes the spaces before the cursor,
then a run of word characters, or else a run of the others.

```rust
use tinsel::app::{Event, Key, TextInput};

let mut path = TextInput::new().word(|c| c.is_alphanumeric());
path.set_focused(true);
path.set_value("src/app/main");
path.handle(&Event::Key(Key::Ctrl('w')));
assert_eq!(path.value(), "src/app/");
```

```rust
pub fn with_history(mut self, history: History) -> Self
```

Lines entered before, to go back through with ↑ and ↓. Enter adds the line to it.
Going forward past the newest brings back what was being typed.

```rust
pub fn history(&self) -> Option<&History>
```

The lines entered before, if it has a history, with
those entered since: to keep for next time.

```rust
pub fn terminal_cursor(mut self, on: bool) -> Self
```

Show the terminal's own cursor, a bar, where typing goes, rather than lighting up
the character there: it blinks if the terminal's does, and sits where screen readers
look.

```rust
pub fn prompt(mut self, prompt: impl Into<String>) -> Self
```

What sits before the text: `›` unless set. `/` suits a filter.

```rust
pub fn placeholder(mut self, text: impl Into<String>) -> Self
```

Quiet text shown while the box is empty, saying what goes in it.

```rust
pub fn value(&self) -> String
```

What's been typed.

```rust
pub fn set_value(&mut self, value: &str)
```

Replace what's typed, with the cursor at the end.

```rust
pub fn cursor(&self) -> usize
```

Where the cursor is, in characters from the start: 0 before the first, the length
after the last.

```rust
pub fn set_cursor(&mut self, at: usize)
```

Put the cursor before character `at` (counted in characters), or at the end if
there aren't that many.

```rust
use tinsel::app::TextInput;

let mut input = TextInput::new();
input.set_value("helo");
input.set_cursor(3);
input.insert_str("l");
assert_eq!((input.value().as_str(), input.cursor()), ("hello", 4));
```

```rust
pub fn insert_str(&mut self, text: &str)
```

Put text in at the cursor, as if typed, focused or not: line breaks and tabs become
spaces and other control characters are left out, so it stays one line.

```rust
pub fn clear(&mut self)
```

Empty the box.

```rust
pub fn set_focused(&mut self, focused: bool)
```

Whether this is where keys go. Only a focused box takes keys or shows its cursor.

```rust
pub fn is_focused(&self) -> bool
```

Whether the box has focus.

```rust
pub fn handle(&mut self, event: &Event) -> bool
```

Type, delete or move the cursor, if the box has focus and the event is a key it uses:
characters, Backspace and Delete, ←→, Home and End (or Ctrl-A and Ctrl-E), Ctrl-U
and Ctrl-K to clear before or after the cursor, Ctrl-W or Alt-Backspace to delete a
word, and Alt or Ctrl with ←→ to move by words. Pasted text goes in at the cursor, on one line: its line breaks and tabs become spaces.
Returns whether it used the event, so Enter, Esc and Tab are left for the app.

```rust
use tinsel::app::{Event, TextInput, Key};

let mut name = TextInput::new();
name.set_focused(true);
name.set_value("my-ap");
name.handle(&Event::Key(Key::Char('p')));
name.handle(&Event::Key(Key::Home));
name.handle(&Event::Key(Key::Delete));
assert_eq!(name.value(), "y-app");
assert!(!name.handle(&Event::Key(Key::Enter)));
```

```rust
pub fn edit(&mut self, event: &Event) -> Edit
```

Like `handle`, saying what happened: whether the text changed
(to filter again), only the cursor moved, Enter or Esc was pressed, or the event is
the app's. With a history, ↑ and ↓ go back through it,
and Enter adds the line to it.

```rust
use tinsel::app::{Edit, Event, Key, TextInput};

let mut search = TextInput::new();
search.set_focused(true);
assert_eq!(search.edit(&Event::Key(Key::Char('a'))), Edit::Changed);
assert_eq!(search.edit(&Event::Key(Key::Left)), Edit::Moved);
assert_eq!(search.edit(&Event::Key(Key::Enter)), Edit::Submitted);
assert_eq!(search.edit(&Event::Key(Key::Tab)), Edit::Ignored);
```

```rust
pub fn cursor_cell(&self, area: Rect) -> (usize, usize)
```

The column the cursor is in when the box is drawn at `area`, and its row: where
typing goes on the screen.

```rust
use tinsel::app::{Rect, TextInput};

let mut input = TextInput::new();
input.set_value("abc");
assert_eq!(input.cursor_cell(Rect::new(4, 2, 20, 1)), (9, 2));
```

## FilePicker

`tinsel::app::FilePicker` · struct

```rust
pub struct FilePicker
```

A folder's folders and files to move through and pick a file from: folders first, each
file's size beside it, typing to narrow them down. It reads the folder when it opens one,
not as it's drawn, so drawing it costs nothing.

↑↓ (and Page Up/Down, Home, End, Tab) move, Enter or → opens a folder, Enter picks a file,
← or Backspace goes up to the folder above, letters narrow the list and Esc clears them.

```rust
use tinsel::app::{App, Event, FilePicker, Flow, Frame};

struct Open {
    files: FilePicker,
    picked: Option<std::path::PathBuf>,
}

impl App for Open {
    fn view(&self, frame: &mut Frame) {
        frame.render(frame.area(), &self.files);
    }

    fn event(&mut self, event: &Event) -> Flow {
        self.picked = self.files.handle(event);
        if self.picked.is_some() { Flow::Quit } else { Flow::Continue }
    }
}

let open = tinsel::app::run(Open { files: FilePicker::new("."), picked: None })?;
println!("{:?}", open.picked);
```

**Methods**

```rust
pub fn new(dir: impl Into<PathBuf>) -> Self
```

A picker opened on `dir`. If it can't be read, the picker says why where the files
would be.

```rust
pub fn hidden(mut self, show: bool) -> Self
```

Whether to show files and folders whose names start with a dot. Hidden unless this
says otherwise.

```rust
pub fn dir(&self) -> &Path
```

The folder open now.

```rust
pub fn query(&self) -> &str
```

What's been typed to narrow the list down.

```rust
pub fn selected(&self) -> Option<PathBuf>
```

The folder or file the cursor is on, if there's anything to be on.

```rust
pub fn open(&mut self, dir: impl Into<PathBuf>)
```

Open `dir`, leaving the cursor on the first thing in it.

```rust
pub fn handle(&mut self, event: &Event) -> Option<PathBuf>
```

Move through the folders in response to an event. Returns the file picked with
Enter, if one was.

## Focus

`tinsel::app::Focus` · struct

```rust
pub struct Focus<T>
```

Which of the parts of an app has the keys: its panels, or the fields of a form. Name the
parts however suits you (an enum is usual), in the order Tab goes through them. Tab and
Shift-Tab move along, going round at either end, and `is` says whether a
part should draw itself focused and take the keys.

```rust
use tinsel::app::{Event, Focus, Key};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part { Search, Results, Preview }

let mut focus = Focus::new([Part::Search, Part::Results, Part::Preview]);
assert!(focus.is(Part::Search));
focus.handle(&Event::Key(Key::Tab));
assert_eq!(focus.current(), Part::Results);
focus.handle(&Event::Key(Key::BackTab));
focus.handle(&Event::Key(Key::BackTab));
assert_eq!(focus.current(), Part::Preview);
```

**Methods**

```rust
pub fn new(parts: impl IntoIterator<Item = T>) -> Self
```

The parts in Tab's order, the first focused.

**Panics**

With no parts, as something always has the focus.

```rust
pub fn current(&self) -> T
```

The part with the focus.

```rust
pub fn is(&self, part: T) -> bool
```

Whether `part` has the focus.

```rust
pub fn set(&mut self, part: T) -> bool
```

Give `part` the focus, as a click on it would. Returns whether it's one of the parts.

```rust
pub fn next(&mut self)
```

On to the next part, back to the first after the last.

```rust
pub fn prev(&mut self)
```

Back to the part before, round to the last from the first.

```rust
pub fn handle(&mut self, event: &Event) -> bool
```

Move the focus in response to an event: Tab on, Shift-Tab back. Returns whether it
moved, so the part that has the keys can take any other event.

## CursorShape

`tinsel::app::CursorShape` · enum

```rust
pub enum CursorShape
```

How the terminal's own cursor looks, when a frame shows it with
`set_cursor`.

**Variants**

```rust
Block,
```

A solid block over the cell, for moving around.

```rust
Bar,
```

A thin bar before the cell, for typing.

```rust
Underline,
```

A line under the cell, for replacing what's there.

## Frame

`tinsel::app::Frame` · struct

```rust
pub struct Frame
```

What one frame of an `App` looks like. `App::view`
is handed an empty one and fills it with `render`.

```rust
use tinsel::app::{Frame, Panel};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(20, 3);
frame.render(frame.area(), Panel::new("hi").body("hello"));
assert_eq!(frame.snapshot().plain(), "╭─ hi ─────────────╮\n│ hello            │\n╰──────────────────╯");
```

**Methods**

```rust
pub fn new(width: usize, height: usize) -> Self
```

An empty frame `width` columns by `height` rows. Apps are given theirs; this is for
tests and for drawing widgets on their own.

```rust
pub fn image(&mut self, area: Rect, image: &crate::image::Image)
```

Shows `image` in `area`, as big as fits without stretching it or making it bigger than
it is, in the middle, if the terminal can show it at full resolution; see
`image::support`. It sits above the text, so nothing should
be drawn under it that's meant to be seen.

```rust
pub fn images(&self) -> &[(Rect, crate::image::Image)]
```

The images this frame shows, and the areas they were given.

```rust
pub fn at(mut self, seconds: f64) -> Self
```

The frame as it is `seconds` after the app started, for testing anything animated.

```rust
use tinsel::app::{Frame, Panel};

let draw = |t| {
    let mut frame = Frame::new(12, 3).at(t);
    frame.render(frame.area(), Panel::new("hi").focused(true));
    frame.snapshot()
};
assert_eq!(draw(0.0).plain(), draw(1.0).plain());   // the same text…
```

```rust
pub fn ambient_at(mut self, seconds: f64) -> Self
```

The frame with its ambient clock reading `seconds`, whatever
`at` set: for testing how ambient animation looks after time in the
background, or holding it still while checking something else move.

```rust
use tinsel::app::Frame;

let frame = Frame::new(4, 1).at(9.0).ambient_at(0.0);
assert_eq!((frame.time(), frame.ambient_time()), (9.0, 0.0));
```

```rust
pub fn area(&self) -> Rect
```

The whole screen.

```rust
pub fn time(&self) -> f64
```

Seconds since the app started, for anything animated: pass it to
`Spinner::frame`, `anim::shimmer` and friends.

```rust
pub fn ambient_time(&self) -> f64
```

Seconds on the ambient clock, for animation that only decorates (twinkling stars, a
light running round a border): the app's clock, standing still while the terminal is
in the background. Ambient animation pauses then, as `animate_fps`
says, and this clock lets it carry on from where it was when focus comes back rather
than jumping ahead. The same as `time` until focus first goes.

```rust
use tinsel::app::Frame;

assert_eq!(Frame::new(4, 1).at(2.5).ambient_time(), 2.5);
```

```rust
pub fn animate(&mut self)
```

Ask for the next frame as soon as the app's `fps` allows, because
something is moving: a glide, a scroll, a dialog rising into place. Ask in every frame
for as long as it moves; once a frame stops asking, the app waits for the next key.
Motion carries on while the terminal is in the background, so whatever is moving can
finish.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(4, 1);
assert!(!frame.wants_redraw());
frame.animate();
assert!(frame.wants_redraw());
```

```rust
pub fn animate_fps(&mut self, fps: u32)
```

Ask for another frame `fps` times a second, for ambient animation: something that
drifts or twinkles while nothing else happens, which needn't be as smooth as motion.
It pauses while the terminal reports it's in the background
(`Event::Focus`) and carries on when focus comes back; time it
with `ambient_time` so it doesn't jump then. The fastest rate
asked for in a frame wins, and it's never faster than the app's
`fps`.

```rust
pub fn redraw_in(&mut self, seconds: f64)
```

Ask to be drawn again `seconds` from this frame's `time`, whether
anything happens or not: for something that changes on its own, like a countdown.
Unlike `animate_fps`, it comes even while the terminal is in the
background. The earliest moment asked for in a frame wins.

```rust
pub fn redraw_at(&mut self, seconds: f64)
```

Ask to be drawn again at `seconds` on the app's clock (the clock of
`time`), whether anything happens or not: a clock on the screen asks
for the start of the next minute. Like `redraw_in`, it comes even
while the terminal is in the background.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(5, 1).at(61.5);
// the next whole minute
frame.redraw_at((frame.time() / 60.0).floor() * 60.0 + 60.0);
assert!(frame.wants_redraw());
```

```rust
pub fn wants_redraw(&self) -> bool
```

Whether anything drawn in this frame asked for another one, with
`animate`, `animate_fps`,
`redraw_in` or `redraw_at`: for tests that
check an app rests when nothing changes.

```rust
pub fn render(&mut self, area: Rect, widget: impl Widget)
```

Draw a widget into part of the screen. Anything that doesn't fit is cut off.

```rust
pub fn print(&mut self, area: Rect, row: usize, text: &str) -> usize
```

Write one line of styled text into row `row` of `area`, cut off at its right edge.
Returns how many columns it took.

```rust
pub fn print_from(&mut self, area: Rect, row: usize, text: &str, skip: usize) -> usize
```

Like `print`, with the text's first `skip` columns left off: for
anything scrolled sideways. Half of a wide character left showing is a space.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(6, 1);
frame.print_from(frame.area(), 0, "a long line", 2);
assert_eq!(frame.snapshot().plain(), "long l");
```

```rust
pub fn print_right(&mut self, area: Rect, row: usize, text: &str) -> usize
```

Like `print`, against the right edge of `area` instead of the left.
Text too wide for it loses its start, so its end still meets the edge. Returns how
many columns it took.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(10, 1);
frame.print_right(frame.area(), 0, "12:04");
assert_eq!(frame.snapshot().plain(), "     12:04");
```

```rust
pub fn print_center(&mut self, area: Rect, row: usize, text: &str) -> usize
```

Like `print`, in the middle of `area`'s row, a column nearer the left
when it can't be exactly. Text too wide for it is cut off at the right. Returns how
many columns it took.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(9, 1);
frame.print_center(frame.area(), 0, "tvim");
assert_eq!(frame.snapshot().plain(), "  tvim");
```

```rust
pub fn print_spans(&mut self, area: Rect, row: usize, spans: &Spans<'_>) -> usize
```

`print` for `Spans`: each piece in its own pen, without escape codes
to write and read back. Returns how many columns it took.

```rust
pub fn print_spans_from(&mut self, area: Rect, row: usize, spans: &Spans<'_>, mut skip: usize) -> usize
```

`print_from` for `Spans`: the first `skip` columns left out,
for scrolling sideways.

```rust
pub fn print_in(&mut self, area: Rect, row: usize, text: &str, pen: Pen) -> usize
```

`print` of `text` in `pen`: quicker than printing it painted, as
there are no escape codes to read back. Returns how many columns it took.

```rust
pub fn put(&mut self, x: usize, y: usize, ch: char, pen: Pen)
```

One character in `pen` at column `x` of row `y`, for widgets drawn a cell at a time.
A wide character takes the cell after it too; off the frame, nothing's drawn.

```rust
pub fn lines(&mut self, area: Rect, block: &Block)
```

Write each line of a block into `area`, one per row, from the top.

```rust
pub fn set_cursor(&mut self, x: usize, y: usize, shape: CursorShape)
```

Show the terminal's cursor at column `x` of row `y`, counted from 0 at the top left, in
the given shape. Frames hide it unless this is called, or if the place is off the screen.

```rust
use tinsel::app::{CursorShape, Frame};

let mut frame = Frame::new(10, 2);
frame.set_cursor(3, 1, CursorShape::Bar);
let at = frame.cursor().unwrap();
assert_eq!((at.x, at.y, at.shape), (3, 1, CursorShape::Bar));
frame.set_cursor(10, 1, CursorShape::Bar);
assert_eq!(frame.cursor(), None);
```

```rust
pub fn cursor(&self) -> Option<TerminalCursor>
```

Where the terminal's cursor shows, and how, if `set_cursor` put
it on the screen.

```rust
pub fn clear(&mut self, area: Rect)
```

Blank out part of the screen, so whatever's drawn there next sits on nothing (or on
the frame's `background`, if it has one).

```rust
pub fn set_background(&mut self, rgb: Rgb)
```

Paint the whole frame in this colour instead of the terminal's. Tinted cells keep their
tint, `clear` goes back to it and `fade` fades towards it.
The terminal's window padding around the frame takes it too, as
`set_window_color` would, unless that says otherwise.
Call it first in `App::view`. Without colour it does nothing.

```rust
use tinsel::Rgb;
use tinsel::app::Frame;

let mut frame = Frame::new(4, 1);
frame.set_background(Rgb(30, 20, 30));
assert_eq!(frame.background().is_some(), tinsel::color_mode() != tinsel::ColorMode::None);
```

```rust
pub fn background(&self) -> Option<Rgb>
```

The colour `set_background` painted the frame, as drawn.

```rust
pub fn set_cursor_color(&mut self, rgb: Rgb)
```

Colour the terminal's cursor, where the terminal allows it. It goes back to the
terminal's own when the app ends.

```rust
use tinsel::Rgb;
use tinsel::app::{CursorShape, Frame};

let mut frame = Frame::new(4, 1);
frame.set_cursor(0, 0, CursorShape::Bar);
frame.set_cursor_color(Rgb(140, 200, 160));
```

```rust
pub fn set_window_color(&mut self, rgb: Rgb)
```

Colour the terminal's own background, where the terminal allows it: what shows in its
window padding around the frame, so bars at the edges can run into it. It's sent again
shortly after the app starts and whenever the terminal regains focus, for terminals
that lose it, and goes back to the terminal's own when the app ends.

```rust
use tinsel::Rgb;
use tinsel::app::Frame;

let mut frame = Frame::new(4, 1);
frame.set_window_color(Rgb(30, 20, 30));
```

```rust
pub fn transparent(&mut self, area: Rect)
```

Let the terminal's own background show behind part of the screen, keeping whatever's
written there: for an edge that should meet the terminal's window padding, which is
drawn in that colour and not the frame's `background`.

```rust
use tinsel::Rgb;
use tinsel::app::Frame;

let mut frame = Frame::new(4, 1);
frame.set_background(Rgb(30, 20, 30));
frame.transparent(frame.area());
frame.print(frame.area(), 0, "edge");
assert_eq!(frame.snapshot().plain(), "edge");
```

```rust
pub fn tint(&mut self, area: Rect, bg: Rgb)
```

Paint the cells behind part of the screen, keeping whatever's written there.

```rust
pub fn fade(&mut self, area: Rect)
```

Fade part of the screen into the background, so whatever's drawn on top of it (a
`Modal`, say) stands out, by mixing every colour towards the
background; `dim` is the terminal's own faint text instead. Without
colour it's left as it is.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(10, 1);
frame.print(frame.area(), 0, "behind");
frame.fade(frame.area());
assert_eq!(frame.snapshot().plain(), "behind");
```

```rust
pub fn fade_by(&mut self, area: Rect, amount: f32)
```

Like `fade`, as far as `amount` says: 0 leaves it alone and 1 is the
same as `fade`. For something that's only a little out of the way, or a fade.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(10, 1);
frame.print(frame.area(), 0, "aside");
frame.fade_by(frame.area(), 0.3);
assert_eq!(frame.snapshot().plain(), "aside");
```

```rust
pub fn shadow(&mut self, of: Rect)
```

The soft shadow a box at `of` casts, below it and to its right, as a
`Modal` has: what's there stays, faded, rather than being blanked out.
On a dark background that's all (a block of near-black over the terminal's own
background reads as a hole, not a shadow); on a light one the cells also turn a pale
grey, which is what a shadow on paper looks like.

```rust
use tinsel::app::{Frame, Rect};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(10, 4);
frame.print(frame.area(), 3, "under");
frame.shadow(Rect::new(0, 0, 6, 3));
assert_eq!(frame.snapshot().plain().lines().last(), Some("under"));
```

```rust
pub fn modal(&mut self, modal: &super::Modal<'_>) -> Rect
```

Draw a `Modal` over the whole screen and give back where what's
inside it goes, so it can be drawn there: inside the border of a
`Panel` it holds, say.

```rust
use tinsel::app::{Frame, Modal, Panel, Rect};

let mut frame = Frame::new(30, 10);
let inner = frame.modal(&Modal::new(Panel::new("pick")).at(Rect::new(5, 2, 20, 6)));
assert_eq!(inner, Rect::new(7, 3, 16, 4));
frame.print(inner, 0, "› first");
```

```rust
pub fn hline(&mut self, x: usize, y: usize, width: usize, color: Rgb)
```

A line `width` columns long from column `x` of row `y`, in `color`. Where it meets
or crosses a line already drawn (a panel's border, another rule) the two join up,
`├` or `┼`, rather than one cutting the other.

```rust
use tinsel::app::{Frame, Panel};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(8, 4);
frame.render(frame.area(), Panel::new(""));
frame.hline(0, 2, 8, tinsel::palette::LINE);
assert_eq!(frame.snapshot().plain().lines().nth(2), Some("├──────┤"));
```

```rust
pub fn vline(&mut self, x: usize, y: usize, height: usize, color: Rgb)
```

A line `height` rows tall from row `y` of column `x`, in `color`, joining up with
lines already drawn as `hline` does: a column rule drawn from one
row rule to another meets them with `┬` and `┴`.

```rust
use tinsel::app::Frame;

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(5, 3);
frame.hline(0, 0, 5, tinsel::palette::LINE);
frame.hline(0, 2, 5, tinsel::palette::LINE);
frame.vline(2, 0, 3, tinsel::palette::LINE);
assert_eq!(frame.snapshot().plain(), "──┬──\n  │\n──┴──");
```

```rust
pub fn fade_outside(&mut self, keep: Rect)
```

`fade` everything but `keep`, so it's what the eye goes to: a
column of text while the rest of the screen falls away.

```rust
use tinsel::app::{Frame, Rect};

let mut frame = Frame::new(10, 3);
frame.fade_outside(Rect::new(2, 1, 4, 1));
```

```rust
pub fn snapshot(&self) -> Block
```

The frame as text, a line per row, trailing blanks trimmed. `.plain()` it in tests.

```rust
pub fn html(&self) -> String
```

The frame as a web page that looks just like the terminal: a `<pre>` on tinsel's
background for the `theme` in use, and each run of cells in the same
style a `<span>` with its colours and its bold, dim, italic, underline or reverse. For
screenshots in a README, or to see how something looks without a terminal. The colours
are the ones the frame was drawn with, so draw it in colour (see
`set_color_mode`) to see them. `html_pre`
is just the `<pre>`, to put in a page of your own.

It keeps to the grid a terminal does, in any monospace font: lines and blocks
(`─│╭╮├┼━▁▄█░`) are drawn rather than left to the font, so they join across cells and
rows, and other symbols a font may lack, like a spinner's `✧`, are each held to their
cell, so one borrowed from another font can't push the rest of its row along. The
characters stay in the page, so copying it gives the text back.

```rust
use tinsel::app::{Frame, Panel};

let mut frame = Frame::new(20, 3);
frame.render(frame.area(), Panel::new("hi").body("1 < 2"));
let page = frame.html();
assert!(page.starts_with("<!DOCTYPE html>") && page.contains("1 &lt; 2"));
// std::fs::write("screenshot.html", page)?;
```

```rust
pub fn html_pre(&self) -> String
```

The frame as a `<pre>` element, styled inline so it can go anywhere in a page. See
`html`.

```rust
use tinsel::app::Frame;

let mut frame = Frame::new(4, 1);
frame.print(frame.area(), 0, "a&b");
let pre = frame.html_pre();
assert!(pre.starts_with("<pre style=") && pre.ends_with("a&amp;b </pre>"));
```

## Pen

`tinsel::app::Pen` · struct

```rust
pub struct Pen(Style)
```

A style to draw with straight into a frame's cells, for widgets of your own: what
`paint`, `paint_on` and `bold` would
make, without escape codes for the frame to read back. tinsel's own widgets draw with
these, and it's the quickest way to draw: give one to `Frame::print_in` or
`Frame::put`, or build a line from several with `Spans`.

A pen is worked out for the colour mode in use when it's made, so make them as you draw
rather than keeping them from one run to the next.

```rust
use tinsel::app::{Frame, Pen};
use tinsel::palette;

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(12, 1);
let title = Pen::fg(palette::ROSE).bold();
frame.print_in(frame.area(), 0, "deploys", title);
frame.put(10, 0, '✓', Pen::fg(palette::SAGE));
assert_eq!(frame.snapshot().plain(), "deploys   ✓");
```

**Methods**

```rust
pub const PLAIN: Pen = Pen(Style {
        fg: Ink::Default,
        bg: Ink::Default,
        attrs: 0,
    })
```

No style: text as given, keeping any escape codes it contains.

```rust
pub fn fg(rgb: Rgb) -> Pen
```

Text in `rgb`.

```rust
pub fn on(self, rgb: Rgb) -> Pen
```

This, on a background of `rgb`.

```rust
pub fn bold(self) -> Pen
```

This, bold.

```rust
pub fn dim(self) -> Pen
```

This, dimmed.

```rust
pub fn italic(self) -> Pen
```

This, in italics.

```rust
pub fn underline(self) -> Pen
```

This, underlined.

```rust
pub fn reverse(self) -> Pen
```

This, with its colours swapped.

## Spans

`tinsel::app::Spans` · struct

```rust
pub struct Spans<'a>
```

Pieces of a line, each in a `Pen` of its own, built up as a `Line` is
and drawn with `Frame::print_spans`. Text can be borrowed or owned.

```rust
use tinsel::app::{Frame, Pen, Spans};
use tinsel::palette;

tinsel::set_color_mode(tinsel::ColorMode::None);
let line = Spans::new()
    .paint(palette::SAGE, "● ")
    .push(Pen::fg(palette::TEXT).bold(), "api")
    .paint(palette::MUTED, format!("  {} ms", 42));
let mut frame = Frame::new(14, 1);
frame.print_spans(frame.area(), 0, &line);
assert_eq!(frame.snapshot().plain(), "● api  42 ms");
assert_eq!(line.width(), 12);
```

**Methods**

```rust
pub fn new() -> Self
```

Nothing yet.

```rust
pub fn push(mut self, pen: Pen, text: impl Into<std::borrow::Cow<'a, str>>) -> Self
```

Add text in a pen.

```rust
pub fn paint(self, rgb: Rgb, text: impl Into<std::borrow::Cow<'a, str>>) -> Self
```

Add text in `rgb`, as `Line::push` does.

```rust
pub fn raw(self, text: impl Into<std::borrow::Cow<'a, str>>) -> Self
```

Add text that brings its own style, if any: something already painted, say.

```rust
pub fn append(mut self, other: Spans<'a>) -> Self
```

Add another's pieces to the end of this.

```rust
pub fn width(&self) -> usize
```

How many columns it takes.

## TerminalCursor

`tinsel::app::TerminalCursor` · struct

```rust
pub struct TerminalCursor
```

Where a frame shows the terminal's cursor, and how: from `Frame::cursor`.

**Fields**

```rust
pub x: usize,
```

The column, from 0 at the left.

```rust
pub y: usize,
```

The row, from 0 at the top.

```rust
pub shape: CursorShape,
```

Its shape.

## Grid

`tinsel::app::Grid` · struct

```rust
pub struct Grid<'a>
```

A `Table` with a cursor: rows to move through with ↑↓, the chosen one lit with a bar
and a soft band, scrolling down to keep it in view and sideways when the table is wider
than its area, the header always on top. Cells are lined up exactly as a printed
`Table` lines them up: numbers right, words left, styled cells fine. Rows can be
gathered under `heading`s.

```rust
use tinsel::app::{GridState, Frame, Grid};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut cursor = GridState::new();
cursor.select(1);
let grid = Grid::new(["service", "pods"])
    .row(["api", "12"])
    .row(["worker", "3"])
    .state(&cursor);
let mut frame = Frame::new(20, 4);
frame.render(frame.area(), grid);
assert_eq!(frame.snapshot().plain(), "  service   pods\n  ┈┈┈┈┈┈┈┈┈┈┈┈┈┈\n  api         12\n› worker       3");
```

**Methods**

```rust
pub fn new<S: Into<String>>(headers: impl IntoIterator<Item = S>) -> Self
```

A grid with these column headers.

```rust
pub fn fill(mut self, column: usize) -> Self
```

Give `column` whatever width the grid has to spare, so the grid fills its area
instead of leaving a gap at the right. Longer cells there are cut only when the
area is too narrow.

```rust
pub fn row<S: Into<String>>(mut self, cells: impl IntoIterator<Item = S>) -> Self
```

Add a row of cells. Styled cells (`badge`s, coloured dots) are fine.
A row is one line: a cell's lines are joined with spaces, and its tabs reach the next
stop of 8. As with `Table::row`, debug builds stop at a row with more cells than
headers.

```rust
pub fn heading(mut self, text: impl Into<String>) -> Self
```

Start a group: a heading drawn on its own line above the rows added after it, up to
the next heading. Headings aren't rows: the cursor, `row_at` and
`GridState::handle`'s `len` count only the rows, so row 0 is the first row under the
first heading, and moving steps over headings. Scrolling up to a group's first rows
brings its heading into view too.

```rust
use tinsel::app::{GridState, Frame, Grid};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut cursor = GridState::new();
cursor.select(1);
let grid = Grid::new(["service", "pods"])
    .heading("frontend")
    .row(["web", "4"])
    .heading("backend")
    .row(["api", "12"])
    .state(&cursor);
let mut frame = Frame::new(20, 6);
frame.render(frame.area(), grid);
assert_eq!(
    frame.snapshot().plain(),
    "  service   pods\n  ┈┈┈┈┈┈┈┈┈┈┈┈┈┈\n  frontend\n  web          4\n  backend\n› api         12"
);
```

```rust
pub fn align(mut self, column: usize, align: Align) -> Self
```

Override the automatic alignment of one column.

```rust
pub fn max_width(mut self, column: usize, cols: usize) -> Self
```

Cut cells in a column to at most `cols` wide, ending in `…`.

```rust
pub fn state(mut self, state: &'a GridState) -> Self
```

Where the cursor is and how far it's scrolled. Without one, nothing is chosen and the
grid starts at the top.

```rust
pub fn focused(mut self, focused: bool) -> Self
```

Whether keys go to this grid. When they don't, the cursor row stays marked, but
quietly. Focused unless set.

```rust
pub fn striped(mut self) -> Self
```

Tint every other row faintly, to help the eye along wide rows.

```rust
pub fn blank_cells(mut self) -> Self
```

Leave empty cells blank, instead of marking each with a muted `·`
(see `Table::blank_cells`).

```rust
pub fn sorted(mut self, column: usize) -> Self
```

Mark `column` as the one the rows are sorted by, smallest first: `▲` beside its
header. Sort the rows yourself, so the cursor's row is the one you think it is.

```rust
pub fn sorted_desc(mut self, column: usize) -> Self
```

Like `sorted`, largest first: `▼`.

```rust
pub fn loading(mut self, loading: bool) -> Self
```

Show that the rows are still on their way: shimmering placeholder rows under the
header, and a spinner.

```rust
pub fn error(mut self, message: impl Into<String>) -> Self
```

Show that the rows couldn't be loaded, instead of any rows.

```rust
pub fn empty(mut self, message: impl Into<String>) -> Self
```

What to say when there are no rows. "nothing here yet" unless set.

```rust
pub fn row_at(&self, area: Rect, x: usize, y: usize) -> Option<usize>
```

Which row is at `x`, `y`, if the grid is drawn at `area`: for clicks.

## GridState

`tinsel::app::GridState` · struct

```rust
pub struct GridState
```

Where the cursor row is in a `Grid`, and how far it's scrolled: the grid's state, as
opposed to the terminal's cursor. Keep one in your app for
each grid, move it in `event`, and hand it to the grid in
`view`.

```rust
use tinsel::app::{GridState, Event, Key};

let mut cursor = GridState::new();
cursor.handle(3, &Event::Key(Key::Down));
cursor.handle(3, &Event::Key(Key::End));
assert_eq!(cursor.row(), 2);
```

**Methods**

```rust
pub fn new() -> Self
```

A cursor on the first row, scrolled to the left edge.

```rust
pub fn row(&self) -> usize
```

The row the cursor is on, counted from 0.

```rust
pub fn select(&mut self, row: usize)
```

Put the cursor on `row`.

```rust
pub fn keymap(mut self, keymap: Keymap) -> Self
```

Which keys move the cursor: vim's j/k and g/G as well as the arrows unless this says
`Keymap::Arrows`.

```rust
pub fn handle(&mut self, len: usize, event: &Event) -> bool
```

Move the cursor through `len` rows in response to an event, as
`navigate` would with this state's `keymap`.
Returns whether it moved.

```rust
pub fn column(&self) -> usize
```

The first column showing, when the grid is scrolled sideways.

```rust
pub fn scroll_right(&mut self) -> bool
```

Scroll one column to the right, if anything's cut off there. Returns whether it moved.

```rust
use tinsel::app::{GridState, Frame, Grid};

let mut cursor = GridState::new();
let grid = |c| Grid::new(["name", "env", "owner"]).row(["api", "production", "platform"]).state(c);
let mut frame = Frame::new(16, 3);
frame.render(frame.area(), grid(&cursor));
assert!(cursor.scroll_right());
```

```rust
pub fn scroll_left(&mut self) -> bool
```

Scroll one column back to the left. Returns whether it moved, so a key that scrolls
can do something else (move to another panel, say) once it's at the edge.

## Key

`tinsel::app::Key` · enum

```rust
pub enum Key
```

A key someone pressed.

Keys pressed on their own are their own variants, so `Key::Up`, `Key::Char('x')` and
`Key::Ctrl('r')` match as you'd expect. For a shortcut held with modifiers, match on
`Key::unmodified`, which key, and `Key::mods`, what was held with it, rather than on
the variant it comes as.

```rust
use tinsel::app::{Key, Mods};

fn shortcut(key: Key) -> Option<&'static str> {
    match (key.unmodified(), key.mods()) {
        (Key::Left, m) if m == Mods::CTRL => Some("back a word"),
        (Key::Tab, m) if m == Mods::SHIFT => Some("previous field"),
        (Key::Char('x'), m) if m == Mods::CTRL | Mods::ALT => Some("cut"),
        _ => None,
    }
}

assert_eq!(shortcut(Key::BackTab), Some("previous field"));
```

Underneath, a key held with modifiers comes as one of these:

- Alt (Option on a Mac, where the terminal sends it as Meta) and a character is
  `Key::Alt`: `Key::Alt('b')`.
- Any other key held with Shift, Alt or Ctrl is `Key::Mod`, the modifiers and the key:
  Ctrl-← is `Key::Mod(Mods::CTRL, NamedKey::Left)`, Shift-Alt-↑ is
  `Key::Mod(Mods::SHIFT | Mods::ALT, NamedKey::Up)`. Shift-Tab stays `Key::BackTab`.
- A character held with modifiers that have no variant of their own, Ctrl-Shift-a,
  Ctrl-Alt-x or Ctrl-1, is `Key::Chord`. Only terminals that speak the kitty keyboard
  protocol (kitty, Ghostty, WezTerm, foot, iTerm2, Alacritty) send these, and in those an
  app also hears Ctrl-I, Ctrl-M and Ctrl-[ as themselves rather than Tab, Enter and Esc.

```rust
use tinsel::app::{Key, Mods, NamedKey};

let key = Key::Mod(Mods::CTRL, NamedKey::Left);
assert!(matches!(key, Key::Mod(m, NamedKey::Left) if m.ctrl()));
assert_eq!(key.unmodified(), Key::Left);
assert_eq!(Key::modified(NamedKey::Up, Mods::NONE), Key::Up);
```

**Variants**

```rust
Char(char),
```

A printable character, space included.

```rust
Ctrl(char),
```

Ctrl and a letter, as the lowercase letter. Ctrl-C is `Ctrl('c')`.

```rust
Alt(char),
```

Alt (or Meta, or Option) and a character, as typed: Alt-Shift-x is `Alt('X')`.

```rust
Enter,
```

Return.

```rust
Tab,
```

Tab.

```rust
BackTab,
```

Shift-Tab.

```rust
Backspace,
```

Backspace.

```rust
Delete,
```

Forward delete.

```rust
Esc,
```

Escape, on its own.

```rust
Up,
```

↑

```rust
Down,
```

↓

```rust
Left,
```

←

```rust
Right,
```

→

```rust
Home,
```

Home.

```rust
End,
```

End.

```rust
PageUp,
```

Page Up.

```rust
PageDown,
```

Page Down.

```rust
F(u8),
```

A function key, F1 to F24.

```rust
Mod(Mods, NamedKey),
```

A key that isn't a character, held with modifiers (never `Mods::NONE`).

```rust
Chord(Mods, char),
```

A character held with modifiers that `Key::Ctrl` and `Key::Alt` don't cover:
Ctrl-Shift-a is `Chord(Mods::CTRL | Mods::SHIFT, 'a')`, a letter always lowercase.
Only some terminals can send these (see `Key`).

**Methods**

```rust
pub fn parse_sequence(text: &str) -> Vec<Key>
```

Keys written one after another in vim's notation, as a mapping or a macro would be:
`dw<Esc>` is d, w and Esc. A `<` that doesn't start a key's name is the character.

```rust
use tinsel::app::Key;

assert_eq!(Key::parse_sequence("i<C-r>"), [Key::Char('i'), Key::Ctrl('r')]);
assert_eq!(Key::parse_sequence("a<b"), [Key::Char('a'), Key::Char('<'), Key::Char('b')]);
```

```rust
pub fn symbol(self) -> String
```

The key as the symbols a Mac's menus use, for showing which key does what: `⌃A`,
`⌥X`, `⇧⇥`, `⏎`, `⎋`, `↑`, and a character as itself (space as `␣`).

```rust
use tinsel::app::{Key, Mods, NamedKey};

assert_eq!(Key::Ctrl('a').symbol(), "⌃A");
assert_eq!(Key::Esc.symbol(), "⎋");
assert_eq!(Key::Mod(Mods::CTRL | Mods::SHIFT, NamedKey::Up).symbol(), "⌃⇧↑");
```

```rust
pub fn modified(key: NamedKey, mods: Mods) -> Key
```

`key` held with `mods`, as the terminal would send it: the plain variant with no
modifiers, `Key::BackTab` for Shift-Tab, and `Key::Mod` otherwise.

```rust
pub fn mods(self) -> Mods
```

The modifiers held with this key: Ctrl for `Key::Ctrl`, Alt for `Key::Alt`,
Shift for `Key::BackTab`, none for the rest.

```rust
pub fn unmodified(self) -> Key
```

The key without its modifiers: Ctrl-← is ←, Alt-b and Ctrl-B are `Char('b')`,
Shift-Tab is Tab.

## Mods

`tinsel::app::Mods` · struct

```rust
pub struct Mods(u8)
```

Which of Shift, Alt and Ctrl were held, for `Key::Mod` and
`Mouse::mods`. Combine them with `|`; the constants work in
patterns too.

```rust
use tinsel::app::Mods;

let held = Mods::CTRL | Mods::SHIFT;
assert!(held.ctrl() && held.shift() && !held.alt());
assert!(held.contains(Mods::CTRL));
```

**Methods**

```rust
pub const NONE: Mods = Mods(0)
```

Nothing held.

```rust
pub const SHIFT: Mods = Mods(1)
```

Shift.

```rust
pub const ALT: Mods = Mods(2)
```

Alt, Meta or Option: terminals don't tell them apart.

```rust
pub const CTRL: Mods = Mods(4)
```

Ctrl.

```rust
pub fn shift(self) -> bool
```

Whether Shift was held.

```rust
pub fn alt(self) -> bool
```

Whether Alt was held.

```rust
pub fn ctrl(self) -> bool
```

Whether Ctrl was held.

```rust
pub fn contains(self, other: Mods) -> bool
```

Whether everything in `other` was held.

```rust
pub fn is_empty(self) -> bool
```

Whether nothing was held.

## Mouse

`tinsel::app::Mouse` · struct

```rust
pub struct Mouse
```

A mouse event, at a cell counted from 0 at the top left. Check which panel it landed in
with `Rect::contains`.

**Fields**

```rust
pub kind: MouseKind,
```

What happened.

```rust
pub x: usize,
```

The column.

```rust
pub y: usize,
```

The row.

```rust
pub mods: Mods,
```

Which of Shift, Alt and Ctrl were held, where the terminal says (many keep
Shift-click for selecting text themselves).

**Methods**

```rust
pub fn new(kind: MouseKind, x: usize, y: usize) -> Self
```

A mouse event of this kind at column `x` and row `y`, with nothing held, as a test
might send one.

## MouseKind

`tinsel::app::MouseKind` · enum

```rust
pub enum MouseKind
```

What the mouse did. Only reported when `App::mouse` says so.

**Variants**

```rust
Click,
```

A left click.

```rust
MiddleClick,
```

A middle click (the wheel pressed).

```rust
RightClick,
```

A right click.

```rust
Release,
```

A button released.

```rust
Drag,
```

The mouse moved with a button held down.

```rust
ScrollUp,
```

The wheel, rolled up.

```rust
ScrollDown,
```

The wheel, rolled down.

## NamedKey

`tinsel::app::NamedKey` · enum

```rust
pub enum NamedKey
```

Keys that aren't characters, for `Key::Mod`.

**Variants**

```rust
Enter,
```

Return.

```rust
Tab,
```

Tab.

```rust
Backspace,
```

Backspace.

```rust
Delete,
```

Forward delete.

```rust
Up,
```

↑

```rust
Down,
```

↓

```rust
Left,
```

←

```rust
Right,
```

→

```rust
Home,
```

Home.

```rust
End,
```

End.

```rust
PageUp,
```

Page Up.

```rust
PageDown,
```

Page Down.

```rust
F(u8),
```

A function key, F1 to F24.

## Job

`tinsel::app::Job` · struct

```rust
pub struct Job<T>
```

Slow work (running a command, reading a big file, asking a server) done on another
thread, so the app keeps drawing meanwhile. When the work is done the app is sent an
`Event::Wake`, and `poll` hands the result over.

To start the work again, make a new job in the old one's place: whatever the old one
finds is dropped with it, so a stale answer never turns up after a newer one.

```rust
use tinsel::app::{self, App, Event, Flow, Frame, Job};

struct Status {
    job: Option<Job<String>>,
    shown: String,
}

impl App for Status {
    fn view(&self, frame: &mut Frame) {
        frame.print(frame.area(), 0, &self.shown);
    }

    fn event(&mut self, event: &Event) -> Flow {
        if let Some(done) = self.job.as_mut().and_then(Job::poll) {
            self.shown = done;
            self.job = None;
        }
        match event {
            Event::Key(app::Key::Char('q')) => Flow::Quit,
            _ => Flow::Continue,
        }
    }
}

let job = Job::spawn(|| "all healthy".to_string());
app::run(Status { job: Some(job), shown: "checking…".into() })?;
```

**Methods**

```rust
pub fn spawn(work: impl FnOnce() -> T + Send + 'static) -> Self
```

Start `work` on a thread of its own.

```rust
pub fn poll(&mut self) -> Option<T>
```

The result, once the work is done: `Some` the first time it's asked for after that,
and `None` before and after.

```rust
pub fn is_finished(&self) -> bool
```

Whether the work has ended, with a result or by panicking.

```rust
pub fn wait(mut self) -> Option<T>
```

Wait for the work to end and take its result, if it gave one and it hasn't been
taken: for tests, and for an app that can't go on without it.

## Keys

`tinsel::app::Keys` · struct

```rust
pub struct Keys
```

Keys read one at a time in the normal terminal, outside a full-screen `run`:
for a loop that redraws now and then and reacts to a key in between.

While it's open, what's typed isn't shown and Ctrl-C arrives as `Key::Ctrl('c')` instead
of stopping the program. Dropping it puts the terminal back. While a
`prompt::script` runs on this thread, keys come from the script
instead, and once it has none left nothing is pressed.

```rust
use std::time::Duration;
use tinsel::app::{Key, Keys};

let mut keys = Keys::open()?;
loop {
    // show what changed
    match keys.next(Duration::from_secs(4))? {
        Some(Key::Char('q') | Key::Ctrl('c')) => break,
        _ => {}
    }
}
```

**Methods**

```rust
pub fn open() -> io::Result<Keys>
```

Start reading keys from the terminal on stdin. Fails without one.

**Errors**

An I/O error when there's no terminal on stdin, or it can't be put into raw mode.

```rust
pub fn next(&mut self, timeout: Duration) -> io::Result<Option<Key>>
```

The next key, waiting up to `timeout` (to within a tenth of a second) for one, or
`None` if nothing was pressed. Mouse reports and anything else that isn't a key are
skipped. Once the terminal has gone (its window closed), this is an error.

**Errors**

An I/O error once the terminal has gone.

## Rect

`tinsel::app::Rect` · struct

```rust
pub struct Rect
```

A rectangle of cells on the screen, counted from 0 at the top left.

Start from `Frame::area` and cut it up:

```rust
use tinsel::app::{Rect, Size::*};

let screen = Rect::new(0, 0, 80, 24);
let [header, body, footer] = screen.rows([Fixed(3), Fill(1), Fixed(1)]);
let [sidebar, main] = body.columns_gap(1, [Fixed(24), Fill(1)]);
assert_eq!((sidebar.width, main.x, main.width), (24, 25, 55));
assert_eq!((header.height, body.height, footer.y), (3, 20, 23));
```

**Fields**

```rust
pub x: usize,
```

The leftmost column.

```rust
pub y: usize,
```

The top row.

```rust
pub width: usize,
```

How many columns wide.

```rust
pub height: usize,
```

How many rows tall.

**Methods**

```rust
pub fn new(x: usize, y: usize, width: usize, height: usize) -> Self
```

A rectangle at `x`, `y`, `width` columns by `height` rows.

```rust
pub fn rows<const N: usize>(self, sizes: [Size; N]) -> [Rect; N]
```

Cut into rows, top to bottom.

```rust
pub fn columns<const N: usize>(self, sizes: [Size; N]) -> [Rect; N]
```

Cut into columns, left to right.

```rust
pub fn rows_gap<const N: usize>(self, gap: usize, sizes: [Size; N]) -> [Rect; N]
```

Cut into rows with `gap` empty rows between them.

```rust
pub fn columns_gap<const N: usize>(self, gap: usize, sizes: [Size; N]) -> [Rect; N]
```

Cut into columns with `gap` empty columns between them.

```rust
pub fn shrink(self, x: usize, y: usize) -> Rect
```

The rectangle with `x` columns taken off each side and `y` rows off the top and bottom.

```rust
pub fn center(self, width: usize, height: usize) -> Rect
```

A `width` by `height` rectangle in the middle of this one, for dialogs and popups.
Clamped to fit.

```rust
pub fn split_left(self, width: usize) -> (Rect, Rect)
```

The rectangle cut in two down a column: the first `width` columns (or all of them,
if it's narrower), and the rest. For a gutter beside text, a sidebar beside a page.

```rust
use tinsel::app::Rect;

let (gutter, text) = Rect::new(0, 0, 80, 24).split_left(6);
assert_eq!((gutter, text), (Rect::new(0, 0, 6, 24), Rect::new(6, 0, 74, 24)));
```

```rust
pub fn split_right(self, width: usize) -> (Rect, Rect)
```

The rectangle cut in two down a column: the last `width` columns, and the rest
before them. For a scrollbar at the right edge.

```rust
use tinsel::app::Rect;

let (bar, rest) = Rect::new(0, 0, 10, 4).split_right(1);
assert_eq!((bar, rest), (Rect::new(9, 0, 1, 4), Rect::new(0, 0, 9, 4)));
```

```rust
pub fn split_top(self, height: usize) -> (Rect, Rect)
```

The rectangle cut in two across a row: the first `height` rows, and the rest.

```rust
use tinsel::app::Rect;

let (head, body) = Rect::new(0, 0, 10, 4).split_top(1);
assert_eq!((head, body), (Rect::new(0, 0, 10, 1), Rect::new(0, 1, 10, 3)));
```

```rust
pub fn split_bottom(self, height: usize) -> (Rect, Rect)
```

The rectangle cut in two across a row: the last `height` rows, and the rest above
them. For a status line at the bottom.

```rust
use tinsel::app::Rect;

let (status, page) = Rect::new(0, 0, 10, 4).split_bottom(1);
assert_eq!((status, page), (Rect::new(0, 3, 10, 1), Rect::new(0, 0, 10, 3)));
```

```rust
pub fn row(self, n: usize) -> Rect
```

One row of the rectangle, counted from 0. Empty if it's past the bottom.

```rust
pub fn contains(self, x: usize, y: usize) -> bool
```

Whether the cell at `x`, `y` is inside: which panel a click landed in.

```rust
pub fn is_empty(self) -> bool
```

Whether there's no room in it at all.

```rust
pub fn intersect(self, other: Rect) -> Rect
```

The part of this rectangle that's also inside `other`.
When they don't overlap, the result is empty and sits on `other`'s edge.

## Size

`tinsel::app::Size` · enum

```rust
pub enum Size
```

How much of a split one piece gets.

**Variants**

```rust
Fixed(usize),
```

Exactly this many cells, if there's room.

```rust
Percent(usize),
```

This percentage of the whole.

```rust
Fill(usize),
```

A share of whatever's left after the fixed and percentage pieces, by weight:
`Fill(2)` gets twice what `Fill(1)` does.

## Choice

`tinsel::app::Choice` · enum

```rust
pub enum Choice
```

What happened to a menu or palette: something was picked, or it was closed without.

**Variants**

```rust
Picked(usize),
```

The item at this index was picked.

```rust
Dismissed,
```

Esc, or a click somewhere else: close it and carry on.

## Menu

`tinsel::app::Menu` · struct

```rust
pub struct Menu
```

A list that pops up over the app with its top left at a point: a context menu where
someone right-clicked, or what drops down from a `MenuBar`. Each item can show a hint
on the right (its key, say), be greyed out, or have a rule under it to group it with
the ones above.

Keep one in your app while it's open, draw it last, over the whole screen, and hand it
events: ↑↓ move past what's greyed out, Enter or a click picks, and Esc or a click
outside closes it.

```rust
use tinsel::app::{Choice, Event, Frame, Key, Menu};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut menu = Menu::new(["Copy", "Paste", "Delete"]).hint(0, "⌃C").disabled(1).rule_after(1).at(1, 0);
let mut frame = Frame::new(17, 6);
frame.render(frame.area(), &menu);
assert_eq!(
    frame.snapshot().plain(),
    " ╭──────────────╮\n │ › Copy    ⌃C │\n │   Paste      │\n ├──────────────┤\n │   Delete     │\n ╰──────────────╯"
);
menu.handle(&Event::Key(Key::Down));
assert_eq!(menu.handle(&Event::Key(Key::Enter)), Some(Choice::Picked(2)));
```

**Methods**

```rust
pub fn new<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self
```

A menu of these items, the first highlighted.

```rust
pub fn background(mut self, color: Rgb) -> Self
```

Fill the box with this colour, as `Panel::background`
does. Without it, what's behind shows through.

```rust
use tinsel::Rgb;
use tinsel::app::{Frame, Menu};

tinsel::set_color_mode(tinsel::ColorMode::None);
let names = (1..=20).map(|n| format!("change {n}"));
let menu = Menu::new(names)
    .background(Rgb(44, 33, 51))
    .highlight(Rgb(70, 46, 74))
    .accent(Rgb(120, 170, 255))
    .title("undo")
    .max_rows(3);
let mut frame = Frame::new(18, 5);
frame.render(frame.area(), &menu);
assert_eq!(
    frame.snapshot().plain(),
    "╭─ undo ──────╮\n│ › change 1  ┃\n│   change 2  │\n│   change 3  │\n╰─────────────╯"
);
```

```rust
pub fn highlight(mut self, color: Rgb) -> Self
```

The tint along the highlighted item: a dusky rose unless set.

```rust
pub fn accent(mut self, color: Rgb) -> Self
```

The colour of the highlighted item's hint and of the scrollbar: tinsel's rose unless
set.

```rust
pub fn title(mut self, text: impl Into<String>) -> Self
```

Text on the box's top edge, saying what it's for.

```rust
pub fn footer(mut self, text: impl Into<String>) -> Self
```

Text on the box's bottom edge: its keys, say.

```rust
pub fn max_rows(mut self, rows: usize) -> Self
```

Show at most this many rows (items and rules), scrolling through the rest with a
scrollbar on the right edge. It scrolls anyway where the screen's too short for all
of them.

```rust
pub fn hint(mut self, index: usize, hint: impl Into<String>) -> Self
```

Text on the right of item `index`, quieter: its key, `⌃C`, or `…` for one that asks more.

```rust
pub fn disabled(mut self, index: usize) -> Self
```

Grey out item `index`: it's shown, and passed over.

```rust
pub fn rule_after(mut self, index: usize) -> Self
```

A rule under item `index`, to group it with those above.

```rust
pub fn at(mut self, x: usize, y: usize) -> Self
```

Where its top left corner goes. It's moved in to fit the screen.

```rust
pub fn place(&mut self, x: usize, y: usize)
```

Move its top left corner to `x`, `y`, as for a menu opened where someone clicked,
and highlight its first item again.

```rust
pub fn set_highlighted(&mut self, index: usize)
```

Highlight item `index`, as a dropdown does its choice when it opens, or a list of
past states the one you're in. An item that's greyed out can't be highlighted.

```rust
use tinsel::app::Menu;

let mut menu = Menu::new(["Undo", "Redo", "Delete"]).disabled(1);
menu.set_highlighted(2);
assert_eq!(menu.highlighted(), 2);
menu.set_highlighted(1);
assert_eq!(menu.highlighted(), 2, "greyed out");
```

```rust
pub fn highlighted(&self) -> usize
```

The item highlighted now.

```rust
pub fn len(&self) -> usize
```

How many items it has.

```rust
pub fn is_empty(&self) -> bool
```

Whether it has no items.

```rust
pub fn handle(&mut self, event: &Event) -> Option<Choice>
```

Move through the menu in response to an event. Returns what was picked, if anything
was, or `Choice::Dismissed` when it should close.

## MenuBar

`tinsel::app::MenuBar` · struct

```rust
pub struct MenuBar
```

A bar of menus along the top of an app: `File  Edit  View`, each opening a `Menu`
below its title. Open one with F10, Alt and a title's first letter, or a click on it;
←→ go between them while one's open.

Draw it last, over the whole screen, so an open menu lies over the rest; it takes the
top row. Hand it every event first: while a menu's open it takes them all.

```rust
use tinsel::app::{Event, Frame, Key, Menu, MenuBar};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut bar = MenuBar::new()
    .menu("File", Menu::new(["New", "Open", "Quit"]))
    .menu("Edit", Menu::new(["Undo", "Redo"]));
bar.handle(&Event::Key(Key::Alt('e')));
bar.handle(&Event::Key(Key::Down));
assert_eq!(bar.handle(&Event::Key(Key::Enter)), Some((1, 1)));
assert!(!bar.is_open());

let mut frame = Frame::new(20, 1);
frame.render(frame.area(), &bar);
assert_eq!(frame.snapshot().plain(), " File  Edit");
```

**Methods**

```rust
pub fn new() -> Self
```

A bar with no menus yet.

```rust
pub fn menu(mut self, title: impl Into<String>, menu: Menu) -> Self
```

Add a menu with this title.

```rust
pub fn open(&self) -> Option<usize>
```

Which menu is open, if one is.

```rust
pub fn is_open(&self) -> bool
```

Whether a menu is open, and taking the keys.

```rust
pub fn close(&mut self)
```

Close whatever's open.

```rust
pub fn show(&mut self, index: usize)
```

Open menu `index`, its first item highlighted.

```rust
pub fn handle(&mut self, event: &Event) -> Option<(usize, usize)>
```

Open, move through and pick from the menus in response to an event. Returns the
menu and item picked, if one was. While a menu is open, every event is its.

## ParseKeyError

`tinsel::app::ParseKeyError` · struct

```rust
pub struct ParseKeyError(String)
```

Why some text isn't a key, from `Key`'s `FromStr`: it holds the text.

## Modal

`tinsel::app::Modal` · struct

```rust
pub struct Modal<'a>
```

Something drawn in the middle of the screen over everything else, which fades back
behind it: a dialog, a picker, the help. Usually a focused `Panel`. Draw
it last, over the whole screen.

It's as big as what's inside wants to be (see `Widget::size`), or as
`size` says, and never bigger than the screen.

```rust
use tinsel::app::{Frame, Modal, Panel};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(20, 5);
frame.print(frame.area(), 2, "behind it all");
frame.render(frame.area(), Modal::new(Panel::new("sure?").body("y / n")));
assert_eq!(
    frame.snapshot().plain(),
    "\n    ╭─ sure? ──╮\nbehi│ y / n    │\n    ╰──────────╯\n"
);
```

**Methods**

```rust
pub fn new(body: impl Widget + 'a) -> Self
```

A modal holding this widget.

```rust
pub fn size(mut self, width: usize, height: usize) -> Self
```

Make it `width` by `height`, whatever's inside.

```rust
pub fn at(mut self, rect: Rect) -> Self
```

Put it exactly here, rather than in the middle of the screen: high up, say, so what
it's about shows below it. Kept on the screen.

```rust
use tinsel::app::{Modal, Rect};

let screen = Rect::new(0, 0, 40, 20);
let placed = Modal::new("hi").at(Rect::new(5, 2, 30, 6));
assert_eq!(placed.area(screen), Rect::new(5, 2, 30, 6));
```

```rust
pub fn opened(mut self, seconds: f64) -> Self
```

When it was opened, from `app::time` (or `Frame::time`), so it can
rise gently into place, with what's behind it fading as it comes, instead of
appearing all at once. It asks for the frames it needs to.

```rust
pub fn background(mut self, color: Rgb) -> Self
```

Fill it in this colour, as `Panel::background` does a
panel, so it stands apart from what's behind.

```rust
pub fn dim(mut self, dim: bool) -> Self
```

Whether what's behind fades back. Yes unless changed; a small popup that shouldn't
take over the screen says no.

```rust
pub fn shown(&self, t: f64) -> f32
```

How far it has come into place at `t` seconds, from 0 as it opens to 1 once settled:
1 throughout unless it was `opened`.

```rust
pub fn area(&self, screen: Rect) -> Rect
```

Where it goes when drawn over `screen`, once it's settled: for clicks.

## Toasts

`tinsel::app::Toasts` · struct

```rust
pub struct Toasts
```

Short messages that slide into a corner, stay a few seconds and go: "saved", "couldn't
connect". Keep one in your app, `push` to it from
`event`, and draw it last, over the area the toasts should sit in
the bottom right of. A line along each one's foot runs down until it goes.

```rust
use tinsel::Tone;
use tinsel::app::{Frame, Toasts};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut toasts = Toasts::new();
toasts.push(0.0, Tone::Success, "deployed my-app");
let mut frame = Frame::new(30, 3).at(1.0);
frame.render(frame.area(), &toasts);
assert_eq!(
    frame.snapshot().plain(),
    "       ╭─────────────────────╮\n       │ ●  deployed my-app  │\n       ╰━━━━━━━━━━━━━━━━─────╯"
);
```

**Methods**

```rust
pub fn new() -> Self
```

No toasts yet. Each stays for four seconds unless `life` says.

```rust
pub fn life(mut self, seconds: f64) -> Self
```

How many seconds each toast stays.

```rust
pub fn push(&mut self, now: f64, tone: Tone, text: impl Into<String>)
```

Show a message, marked and coloured by its tone, from `now`: `app::time`
in `App::event`, as for `Modal::opened`.

```rust
pub fn showing(&self, seconds: f64) -> bool
```

Whether any toast is still showing at `seconds`.

## Pages

`tinsel::app::Pages` · struct

```rust
pub struct Pages
```

Which page of several is showing: a dot for each page with the one showing lit up, or
`3 / 12` when there are too many dots for the room. Keep the page in your app, move it
with `navigate` (or ← →), and take the items it shows with
`Pages::items`.

```rust
use tinsel::app::{Frame, Pages};

tinsel::set_color_mode(tinsel::ColorMode::None);
let files: Vec<u32> = (0..23).collect();
let pages = Pages::count(files.len(), 10);
assert_eq!(pages, 3);
assert_eq!(&files[Pages::items(2, 10, files.len())], &[20, 21, 22]);

let mut frame = Frame::new(12, 1);
frame.render(frame.area(), Pages::new(1, pages));
assert_eq!(frame.snapshot().plain(), "○ ● ○");
```

**Methods**

```rust
pub fn new(page: usize, total: usize) -> Self
```

Page `page` (from 0) of `total` showing.

```rust
pub fn count(len: usize, per_page: usize) -> usize
```

How many pages `len` items take, `per_page` to a page: at least one, so an empty list
still has a page to show it's empty on.

```rust
pub fn items(page: usize, per_page: usize, len: usize) -> Range<usize>
```

The items on page `page` of `len` items, `per_page` to a page, to slice the list with.
Past the last page, the range is empty.

## Palette

`tinsel::app::Palette` · struct

```rust
pub struct Palette
```

Everything an app can do in one list, found by typing a few letters of it, the best
match first: the box that opens over editors with Ctrl-Shift-P or Ctrl-K. Each item can
show a hint on the right, its key say, so the palette teaches the keys as it's used.

Open it from your app's `event` (with `reset`, so
it starts empty), draw it last over the whole screen, and hand it every event while it's
open. ↑↓ move, Enter or a click picks, Esc or a click outside closes it.

```rust
use tinsel::app::{Choice, Event, Frame, Key, Palette};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut palette = Palette::new(["Open file", "Save", "Split pane", "Quit"]).hint(1, "⌃S");
for c in "spl".chars() {
    palette.handle(&Event::Key(Key::Char(c)));
}
assert_eq!(palette.handle(&Event::Key(Key::Enter)), Some(Choice::Picked(2)));

palette.reset();
let mut frame = Frame::new(30, 8);
frame.render(frame.area(), &palette);
let shown = frame.snapshot().plain();
assert_eq!(shown.lines().nth(3), Some("  │ › Open file            │"));
assert_eq!(shown.lines().nth(4), Some("  │   Save              ⌃S │"));
```

**Methods**

```rust
pub fn new<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self
```

A palette of these items, in the order they're shown before anything's typed.

```rust
pub fn hint(mut self, index: usize, hint: impl Into<String>) -> Self
```

Text on the right of item `index`, quieter: its key, as `Key::symbol` writes it.

```rust
pub fn placeholder(mut self, text: impl Into<String>) -> Self
```

The quiet text in the box before anything's typed: "type to search" unless set.

```rust
pub fn background(mut self, color: Rgb) -> Self
```

Fill the box with this colour, as `Panel::background`
does: an app's own colour for what pops up. Without it, what's behind shows through.

```rust
use tinsel::Rgb;
use tinsel::app::Palette;

let palette = Palette::new(["Save", "Quit"])
    .background(Rgb(44, 33, 51))
    .highlight(Rgb(70, 46, 74))
    .accent(Rgb(120, 170, 255))
    .title("commands")
    .footer("enter run · esc close")
    .fade(false);
```

```rust
pub fn highlight(mut self, color: Rgb) -> Self
```

The tint along the row the cursor's on: a dusky rose unless set.

```rust
pub fn accent(mut self, color: Rgb) -> Self
```

The colour of what marks the chosen row, its hint, and the letters the search
matched: tinsel's rose unless set.

```rust
pub fn title(mut self, text: impl Into<String>) -> Self
```

Text on the box's top edge, saying what it's for.

```rust
pub fn footer(mut self, text: impl Into<String>) -> Self
```

Text on the box's bottom edge: its keys, say.

```rust
pub fn fade(mut self, fade: bool) -> Self
```

Whether the rest of the screen fades while it's open, to draw the eye to it. Yes
unless turned off.

```rust
pub fn reset(&mut self)
```

Empty the box and go back to the top, for opening it again.

```rust
pub fn query(&self) -> String
```

What's been typed.

```rust
pub fn selected(&self) -> Option<usize>
```

The item the cursor is on, if anything matches.

```rust
pub fn handle(&mut self, event: &Event) -> Option<Choice>
```

Search, move and pick in response to an event. Returns the item picked, if one was,
or `Choice::Dismissed` when it should close.

## Scroll

`tinsel::app::Scroll` · struct

```rust
pub struct Scroll
```

How far a `ScrollView` is scrolled. Keep one in your app for each view, pass it events
in `event`, and hand it to the view in `view`.

One made with `following` keeps the end in view as lines are
added, like `tail -f`. Scrolling up stops that, so what's being read stays put, and
scrolling back to the end starts it again.

```rust
use tinsel::app::{Event, Frame, Key, Scroll, ScrollView};

tinsel::set_color_mode(tinsel::ColorMode::None);
let lines: Vec<String> = (1..=10).map(|i| format!("line {i}")).collect();
let mut scroll = Scroll::new();
let mut frame = Frame::new(10, 3);
frame.render(frame.area(), ScrollView::new(&lines).scroll(&scroll));
scroll.handle(&Event::Key(Key::PageDown));
frame.render(frame.area(), ScrollView::new(&lines).scroll(&scroll));
assert_eq!(scroll.top(), 2);
assert!(frame.snapshot().plain().starts_with("line 3"));
```

**Methods**

```rust
pub fn new() -> Self
```

Scrolled to the top.

```rust
pub fn following() -> Self
```

Scrolled to the end, and kept there as lines are added, until scrolled up.

```rust
pub fn keymap(mut self, keymap: Keymap) -> Self
```

Which keys scroll it: vim's j/k and g/G as well as the arrows unless this says
`Keymap::Arrows`.

```rust
pub fn top(&self) -> usize
```

The first line showing, counted from 0.

```rust
pub fn is_following(&self) -> bool
```

Whether the end is being kept in view: made `following`, and
not scrolled up since. Good for a "following" mark in a panel's status.

```rust
pub fn scroll_to(&mut self, line: usize)
```

Scroll so `line` is the first showing (as far as there's text below it to fill the
view). Stops following the end.

```rust
pub fn scroll_to_end(&mut self)
```

Scroll to the end, and follow it if this scroll follows.

```rust
pub fn handle(&mut self, event: &Event) -> bool
```

Scroll in response to an event: ↑↓ (and j/k) a line, Page Up/Down and Space a screen,
Home/End (and g/G) to the ends, and the scroll wheel three lines, with the letters
only if its `keymap` is vim's. Returns whether it
moved, judging by how much the view showed when it was last drawn.

```rust
use tinsel::app::{Event, Key, Scroll};

let mut scroll = Scroll::following();
scroll.handle(&Event::Key(Key::Up));
assert!(!scroll.is_following());
```

## ScrollView

`tinsel::app::ScrollView` · struct

```rust
pub struct ScrollView<'a>
```

Lines to scroll through, with a scrollbar when there are more than fit: a log, a help
screen, a file. Lines are cut at the edge unless `wrap`ped, and
styled text is fine. Without a `Scroll`, it shows the top.

```rust
use tinsel::app::{Frame, Scroll, ScrollView};

tinsel::set_color_mode(tinsel::ColorMode::None);
let log = ["starting", "listening on :8080", "GET /health 200"];
let tail = Scroll::following();
let mut frame = Frame::new(20, 2);
frame.render(frame.area(), ScrollView::new(log).scroll(&tail));
assert_eq!(frame.snapshot().plain(), "listening on :8080 │\nGET /health 200    ┃");
```

**Methods**

```rust
pub fn new<S: Into<String>>(lines: impl IntoIterator<Item = S>) -> Self
```

A view of these lines. A `Block` works too, as `block.lines()`.

```rust
pub fn scroll(mut self, scroll: &'a Scroll) -> Self
```

How far it's scrolled.

```rust
pub fn wrap(mut self) -> Self
```

Word-wrap long lines to the width, instead of cutting them off.

```rust
pub fn empty(mut self, text: impl Into<String>) -> Self
```

What to say when there are no lines: "nothing here yet" unless changed.

## Split

`tinsel::app::Split` · struct

```rust
pub struct Split
```

An area split in two side by side (`columns`) or one above the other
(`rows`), with a thin line between them that the mouse can drag to give one
side more room. Keep one in your app, ask it for the two `areas` in
`view`, draw it to draw the line, and hand it mouse events in
`event`.

```rust
use tinsel::app::{Event, Frame, Mouse, MouseKind, Rect, Split};

let mut split = Split::columns(0.5);
let area = Rect::new(0, 0, 21, 5);
let [left, right] = split.areas(area);
assert_eq!((left.width, right.width), (10, 10));

// drag the line from column 10 to column 5
split.handle(&Event::Mouse(Mouse::new(MouseKind::Click, 10, 2)));
split.handle(&Event::Mouse(Mouse::new(MouseKind::Drag, 5, 2)));
split.handle(&Event::Mouse(Mouse::new(MouseKind::Release, 5, 2)));
let [left, right] = split.areas(area);
assert_eq!((left.width, right.width), (5, 15));
```

**Methods**

```rust
pub fn columns(fraction: f32) -> Self
```

Two areas side by side, the first taking `fraction` of the width.

```rust
pub fn rows(fraction: f32) -> Self
```

Two areas one above the other, the first taking `fraction` of the height.

```rust
pub fn min(mut self, cells: usize) -> Self
```

The fewest columns (or rows) either side keeps, however far the line is dragged: 3
unless this says otherwise.

```rust
pub fn fraction(&self) -> f32
```

How much of the room the first area has, from 0 to 1.

```rust
pub fn set_fraction(&mut self, fraction: f32)
```

Give the first area `fraction` of the room.

```rust
pub fn nudge(&mut self, cells: isize)
```

Move the line `cells` columns (or rows) on, back for less than 0, as keys might.

```rust
pub fn dragging(&self) -> bool
```

Whether the line is being dragged.

```rust
pub fn areas(&self, area: Rect) -> [Rect; 2]
```

The two areas either side of the line in `area`. The line has a column (or row) of
its own between them.

```rust
pub fn handle(&mut self, event: &Event) -> bool
```

Drag the line with the mouse: a click on it (or a cell either side, as it's thin)
takes hold of it, dragging moves it, letting go puts it down. Returns whether it
moved or was taken hold of.

## Position

`tinsel::app::Position` · struct

```rust
pub struct Position
```

A place in a `TextArea`'s text, from `TextArea::cursor`: the line, and the character
in it, both counted from 0. (Characters, not columns: a wide one counts once.)

**Fields**

```rust
pub row: usize,
```

The line.

```rust
pub column: usize,
```

The character in the line.

## TextArea

`tinsel::app::TextArea` · struct

```rust
pub struct TextArea
```

A box to type several lines into: a message, notes, a description. Like
`TextInput`, keep one in your app, pass it every event while it has
focus, and read what's typed with `value`. Enter starts a new line,
pasted text keeps its line breaks, long lines wrap, and the box scrolls to keep the
cursor in view.

```rust
use tinsel::app::{Event, Frame, Key, Position, TextArea};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut notes = TextArea::new().placeholder("what changed?");
notes.set_focused(true);
notes.handle(&Event::Paste("fix the build\n".into()));
for c in "and the docs".chars() {
    notes.handle(&Event::Key(Key::Char(c)));
}
assert_eq!(notes.value(), "fix the build\nand the docs");
assert_eq!(notes.cursor(), Position { row: 1, column: 12 });
```

**Methods**

```rust
pub fn new() -> Self
```

An empty box, without focus.

```rust
pub fn placeholder(mut self, text: impl Into<String>) -> Self
```

Quiet text shown while the box is empty, saying what goes in it.

```rust
pub fn value(&self) -> String
```

What's been typed, its lines joined with `\n`.

```rust
pub fn set_value(&mut self, value: &str)
```

Replace what's typed, with the cursor at the end.

```rust
pub fn clear(&mut self)
```

Empty the box.

```rust
pub fn cursor(&self) -> Position
```

Where the cursor is: the line, and the character in it, both counted from 0.

```rust
pub fn set_focused(&mut self, focused: bool)
```

Whether this is where keys go. Only a focused box takes keys or shows its cursor.

```rust
pub fn is_focused(&self) -> bool
```

Whether the box has focus.

```rust
pub fn handle(&mut self, event: &Event) -> bool
```

Type, delete or move the cursor, if the box has focus and the event is one it uses:
characters and pastes, Enter for a new line, Backspace and Delete (joining lines at
their ends), ←→↑↓, Page Up/Down ten lines, Home and End (or Ctrl-A and Ctrl-E) for
the line's ends, Ctrl-U and Ctrl-K to clear the line before or after the cursor, and
Ctrl-W or Alt-Backspace to delete a word, and Alt or Ctrl with ←→ to move by words.
Returns whether it used the event, so Esc and Tab are left
for the app, to leave the box with.

```rust
use tinsel::app::{Event, Key, TextArea};

let mut text = TextArea::new();
text.set_focused(true);
text.set_value("one\ntwo");
text.handle(&Event::Key(Key::Home));
text.handle(&Event::Key(Key::Backspace));
assert_eq!(text.value(), "onetwo");
assert!(!text.handle(&Event::Key(Key::Esc)));
```

## TreeState

`tinsel::app::TreeState` · struct

```rust
pub struct TreeState
```

Where the cursor is in a `TreeView` and which branches are open: the tree's state. Keep
one in your app beside the `Tree`, move it in `event`, and hand it
to the view in `view`.

Branches are found by their path, the index of each child on the way down from the root,
so the cursor stays on the same branch as others above it open and close.

```rust
use tinsel::Tree;
use tinsel::app::{Event, Key, TreeState};

let tree = Tree::new("my-app").child(Tree::new("src").leaf("main.rs")).leaf("README.md");
let mut state = TreeState::new();
state.handle(&tree, &Event::Key(Key::Down));
state.handle(&tree, &Event::Key(Key::Right));
state.handle(&tree, &Event::Key(Key::Right));
assert_eq!(state.selected(), &[0, 0]);
assert_eq!(state.selected_in(&tree).map(Tree::label), Some("main.rs"));
```

**Methods**

```rust
pub fn new() -> Self
```

The cursor on the root, every branch closed.

```rust
pub fn keymap(mut self, keymap: Keymap) -> Self
```

Which keys move the cursor: vim's h/j/k/l and g/G as well as the arrows unless this
says `Keymap::Arrows`.

```rust
pub fn selected(&self) -> &[usize]
```

The path to the branch the cursor is on: empty for the root, `[1, 0]` for the first
child of the root's second.

```rust
pub fn selected_in<'t>(&self, tree: &'t Tree) -> Option<&'t Tree>
```

The branch the cursor is on in `tree`, if it's still there.

```rust
pub fn select(&mut self, path: &[usize])
```

Put the cursor on the branch at `path`, opening every branch on the way to it.

```rust
pub fn is_open(&self, path: &[usize]) -> bool
```

Whether the branch at `path` is open. The root always is.

```rust
pub fn set_open(&mut self, path: &[usize], open: bool)
```

Open the branch at `path`, or close it.

```rust
pub fn open_all(&mut self, tree: &Tree)
```

Open every branch of `tree`.

```rust
pub fn close_all(&mut self)
```

Close every branch, leaving the cursor on whichever of the root's children held it.

```rust
pub fn handle(&mut self, tree: &Tree, event: &Event) -> bool
```

Move through `tree` in response to an event: ↑↓ (and the rest `navigate`
knows) a row at a time, → to open a branch or step into it, ← to close it or step out
to its parent, Enter or Space to open or close it. Returns whether anything changed.

## TreeView

`tinsel::app::TreeView` · struct

```rust
pub struct TreeView<'a>
```

A `Tree` to move through: branches open and close with ← → (or Enter), the cursor row
lit up, scrolling to keep it in view, guides drawn as a printed tree draws them.

```rust
use tinsel::Tree;
use tinsel::app::{Frame, TreeState, TreeView};

tinsel::set_color_mode(tinsel::ColorMode::None);
let tree = Tree::new("my-app").child(Tree::new("src").leaf("main.rs")).leaf("README.md");
let mut state = TreeState::new();
state.select(&[0, 0]);
let mut frame = Frame::new(20, 4);
frame.render(frame.area(), TreeView::new(&tree).state(&state));
assert_eq!(
    frame.snapshot().plain(),
    "  ▾ my-app\n  ├─▾ src\n› │ └─ main.rs\n  └─ README.md"
);
```

**Methods**

```rust
pub fn new(tree: &'a Tree) -> Self
```

A view of `tree`, the cursor on its root and every branch closed until it's given a
`state`.

```rust
pub fn state(mut self, state: &'a TreeState) -> Self
```

Where the cursor is and which branches are open.

```rust
pub fn focused(mut self, focused: bool) -> Self
```

Whether the view has the keys: when it doesn't, the cursor row is drawn quieter, for an
app with several panels. Focused unless this says otherwise.

## Footer

`tinsel::app::Footer` · struct

```rust
pub struct Footer
```

The line along the bottom of an app: key hints on the left, in groups, and a status on
the right (when it last refreshed, a spinner while something loads).

When there isn't room for everything, it's fitted like this, so nothing is ever cut off
partway through a hint:

- The status always stays. Only if it's wider than the whole line is it cut short, with
  "…", and then there are no keys.
- The keys share what's left, less a two-column gap before the status. Groups are kept
  in the order they were added, so put the most important first: whole groups go from
  the end, and the last group that partly fits keeps as many of its first hints as fit.
  Nothing after a hint that didn't fit is shown, so later groups never jump ahead.

```rust
use tinsel::app::{Footer, Frame};

tinsel::set_color_mode(tinsel::ColorMode::None);
let footer = Footer::new()
    .keys(&[("↑↓", "move"), ("/", "filter")])
    .keys(&[("?", "help"), ("q", "quit")])
    .status("refreshed 12s ago");
let draw = |width| {
    let mut frame = Frame::new(width, 1);
    frame.render(frame.area(), &footer);
    frame.snapshot().plain()
};
assert_eq!(draw(60), "↑↓ move · / filter   ? help · q quit       refreshed 12s ago");
assert_eq!(draw(46), "↑↓ move · / filter   ? help  refreshed 12s ago");
assert_eq!(draw(30), "↑↓ move      refreshed 12s ago");
assert_eq!(draw(12), "refreshed 1…");
```

**Methods**

```rust
pub fn new() -> Self
```

An empty footer.

```rust
pub fn keys(mut self, keys: &[(&str, &str)]) -> Self
```

A group of keys and what they do, set a little apart from the others. Groups added
first stay longest when the footer is short of room.

```rust
pub fn status(mut self, status: impl Into<String>) -> Self
```

What's going on, at the right. Styled text is fine: a spinner, a coloured dot.

## List

`tinsel::app::List` · struct

```rust
pub struct List
```

A list to move through, with the chosen row lit up. It scrolls itself to keep that row in
view, and shows a scrollbar when there's more than fits. Keep the selected index in your
app and move it with `navigate`.

```rust
use tinsel::app::{Frame, List};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(12, 3);
frame.render(frame.area(), List::new(["api", "worker", "cron"]).selected(1));
assert_eq!(frame.snapshot().plain(), "  api\n› worker\n  cron");
```

**Methods**

```rust
pub fn new<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self
```

A list of these items. Styled text is fine.

```rust
pub fn selected(mut self, index: usize) -> Self
```

Which item is chosen.

## Loading

`tinsel::app::Loading` · struct

```rust
pub struct Loading
```

Something on its way: a spinner and a shimmering label, as a `Live` step
shows while it runs, with a live bar under it once there's `progress`
to show. It animates on the app's clock, so it needs nothing kept between frames. Put it
in a panel while its data loads, or in a footer while something saves.

```rust
use tinsel::app::{Frame, Loading};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(30, 2);
frame.render(frame.area(), Loading::new("fetching pods").progress(0.5, "6 / 12"));
let shown = frame.snapshot().plain();
assert!(shown.contains("fetching pods") && shown.contains(" 50%  6 / 12"));
```

**Methods**

```rust
pub fn new(label: impl Into<String>) -> Self
```

A spinner beside `label`, saying what's happening.

```rust
pub fn detail(mut self, text: impl Into<String>) -> Self
```

A quieter line under the label, saying more: what it's waiting on, how long it's been.
Left out once there's progress to show.

```rust
pub fn progress(mut self, fraction: f32, text: impl Into<String>) -> Self
```

How far along it is, from 0 to 1, shown as a bar and a percentage, with `text`
beside it: `"6 / 12"`, `"17 MB"`.

```rust
pub fn spinner(mut self, spinner: crate::Spinner) -> Self
```

Which spinner: `Sparkle` unless changed.

```rust
pub fn centered(mut self) -> Self
```

Sit in the middle of the area, as a panel's whole body does while it waits.

## Panel

`tinsel::app::Panel` · struct

```rust
pub struct Panel<'a>
```

A box with a rounded border and a title, holding any other widget. A focused panel's
border shimmers, so it's clear where keys will go.

Along the top border go the title, a `count` beside it and a
`status` at the right; along the bottom, a `footer`.
When the panel is too narrow for them all, the status is cut short and then left off,
then the count goes, and last the title is cut short. The border itself is never broken.

```rust
use tinsel::app::{Frame, Panel};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(24, 4);
frame.render(frame.area(), Panel::new("notes").body("buy glitter").footer("1/3"));
assert_eq!(
    frame.snapshot().plain(),
    "╭─ notes ──────────────╮\n│ buy glitter          │\n│                      │\n╰──────────────── 1/3 ─╯"
);
```

**Methods**

```rust
pub fn new(title: impl Into<String>) -> Self
```

A panel with this title (which can be empty). Plain text is drawn in the panel's own
quiet colour (pink when focused); styled text keeps its own colours, so a title can
carry a coloured mark or a `Line` of several colours.

```rust
use tinsel::app::{Frame, Panel};
use tinsel::{Line, palette};

tinsel::set_color_mode(tinsel::ColorMode::None);
let title = Line::new().push(palette::RED, "● ").push(palette::TEXT, "api");
let mut frame = Frame::new(14, 2);
frame.render(frame.area(), Panel::new(title.to_string()));
assert_eq!(frame.snapshot().plain(), "╭─ ● api ────╮\n╰────────────╯");
```

```rust
pub fn body(mut self, widget: impl Widget + 'a) -> Self
```

What goes inside.

```rust
pub fn count(mut self, count: impl std::fmt::Display) -> Self
```

A count beside the title, in a little pill: how many things are inside, or `3/12`
when some are filtered out.

```rust
use tinsel::app::{Frame, Panel};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(20, 2);
frame.render(frame.area(), Panel::new("services").count(12));
assert_eq!(frame.snapshot().plain(), "╭─ services 12 ────╮\n╰──────────────────╯");
```

```rust
pub fn status(mut self, text: impl Into<String>) -> Self
```

A little text on the top border, at the right: where the panel's data comes from,
when it was read. Styled text keeps its own colours; plain text is muted. When there
isn't room beside the title it's cut short, and left off once fewer than six columns
of it would show.

```rust
use tinsel::app::{Frame, Panel};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(36, 2);
frame.render(frame.area(), Panel::new("services").status("staging · read now"));
assert_eq!(
    frame.snapshot().plain(),
    "╭─ services ── staging · read now ─╮\n╰──────────────────────────────────╯"
);
```

```rust
pub fn footer(mut self, text: impl Into<String>) -> Self
```

A little text on the bottom border, at the right: a count, a hint.

```rust
pub fn focused(mut self, focused: bool) -> Self
```

Whether this is the panel keys go to. Its border shimmers and its title twinkles.

```rust
pub fn padding(mut self, x: usize, y: usize) -> Self
```

Space between the border and the body: `x` columns each side, `y` rows top and
bottom. `(1, 0)` unless set.

```rust
pub fn background(mut self, color: Rgb) -> Self
```

Fill the panel, border and all, with this colour, so it stands apart from what's
around it: a popup over text, say. What's drawn inside keeps any colour of its own.
Without colour it's left as it is.

```rust
use tinsel::Rgb;
use tinsel::app::{Frame, Panel};

let mut frame = Frame::new(10, 3);
frame.render(frame.area(), Panel::new("pick").background(Rgb(44, 33, 51)));
```

```rust
pub fn inner(&self, area: Rect) -> Rect
```

Where the body goes inside a panel drawn at `area`.

## Plot

`tinsel::app::Plot` · struct

```rust
pub struct Plot
```

An area chart of the latest values, as many as fit across, rising berry → blush. Good for
anything over time: latency, requests, temperature.

```rust
use tinsel::app::{Frame, Plot};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(6, 2);
frame.render(frame.area(), Plot::new(&[1.0, 2.0, 3.0, 4.0, 3.0, 2.0]));
assert_eq!(frame.snapshot().plain(), "  ▄█▄\n▄█████");
```

**Methods**

```rust
pub fn new(values: &[f64]) -> Self
```

A chart of these values, oldest first.

```rust
pub fn range(mut self, low: f64, high: f64) -> Self
```

The values at the bottom and top of the chart. Unless set, it runs from 0 (or the
lowest value, if that's negative) to the highest.

```rust
pub fn color(mut self, color: Rgb) -> Self
```

Fill in one colour, fading towards the bottom, instead of the pink ramp.

## Scrollbar

`tinsel::app::Scrollbar` · struct

```rust
pub struct Scrollbar
```

Where a view's rows are among all of them, as a thumb on a track down the first column
of its area: for anything that scrolls. Nothing is drawn while everything fits.

```rust
use tinsel::app::{Frame, Rect, Scrollbar};

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(1, 4);
// rows 4 to 7 of 16 showing
frame.render(frame.area(), Scrollbar::new(4, 16));
assert_eq!(frame.snapshot().plain(), "│\n┃\n│\n│");
```

**Methods**

```rust
pub fn new(top: usize, total: usize) -> Self
```

A scrollbar for a view showing from row `top` of `total`; it shows as many rows as
the area it's drawn in is tall.

```rust
pub fn color(mut self, color: Rgb) -> Self
```

The thumb's colour: tinsel's pink unless changed.

```rust
pub fn track(mut self, track: bool) -> Self
```

Whether the track shows behind the thumb. Yes unless changed; without it the thumb
is a half block, `▐`, which reads as a bar on its own.

## Sparkles

`tinsel::app::Sparkles` · struct

```rust
pub struct Sparkles
```

A scattering of stars twinkling quietly in the background: behind a header, an empty
state, a splash screen. Draw it first, then put things on top.

**Methods**

```rust
pub fn new() -> Self
```

One star for every forty or so cells.

```rust
pub fn wandering(mut self) -> Self
```

Each star fades out completely and comes back somewhere else, instead of twinkling in
one place.

```rust
use tinsel::app::{Frame, Sparkles};

let mut frame = Frame::new(40, 10);
frame.render(frame.area(), Sparkles::new().wandering());
```

```rust
pub fn density(mut self, density: f32) -> Self
```

The share of cells with a star, 0 to 1.

## Stat

`tinsel::app::Stat` · struct

```rust
pub struct Stat
```

One number that matters, with a label above it and a note below. With room for it, the
number is drawn large.

```rust
use tinsel::app::{Frame, Stat};
use tinsel::palette;

tinsel::set_color_mode(tinsel::ColorMode::None);
let mut frame = Frame::new(16, 3);
frame.render(frame.area(), Stat::new("uptime", "99.9%").note(palette::SAGE, "30 days"));
assert_eq!(frame.snapshot().plain(), "uptime\n99.9%\n30 days");
```

**Methods**

```rust
pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self
```

A stat called `label`, showing `value`.

```rust
pub fn note(mut self, color: Rgb, text: impl Into<String>) -> Self
```

A line under the number, in a colour: `▲ 12%` in sage, `3 failing` in red.

## Tabs

`tinsel::app::Tabs` · struct

```rust
pub struct Tabs
```

A row of tabs, the chosen one a soft pink pill. A tab can have a colour of its own, and
a little badge after its title: a count, a mark.

```rust
use tinsel::app::{Frame, Tabs};

tinsel::set_color_mode(tinsel::ColorMode::None);
let tabs = Tabs::new(["overview", "logs"]).selected(1);
let mut frame = Frame::new(30, 1);
frame.render(frame.area(), &tabs);
assert_eq!(frame.snapshot().plain(), " overview   logs");
assert_eq!(tabs.tab_at(frame.area(), 13, 0), Some(1));
```

**Methods**

```rust
pub fn new<S: Into<String>>(titles: impl IntoIterator<Item = S>) -> Self
```

Tabs with these titles.

```rust
pub fn selected(mut self, index: usize) -> Self
```

Which tab is chosen.

```rust
pub fn color(mut self, index: usize, color: Rgb) -> Self
```

Draw tab `index`'s title in `color`, chosen or not: red for one with errors in it, say.
An index past the last tab is ignored.

```rust
use tinsel::app::Tabs;
use tinsel::palette;

let tabs = Tabs::new(["overview", "errors"]).color(1, palette::RED);
```

```rust
pub fn badge(mut self, index: usize, color: Rgb, text: impl Into<String>) -> Self
```

Put a little badge after tab `index`'s title, in `color`: a count, or a mark like
`✔`. Plain text without colour. An index past the last tab is ignored.

```rust
use tinsel::app::{Frame, Tabs};
use tinsel::palette;

tinsel::set_color_mode(tinsel::ColorMode::None);
let tabs = Tabs::new(["build", "deploy"]).badge(0, palette::SAGE, "✔").badge(1, palette::RED, "3");
let mut frame = Frame::new(30, 1);
frame.render(frame.area(), &tabs);
assert_eq!(frame.snapshot().plain(), " build ✔   deploy 3");
assert_eq!(tabs.tab_at(frame.area(), 7, 0), Some(0));
```

```rust
pub fn tab_at(&self, area: Rect, x: usize, y: usize) -> Option<usize>
```

Which tab is at `x`, `y`, if the tabs are drawn at `area`: for clicks.

## Widget

`tinsel::app::Widget` · trait

```rust
pub trait Widget
```

Something that can draw itself into a rectangle of a `Frame`.

Implement it for your own pieces; they can then go anywhere a built-in one can, including
inside a `Panel`. Drawing with a `Pen` (`Frame::print_in`,
`Frame::put`, or `Spans` for a line in several styles) is how tinsel's
own widgets draw, and quicker than `Frame::print` with painted text, which the frame
has to read the escape codes back out of.

```rust
use tinsel::app::{Frame, Pen, Rect, Widget};
use tinsel::palette;

struct Hearts;

impl Widget for Hearts {
    fn render(&self, area: Rect, frame: &mut Frame) {
        let pen = Pen::fg(palette::ROSE);
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                frame.put(x, y, '♥', pen);
            }
        }
    }
}
```

**Methods**

```rust
fn render(&self, area: Rect, frame: &mut Frame)
```

Draw into `area` of `frame`. `area` is already clipped to the screen. A widget that
moves asks for the frames it needs, with `Frame::animate` or
`Frame::animate_fps`, so whoever draws it needn't.

```rust
fn size(&self) -> Option<(usize, usize)>
```

How many columns and rows it would like, as `(width, height)` like every size in tinsel,
if it knows: what a `Modal`
is sized to. `None` unless implemented.

```rust
use tinsel::app::{Panel, Widget};

assert_eq!("two\nlines".size(), Some((5, 2)));
assert_eq!(Panel::new("hi").body("two\nlines").size(), Some((9, 4)));
```

```rust
fn inner(&self, area: Rect) -> Rect
```

Where what it holds goes when it's drawn at `area`: inside a `Panel`'s border and
padding, say. The whole area unless implemented; `Frame::modal` gives it back, so
what's in a modal can be drawn there.

```rust
use tinsel::app::{Panel, Rect, Widget};

let area = Rect::new(0, 0, 20, 5);
assert_eq!(Widget::inner(&Panel::new("hi"), area), Rect::new(2, 1, 16, 3));
assert_eq!("text".inner(area), area);
```

## big

`tinsel::app::big` · fn

```rust
pub fn big(text: &str) -> Block
```

Text three rows tall in thin rounded strokes, for clocks and numbers on a dashboard.
Digits and `. , : - + % /` are drawn large; anything else sits small on the bottom row.

```rust
tinsel::set_color_mode(tinsel::ColorMode::None);
assert_eq!(tinsel::app::big("12").plain(), "╶┐  ╶─╮\n │  ╭─╯\n╶┴╴ ╰─╴");
```

## hints

`tinsel::app::hints` · fn

```rust
pub fn hints(keys: &[(&str, &str)]) -> Line
```

Key hints for a footer: `q quit · ↑↓ move · tab next panel`.

```rust
tinsel::set_color_mode(tinsel::ColorMode::None);
let line = tinsel::app::hints(&[("q", "quit"), ("↑↓", "move")]);
assert_eq!(line.to_string(), "q quit · ↑↓ move");
```

## Event

`tinsel::app::Event` · enum

```rust
pub enum Event
```

Something that happened, handed to `App::event`.

**Variants**

```rust
Key(Key),
```

A key was pressed.

```rust
Paste(String),
```

Text was pasted, all at once, with its line breaks as `\n`: a newline in it is part
of the text, not a press of Enter. `TextInput` takes it as typed. Terminals that can't
say what's pasted (older ones, Windows consoles outside Windows Terminal) send it as
keys instead.

```rust
Mouse(Mouse),
```

The mouse was clicked or scrolled (only if `App::mouse` says so).

```rust
Tick,
```

Time passed: a frame asked for with `Frame::animate`, `Frame::animate_fps`,
`Frame::redraw_in` or `Frame::redraw_at` is due, and is drawn straight after.
None arrive while nothing asks.

```rust
Resize
```

The terminal changed size; also sent once as the app starts, before its first frame.

```rust
Wake,
```

A `Waker` was woken: something another thread was doing is ready to look at.

```rust
Focus(bool),
```

The terminal window gained (`true`) or lost (`false`) focus, where the terminal says so:
a chance to pause animations nobody is watching.

## Flow

`tinsel::app::Flow` · enum

```rust
pub enum Flow
```

Whether to keep going after an event.

**Variants**

```rust
Continue,
```

Carry on.

```rust
Quit,
```

Put the terminal back and return from `run`.

## App

`tinsel::app::App` · trait

```rust
pub trait App
```

A full-screen app. Only `view` is needed: by default `q` and Esc quit,
it's drawn when something happens or a frame asks, and the mouse is left alone.

**Methods**

```rust
fn view(&self, frame: &mut Frame)
```

Draw the app as it is now. Called for every frame, so keep it quick, and keep slow
work (fetching, reading files) in `event` or another thread. Anything
that moves asks for the next frame, as [Drawing only when
needed](self#drawing-only-when-needed) says.

```rust
fn event(&mut self, event: &Event) -> Flow
```

Change the app in response to something happening. Ctrl-C comes here too, so the app
can note that it was stopped, and then quits, whatever this returns, unless
`ctrl_c_quits` says otherwise.

```rust
fn fps(&self) -> u32
```

The most frames a second to draw: the rate of `Frame::animate`, and the most any
`Frame::animate_fps` gets. `tinsel::fps` unless changed. It's asked
again after every frame, so an app can change it as it goes.

```rust
fn title(&self) -> Option<String>
```

The terminal window's title while the app runs, such as the app's name and what it
shows. Left alone unless changed; the old title comes back when the app quits.

```rust
fn ctrl_c_quits(&self) -> bool
```

Whether Ctrl-C ends the app after `event` has seen it. Yes unless
changed; an app that says no gets it as an ordinary key.

```rust
fn mouse(&self) -> bool
```

Whether to report clicks, drags and the scroll wheel. Off unless changed, since while it's on
the terminal can't select text with the mouse.

## run

`tinsel::app::run` · fn

```rust
pub fn run<A: App>(mut app: A) -> io::Result<A>
```

Run an app full-screen until it quits, then hand it back, so you can read what was chosen.

The screen is put back as it was afterwards, whether the app quits, returns an error or
panics. If the terminal goes away (its window closed), that's the error. When stdout
isn't a terminal, one frame is printed instead, at the terminal's size (or 80×24), after
the app is told that size with an `Event::Resize`, and the app is returned straight
away.

One app runs at a time: the screen and keyboard are the whole process's, so `run` called
while another app is running (from its `App::event`, or another thread) is an error, and
the app already running carries on as it was. To show something else for a while, draw
it in the same app, or hand the terminal over with `suspend`.

A panic on another thread while the app runs (in a `Job`'s work, say) leaves the app
running, and its message is kept until the app has left the screen, rather than written
over what the app shows.

**Errors**

An I/O error if the terminal can't be set up or drawn on, or once it goes away (its window
closed), or if another app is already running. The terminal is put back as it was either
way.

## run_inline

`tinsel::app::run_inline` · fn

```rust
pub fn run_inline<A: App>(mut app: A, rows: usize) -> io::Result<A>
```

Run an app in `rows` rows below the prompt, rather than on a screen of its own, until it
quits, then hand it back. What it last drew stays where it was, in the terminal's
scrollback with everything before it, and the prompt comes back below.

It's as `run` in every other way, with two differences: there's no mouse, as a mouse
reports rows counted from the top of the screen and an inline app doesn't know which row
it starts on; and pictures (`Frame::image`) and the window's colour
(`Frame::set_window_color`) are left out, as they'd reach past its rows. `rows` is
kept to the terminal's height, and the app is told its size as `rows` tall.

```rust
use tinsel::app::{self, App, Frame, List};

struct Pick(usize);

impl App for Pick {
    fn view(&self, frame: &mut Frame) {
        frame.render(frame.area(), List::new(["api", "worker", "cron"]).selected(self.0));
    }
}

app::run_inline(Pick(0), 3)?;
```

**Errors**

As `run`'s.

## Waker

`tinsel::app::Waker` · struct

```rust
pub struct Waker
```

Wakes the running app from another thread, so it can show what changed straight away,
without polling for it. Make one whenever you like (before `run` is fine), clone it
into every thread that needs it, and call `wake` when there's something
new: the app gets an `Event::Wake` at once, and is drawn again. So an app can sleep
until a result arrives and show it the moment it does.

The wake says only that something happened. To hand the result over, send it down your
own channel and read it on `Event::Wake`:

```rust
use std::sync::mpsc;
use tinsel::app::{self, App, Event, Flow, Frame, Waker};

struct Status {
    results: mpsc::Receiver<String>,
    latest: String,
}

impl App for Status {
    fn view(&self, frame: &mut Frame) {
        frame.print(frame.area(), 0, &self.latest);
    }

    fn event(&mut self, event: &Event) -> Flow {
        if *event == Event::Wake {
            self.latest = self.results.try_iter().last().unwrap_or_default();
        }
        Flow::Continue
    }
}

let (tx, rx) = mpsc::channel();
let waker = Waker::new();
std::thread::spawn(move || {
    tx.send("all healthy".to_string()).unwrap();
    waker.wake();
});
app::run(Status { results: rx, latest: "checking…".into() })?;
```

**Methods**

```rust
pub fn new() -> Self
```

A waker for whichever app is running, or the next one to start.

```rust
pub fn wake(&self)
```

Send the app an `Event::Wake`. Wakes that come quicker than the app handles them
arrive as one; a wake before the app starts arrives as it starts.

## size

`tinsel::app::size` · fn

```rust
pub fn size() -> (usize, usize)
```

The running app's screen, as `(width, height)` in columns and rows: the size its frames
are drawn at, for working out a page's height in `App::event`. Outside a running app,
the terminal's size (80×24 when there's no terminal).

```rust
let (width, height) = tinsel::app::size();
assert!(width > 0 && height > 0);
```

## redraw

`tinsel::app::redraw` · fn

```rust
pub fn redraw()
```

Send the whole screen again with the next frame, colours and cursor included, as after
`suspend`: for a terminal that may have lost track of what it shows. Works from any
thread: called from another, it wakes the app to draw. Does nothing when no app is running.

```rust
tinsel::app::redraw();
```

## time

`tinsel::app::time` · fn

```rust
pub fn time() -> f64
```

Seconds since the app started, on the same clock as `Frame::time`, so something that
happens in `App::event` can be animated from that moment in `App::view` (a
`Modal` rising into place). 0 when no app is running, as in tests.

```rust
assert_eq!(tinsel::app::time(), 0.0);
```

## snapshot

`tinsel::app::snapshot` · fn

```rust
pub fn snapshot<A: App + ?Sized>(app: &A, width: usize, height: usize) -> Block
```

One frame of an app at `width` by `height`, as text: for tests, and for printing what a
dashboard shows into a log.

```rust
use tinsel::app::{App, Frame, Panel};

struct Hello;

impl App for Hello {
    fn view(&self, frame: &mut Frame) {
        frame.render(frame.area(), Panel::new("hello").body("hi there"));
    }
}

tinsel::set_color_mode(tinsel::ColorMode::None);
let shown = tinsel::app::snapshot(&Hello, 16, 3).plain();
assert_eq!(shown.lines().nth(1), Some("│ hi there     │"));
```

## Keymap

`tinsel::app::Keymap` · enum

```rust
pub enum Keymap
```

Which keys move through a list or scroll a view, for `navigate`, `Scroll` and
`GridState`. Both have ↑↓ a step at a time, Page Up/Down a page, Home/End to the ends
and the scroll wheel.

**Variants**

```rust
Arrows,
```

The arrows and the keys above them, and nothing else, so letters are left free for
typing or the app's own shortcuts.

```rust
Vim,
```

Those, and vim's j/k a step at a time and g/G to the ends. The default for a
`Scroll` and a `GridState`.

```rust
Picker,
```

For a list under a box being typed into, as in a file picker: the arrows and the
keys above them, and Ctrl-N, Ctrl-J and Tab a step down, Ctrl-P, Ctrl-K and
Shift-Tab a step up, leaving every letter for the box.

## navigate

`tinsel::app::navigate` · fn

```rust
pub fn navigate(selected: &mut usize, len: usize, event: &Event, keymap: Keymap) -> bool
```

Move a selection through a list of `len` things in response to an event, with the keys
`keymap` names: ↑↓ one at a time, Page Up/Down ten, Home/End to the ends and the scroll
wheel, and j/k and g/G too with `Keymap::Vim`. Returns whether it moved. Made for
`List`, but works for anything with a position.

```rust
use tinsel::app::{Event, Key, Keymap, navigate};

let mut selected = 0;
navigate(&mut selected, 3, &Event::Key(Key::Down), Keymap::Arrows);
navigate(&mut selected, 3, &Event::Key(Key::Char('G')), Keymap::Vim);
assert_eq!(selected, 2);
assert!(!navigate(&mut selected, 3, &Event::Key(Key::Char('k')), Keymap::Arrows));
```

## keep_in_view

`tinsel::app::keep_in_view` · fn

```rust
pub fn keep_in_view(top: usize, selected: usize, rows: usize) -> usize
```

The first row to show of a list scrolled to `top`, `rows` tall, so that `selected` is
in view, scrolling as little as it can: for a list whose selection moves by more than
the keys `navigate` knows, or that changes under it as a filter is typed.

```rust
use tinsel::app::keep_in_view;

assert_eq!(keep_in_view(0, 3, 10), 0, "already showing");
assert_eq!(keep_in_view(0, 12, 10), 3, "just far enough to show it at the bottom");
assert_eq!(keep_in_view(8, 2, 10), 2, "or at the top");
```

## suspend

`tinsel::app::suspend` · fn

```rust
pub fn suspend<T>(f: impl FnOnce() -> T) -> io::Result<T>
```

Leave the full-screen app for a moment, to run something that needs the terminal as it
normally is: a command that asks for a password, opens an editor, or prints a sign-in
link and waits. The screen and keyboard are handed back, `f` runs, and then the app takes
them again and redraws from scratch. Call it from `App::event`.

While `f` runs, Ctrl-C goes to the commands it starts, not the app. If `f` panics, the
terminal is left as it should be. If the app can't take the terminal back afterwards,
that's the error, and the app should quit. Outside a running app (in tests, say) `f`
simply runs.

```rust
use std::process::Command;
use tinsel::app::{self, App, Event, Flow, Frame, Key};

struct Account {
    signed_in: bool,
}

impl App for Account {
    fn view(&self, frame: &mut Frame) {
        let state = if self.signed_in { "signed in" } else { "s to sign in" };
        frame.print(frame.area(), 0, state);
    }

    fn event(&mut self, event: &Event) -> Flow {
        match event {
            Event::Key(Key::Char('s')) => {
                let login = app::suspend(|| Command::new("my-cli").arg("login").status());
                self.signed_in = matches!(login, Ok(Ok(status)) if status.success());
            }
            Event::Key(Key::Char('q')) => return Flow::Quit,
            _ => {}
        }
        Flow::Continue
    }
}
```

**Errors**

An I/O error if the app can't take the terminal back afterwards.

