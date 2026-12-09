<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# Tables, trees and charts

On this page: `Block`, `bars`, `heatmap`, `histogram`, `meter`, `sparkline`, `Align`, `Border`, `Table`, `Tree`.

## Block

`tinsel::Block` · struct

```rust
pub struct Block
```

Several lines of output that travel together.

Every multi-line component in tinsel returns a `Block` (`Table`,
`Tree`, `Card`, `callout`, …), so they all
work the same way: print it, `println!` it, or take its lines and arrange them yourself.

```rust
use tinsel::{Block, pairs};

let block: Block = pairs(&[("region", "eu-west-2"), ("memory", "512 MB")]);
block.print();                    // print it
println!("{block}");              // or format it
assert_eq!(block.len(), 2);       // or look inside
```

**Methods**

```rust
pub fn new() -> Self
```

An empty block.

```rust
pub fn push(&mut self, line: impl Into<String>)
```

Add a line to the end.

```rust
pub fn extend(&mut self, other: Block)
```

Add every line of another block to the end.

```rust
pub fn lines(&self) -> &[String]
```

The lines, still styled.

```rust
pub fn into_lines(self) -> Vec<String>
```

The lines, owned.

```rust
pub fn len(&self) -> usize
```

How many lines there are.

```rust
pub fn is_empty(&self) -> bool
```

Whether there are no lines at all.

```rust
pub fn plain(&self) -> String
```

The text without any colour or styling, lines joined with `\n`. Handy in tests.

```rust
pub fn print(&self)
```

Print every line to stdout (or the `Target`). With `Output::Json` the block is
one `{"event":"block","lines":[…]}` event instead.

```rust
pub fn eprint(&self)
```

Print every line to stderr (or, as JSON, to stdout like everything else).

```rust
pub fn page(&self)
```

Print the block through a pager (`$PAGER`, or `less`) if it's taller than the
terminal, so it can be scrolled and searched; otherwise just print it. Colours are
kept (`less -R`).

```rust
tinsel::markdown(include_str!("../CHANGELOG.md")).page();
```

```rust
pub fn html(&self) -> String
```

The block as a web page that looks just like it does in the terminal, colours and all,
as `Frame::html` draws a frame. Draw the block in colour
(see `set_color_mode`) to see them.

```rust
let page = tinsel::pairs(&[("url", "https://example.com/?a=1&b=2")]).html();
assert!(page.contains("a=1&amp;b=2"));
```

```rust
pub fn html_pre(&self) -> String
```

The block as a `<pre>` element, styled inline so it can go anywhere in a page. See
`html`.

```rust
let pre = tinsel::Block::from(vec!["<b>".to_string()]).html_pre();
assert!(pre.ends_with("&lt;b&gt;</pre>"));
```

## bars

`tinsel::bars` · fn

```rust
pub fn bars(rows: &[(&str, f64)], width: usize) -> Block
```

A horizontal bar per label, scaled to the largest value, with the value at the end. A
value that isn't a number gets an empty bar and `–`, and an infinite one a full bar.

## heatmap

`tinsel::heatmap` · fn

```rust
pub fn heatmap(rows: &[(&str, &[f64])]) -> Block
```

A grid of values as shaded cells, darkest for the smallest: activity by day, load by hour.
Each row is a label and its values; all rows share one scale. A value that isn't a
finite number leaves its cell empty.

```rust
tinsel::heatmap(&[
    ("mon", &[0.0, 2.0, 5.0, 9.0, 4.0]),
    ("tue", &[1.0, 3.0, 8.0, 7.0, 2.0]),
]).print();
```

## histogram

`tinsel::histogram` · fn

```rust
pub fn histogram(values: &[f64], bins: usize, height: usize) -> Block
```

How values are spread: `bins` columns, `height` rows tall, with the range underneath.
Values that aren't finite numbers are left out.

```rust
let latencies = [12.0, 14.0, 15.0, 15.5, 16.0, 18.0, 22.0, 41.0];
tinsel::histogram(&latencies, 8, 4).print();
```

## meter

`tinsel::meter` · fn

```rust
pub fn meter(label: &str, value: f64, max: f64, width: usize) -> String
```

A labelled gauge that warms from rose to amber to red as it fills: disk, memory, quotas.
A value that isn't a number, or a `max` that isn't a finite number above zero, leaves it
empty, with `–` for the percentage.

## sparkline

`tinsel::sparkline` · fn

```rust
pub fn sparkline(values: &[f64]) -> String
```

