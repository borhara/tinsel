<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::text

On this page: `Fuzzy`, `fuzzy`, `highlight`, `content_width`, `strip_ansi`, `char_width`, `width`, `pad`, `pad_left`, `truncate`, `truncate_start`, `char_width_at`, `width_with_tabs`, `wrap`.

Measuring and shaping text by what the terminal shows, not by bytes or chars:
escape codes count for nothing, CJK and emoji count for two columns, and a character
with the marks, variation selectors and joiners that build on it counts as one.

## Fuzzy

`tinsel::text::Fuzzy` · struct

```rust
pub struct Fuzzy
```

How well some text matched what was typed, from `fuzzy`: a score to rank matches by,
higher being better, and which characters matched, to highlight them.

**Fields**

```rust
pub score: i64,
```

Higher is better. Only worth comparing with other scores for the same query.

```rust
pub hits: Vec<usize>,
```

Which characters matched, counted in `char`s from 0, in order.

## fuzzy

`tinsel::text::fuzzy` · fn

```rust
pub fn fuzzy(text: &str, query: &str) -> Option<Fuzzy>
```

Whether `text` holds the letters of `query` in order, ignoring case and any spaces in
the query, and how well. Matches score higher where the letters run together, start
words (after `/`, `_`, `-`, `.` or a space, or a capital after a small letter), and fall
in the last part of a path, the file's own name; shorter texts win ties. An empty
query matches everything, the shortest first.

```rust
use tinsel::text::fuzzy;

let hit = fuzzy("src/app/main.rs", "main").unwrap();
assert_eq!(hit.hits, [8, 9, 10, 11]);
assert!(fuzzy("src/app/main.rs", "mian").is_none());
// the file's own name beats a folder's
assert!(hit.score > fuzzy("main/src/app.rs", "main").unwrap().score);
```

## highlight

`tinsel::text::highlight` · fn

```rust
pub fn highlight(
    text: &str,
    hits: &[usize],
    hit: impl Fn(&str) -> String,
    other: impl Fn(usize, &str) -> String,
) -> String
```

`text` with the characters at `hits` (counted in `char`s from 0, as `fuzzy` gives
them) drawn by `hit` and every other one by `other`, which is told where it is too: to
show what matched a search.

```rust
use tinsel::{bold, paint, palette};
use tinsel::text::{fuzzy, highlight, strip_ansi};

let name = "main.rs";
let found = fuzzy(name, "mrs").unwrap();
let shown = highlight(name, &found.hits, |s| bold(&paint(palette::ROSE, s)), |_, s| s.to_string());
assert_eq!(strip_ansi(&shown), "main.rs");
```

## content_width

`tinsel::text::content_width` · fn

```rust
pub fn content_width() -> usize
```

The width tinsel lays text out in: the terminal's, capped at 76 columns so lines stay
readable. What `markdown`, cards and messages wrap to.

## strip_ansi

`tinsel::text::strip_ansi` · fn

```rust
pub fn strip_ansi(s: &str) -> String
```

The text with every terminal escape (colours, cursor moves, hyperlinks) removed.

## char_width

`tinsel::text::char_width` · fn

```rust
pub fn char_width(c: char) -> usize
```

Columns a single character takes up, by Unicode 17's tables: two for wide (CJK and
emoji), none for combining marks, joiners, variation selectors and control characters,
one for the rest, a tab included (it's drawn as a space). Ambiguous characters take two
where the terminal draws them wide (see `ambiguous_wide`), but
for tinsel's own symbols, which go to such a terminal as ASCII. Text is
better measured with `width`, which knows that a character and what builds on it, such
as a flag's two letters or a family joined into one emoji, are drawn as one.

## width

`tinsel::text::width` · fn

```rust
pub fn width(s: &str) -> usize
```

Columns the text takes up on screen, ignoring escape codes.

## pad

`tinsel::text::pad` · fn

```rust
pub fn pad(s: &str, cols: usize) -> String
```

Pad on the right to `cols` visible columns. Styled text is fine.

## pad_left

`tinsel::text::pad_left` · fn

```rust
pub fn pad_left(s: &str, cols: usize) -> String
```

Pad on the left to `cols` visible columns, for right-aligned numbers.

## truncate

`tinsel::text::truncate` · fn

```rust
pub fn truncate(s: &str, cols: usize) -> String
```

Cut text to at most `cols` columns, ending in "…" when anything was cut. Styled text is
fine: every escape is kept, so colours opened before the cut are closed after it.

## truncate_start

`tinsel::text::truncate_start` · fn

```rust
pub fn truncate_start(s: &str, cols: usize) -> String
```

Cut text to at most `cols` columns from the front, starting with "…" when anything was
cut: for a path, whose end says the most. Styled text is fine, as for `truncate`.

```rust
use tinsel::text::truncate_start;

assert_eq!(truncate_start("src/app/main.rs", 10), "…p/main.rs");
assert_eq!(truncate_start("main.rs", 10), "main.rs");
```

## char_width_at

`tinsel::text::char_width_at` · fn

```rust
pub fn char_width_at(c: char, column: usize, tab_stop: usize) -> usize
```

Columns a character takes up when it's drawn at `column` (counted from 0): a tab reaches
the next tab stop, every `tab_stop` columns, and anything else is as wide as
`char_width` says.

```rust
use tinsel::text::char_width_at;

assert_eq!(char_width_at('\t', 0, 4), 4);
assert_eq!(char_width_at('\t', 6, 4), 2);
assert_eq!(char_width_at('漢', 6, 4), 2);
```

## width_with_tabs

`tinsel::text::width_with_tabs` · fn

```rust
pub fn width_with_tabs(s: &str, tab_stop: usize) -> usize
```

Columns the text takes up with its tabs reaching the next tab stop, every `tab_stop`
columns, as an editor shows them. Escape codes count for nothing, as for `width`.

```rust
assert_eq!(tinsel::text::width_with_tabs("a\tb", 4), 5);
assert_eq!(tinsel::text::width_with_tabs("\t\t", 8), 16);
```

## wrap

`tinsel::text::wrap` · fn

```rust
pub fn wrap(s: &str, cols: usize) -> Vec<String>
```

Word-wrap plain text to `cols` columns. Words longer than a line are broken, between
characters and never inside one.

