<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# Text, code and JSON

On this page: `Help`, `JsonError`, `json`, `Code`, `badge`, `columns`, `diff`, `link`, `pairs`.

## Help

`tinsel::Help` · struct

```rust
pub struct Help
```

A program's help: name, what it does, usage, then groups of commands, options and
examples, all aligned and wrapped to the terminal.

`animate` prints it with a short entrance (lines fade in one after
another while the name shimmers) when stdout is a terminal, and plainly otherwise. Either
way, the ✦ beside the name is left blinking, so it keeps twinkling in
terminals that support it after your program has exited.

```rust
use tinsel::Help;

Help::new("deploy", "ship an app to the cloud")
    .version("1.4.0")
    .usage("deploy [OPTIONS] <APP>")
    .command("status", "what's running where")
    .command("logs [--since 5m]", "recent logs")
    .flag("--region <NAME>", "where to deploy (default: eu-west-2)")
    .flag("-q, --quiet", "only print problems")
    .example("deploy my-app --region us-east-1", "ship to the US east region")
    .footer("docs: https://example.com/deploy")
    .print();
```

**Methods**

```rust
pub fn new(name: impl Into<String>, about: impl Into<String>) -> Self
```

Help for `name`, which does `about`.

```rust
pub fn version(mut self, version: impl Into<String>) -> Self
```

The version, shown beside the name.

```rust
pub fn usage(mut self, line: impl Into<String>) -> Self
```

A usage line, like `deploy [OPTIONS] <APP>`. Call again for more than one.

```rust
pub fn group(mut self, title: impl Into<String>) -> Self
```

Start a new group of items under `title`. `item` adds to it.

```rust
pub fn item(mut self, left: impl Into<String>, right: impl Into<String>) -> Self
```

Add a row to the latest group: what to type on the left (`<args>` and `[optional]`
parts are dimmed), what it does on the right.

```rust
pub fn command(self, name: impl Into<String>, about: impl Into<String>) -> Self
```

Add a subcommand, to the "commands" group.

```rust
pub fn flag(self, flag: impl Into<String>, about: impl Into<String>) -> Self
```

Add a flag or option, to the "options" group.

```rust
pub fn example(self, command: impl Into<String>, about: impl Into<String>) -> Self
```

Add an example command line and what it does, to the "examples" group.

```rust
pub fn footer(mut self, text: impl Into<String>) -> Self
```

A closing line: where the docs are, how to report bugs.

```rust
pub fn lines(&self) -> Block
```

The help as lines.

```rust
pub fn print(&self)
```

Print the help.

```rust
pub fn animate(&self)
```

Print the help with a short entrance on a terminal (about a second); just print it
anywhere else.

## JsonError

`tinsel::JsonError` · struct

```rust
pub struct JsonError
```

Why `json` couldn't read its input, and where.

**Methods**

```rust
pub fn line(&self) -> usize
```

The line the problem is on, from 1.

```rust
pub fn column(&self) -> usize
```

The column, from 1, counted in characters.

```rust
pub fn message(&self) -> &str
```

What was wrong, without where: "expected a value", say.

## json

`tinsel::json` · fn

```rust
pub fn json(src: &str) -> Result<Block, JsonError>
```

JSON text indented and coloured: keys in blush, strings in sage, numbers in amber,
`true`/`false`/`null` in rose. Short arrays of plain values stay on one line. Key order
and the exact text of strings and numbers are kept.

```rust
let pretty = tinsel::json(r#"{"name":"my-app","ports":[80,443],"tls":true}"#)?;
pretty.print();
assert_eq!(pretty.plain().lines().nth(2), Some(r#"    "ports": [80, 443],"#));
```

**Errors**

A `JsonError` saying what's wrong and where, if `src` isn't valid JSON.

## Code

`tinsel::Code` · struct

```rust
pub struct Code
```

Source lines with numbers in a gutter, and optionally one line marked, with a caret under
the part that matters: the shape compilers use for errors.