Values as a row of rising blocks, taller ones brighter: `▁▂▄▇▅▃`. A value that isn't a
finite number (NaN, for a reading that's missing) leaves a gap.

```rust
tinsel::set_color_mode(tinsel::ColorMode::None);
assert_eq!(tinsel::sparkline(&[1.0, f64::NAN, 3.0]), "▁ █");
```

## Align

`tinsel::Align` · enum

```rust
pub enum Align
```

Which side of a column cells hug.

**Variants**

```rust
Left,
```

Text hugs the left edge: the default for words.

```rust
Right,
```

Text hugs the right edge: the default for numbers.

## Border

`tinsel::Border` · enum

```rust
pub enum Border
```

How a `Table` is framed.

**Variants**

```rust
None,
```

No frame: a dotted rule under the header and space between columns. The default.

```rust
Rounded,
```

A soft rounded frame around the whole table, with space (not lines) between columns.

```rust
Square,
```

A grid: square corners and lines between every column, for when cells need edges.

## Table

`tinsel::Table` · struct

```rust
pub struct Table
```

Rows under a header, columns sized to their widest cell. Columns of numbers right-align
on their own; cells can be styled (badges, coloured text) and still line up.

```rust
use tinsel::{Border, Table};

Table::new(["app", "status", "size"])
    .row(["core", "live", "34.2 MB"])
    .row(["queue", "building", "12.8 MB"])
    .sort_by(2)               // numerically, units and all
    .highlight_row(0)         // the first row, after sorting
    .footer(["2 services", "", "47.0 MB"])
    .border(Border::Rounded)
    .print();
```

**Methods**

```rust
pub fn new<S: Into<String>>(headers: impl IntoIterator<Item = S>) -> Self
```

A table with these column headers.

```rust
pub fn row<S: Into<String>>(mut self, cells: impl IntoIterator<Item = S>) -> Self
```

Add a row of cells. Cells can be plain or styled (a `badge`, say).
A row can have fewer cells than there are headers (the rest show `·`), but not more:
debug builds stop there and say so.

```rust
pub fn footer<S: Into<String>>(mut self, cells: impl IntoIterator<Item = S>) -> Self
```

A closing row under a rule, for totals.

```rust
pub fn align(mut self, column: usize, align: Align) -> Self
```

Override the automatic alignment of one column.

```rust
pub fn max_width(mut self, column: usize, cols: usize) -> Self
```

Cut cells in a column to at most `cols` wide, ending in `…`.

```rust
pub fn wrap(mut self, column: usize, cols: usize) -> Self
```

Wrap cells in a column onto more lines once they're wider than `cols`.

```rust
pub fn border(mut self, border: Border) -> Self
```

Draw a frame around the table (default: `Border::None`).

```rust
pub fn title(mut self, title: impl Into<String>) -> Self
```

A title, set into the top border (or above the table, without one).

```rust
pub fn striped(mut self) -> Self
```

Tint every other row faintly, to help the eye along wide tables.

```rust
pub fn blank_cells(mut self) -> Self
```

Leave empty body cells blank, instead of marking each with a muted `·`.

```rust
use tinsel::Table;

tinsel::set_color_mode(tinsel::ColorMode::None);
let table = Table::new(["name", "note"]).row(["api", ""]).blank_cells();
assert_eq!(table.lines().plain(), "  name   note\n  ┈┈┈┈┈┈┈┈┈┈┈\n  api");
```

```rust
pub fn highlight_row(mut self, index: usize) -> Self
```

Pick out row `index` (counting rows added so far, from 0) in the accent colour, on a
soft tint, with a little `✦` beside it. Highlighted rows stay highlighted when sorted.

```rust
pub fn sort_by(mut self, column: usize) -> Self
```

Sort the rows added so far by a column, smallest first. Columns of numbers sort by
value, understanding units: `900 KB` comes before `1.2 MB`, `45s` before `1m05s`.

```rust
pub fn sort_by_desc(mut self, column: usize) -> Self
```

Like `sort_by`, largest first.

```rust
pub fn lines(&self) -> Block
```

The table as lines.

```rust
pub fn print(&self)
```

Print the table.

## Tree

`tinsel::Tree` · struct

```rust
pub struct Tree
```

A hierarchy drawn with thin guides. Branches are brighter than leaves.

```rust
use tinsel::Tree;
Tree::new("my-app")
    .child(Tree::new("core").leaf("src").leaf("tests"))
    .leaf("README.md")
    .print();
```

**Methods**

```rust
pub fn new(label: impl Into<String>) -> Self
```

A tree (or branch) with this label and no children yet.

```rust
pub fn child(mut self, tree: Tree) -> Self
```

Add a branch with children of its own.

```rust
pub fn leaf(self, label: impl Into<String>) -> Self
```

Add a child with no children.

```rust
pub fn label(&self) -> &str
```

Its label.

```rust
pub fn children(&self) -> &[Tree]
```

Its children, in the order they were added.

```rust
pub fn get(&self, path: &[usize]) -> Option<&Tree>
```

The branch at `path`, the index of each child on the way down: itself for `[]`, its
second child's first for `[1, 0]`. `None` if there's no branch there.

```rust
use tinsel::Tree;

let tree = Tree::new("my-app").child(Tree::new("src").leaf("main.rs"));
assert_eq!(tree.get(&[0, 0]).map(Tree::label), Some("main.rs"));
assert!(tree.get(&[1]).is_none());
```

```rust
pub fn lines(&self) -> Block
```

The tree as lines.

```rust
pub fn print(&self)
```

Print the tree.