```rust
use tinsel::Code;

let src = "fn main() {\n    run();\n}";
let excerpt = Code::new(src).first_line(12).highlight_line(13);
excerpt.print();
assert!(excerpt.lines().plain().contains("13 ›     run();"));
```

`Code::around` cuts the excerpt out of a whole file for you:

```rust
use tinsel::Code;

let config = "[server]\nport = \"eighty\"\nhost = \"0.0.0.0\"\n";
let excerpt = Code::around(config, 2, 1).path("app.toml").caret(8, 8, "expected a number");
assert!(excerpt.lines().plain().contains("^^^^^^^^ expected a number"));
```

**Methods**

```rust
pub fn new(src: impl Into<String>) -> Self
```

An excerpt of `src`, numbered from 1.

```rust
pub fn around(file: &str, line: usize, context: usize) -> Self
```

The lines around line `line` of a whole file (`context` lines either side), with
`line` marked.

```rust
pub fn first_line(mut self, n: usize) -> Self
```

Number the first line of the excerpt as `n`, as when showing lines from inside a file.

```rust
pub fn highlight_line(mut self, n: usize) -> Self
```

Mark line `n` (in the same numbering as the gutter).

```rust
pub fn path(mut self, path: impl Into<String>) -> Self
```

Name the file the excerpt comes from, shown above it with the marked line's number.
If its extension is one tinsel knows (`Lang`), the code is coloured as that language.

```rust
pub fn lang(mut self, lang: impl IntoLang) -> Self
```

Colour the code as a language: keywords, strings, numbers, comments and config keys.
Takes a `Lang` or a name like `"rust"` or `"toml"`; a name tinsel doesn't know
leaves the code plain.

```rust
tinsel::Code::new("let port = 8080; // default").lang("rust").print();
```

```rust
pub fn numbers(mut self, show: bool) -> Self
```

Leave out the line numbers, keeping a plain bar down the left (default: numbered).

```rust
pub fn caret(mut self, col: usize, len: usize, label: impl Into<String>) -> Self
```

Underline `len` characters of the marked line, starting at column `col` (from 1), with
a short label beside the carets.

```rust
pub fn lines(&self) -> Block
```

The excerpt as lines.

```rust
pub fn print(&self)
```

Print the excerpt.

## badge

`tinsel::badge` · fn

```rust
pub fn badge(color: Rgb, label: &str) -> String
```

A small pill: ` live ` on a soft tint of the colour, with the colour as its text.

```rust
use tinsel::{badge, palette};
println!("{} {}", badge(palette::ROSE, "live"), badge(palette::AMBER, "beta"));
```

## columns

`tinsel::columns` · fn

```rust
pub fn columns(items: &[&str]) -> Block
```

Items laid out in as many columns as fit, filling down then across, like `ls`.

```rust
tinsel::columns(&["Cargo.toml", "README.md", "src", "target"]).print();
```

## diff

`tinsel::diff` · fn

```rust
pub fn diff(old: &str, new: &str) -> Block
```

A line diff between two texts: removed lines in red, added in sage, unchanged dim.

```rust
let d = tinsel::diff("memory = 256\n", "memory = 512\n");
assert_eq!(d.plain(), "  -  memory = 256\n  +  memory = 512");
```

## link

`tinsel::link` · fn

```rust
pub fn link(label: &str, url: &str) -> String
```

A clickable link in terminals that support them (OSC 8); just the label elsewhere.

```rust
println!("docs: {}", tinsel::link("tinsel on docs.rs", "https://docs.rs/tinsel"));
```

## pairs

`tinsel::pairs` · fn

```rust
pub fn pairs(pairs: &[(&str, &str)]) -> Block
```

Keys in a muted column as wide as the longest, values beside them.

```rust
tinsel::pairs(&[("region", "eu-west-2"), ("memory", "512 MB")]).print();
```

