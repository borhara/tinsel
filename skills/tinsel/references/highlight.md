<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::highlight

On this page: `IntoLang`, `Lang`.

Just enough syntax colouring for code excerpts: keywords, strings, numbers, comments, and
keys in config files. One line at a time, so a string or comment that spans lines is only
coloured on its first.

## IntoLang

`tinsel::highlight::IntoLang` · trait

```rust
pub trait IntoLang: sealed::Sealed
```

Anything `Code::lang` accepts: a `Lang`, or a language's name. Sealed: tinsel decides
what counts, so it can add more without breaking anything.

**Methods**

```rust
fn into_lang(self) -> Option<Lang>
```

The language, if it's one tinsel knows.

## Lang

`tinsel::highlight::Lang` · enum

```rust
pub enum Lang
```

A language `Code` excerpts know how to colour.

**Variants**

```rust
Rust,
```

Rust.

```rust
Toml,
```

TOML.

```rust
Json,
```

JSON.

```rust
Yaml,
```

YAML.

```rust
Shell,
```

Shell scripts and commands.

```rust
Python,
```

Python.

```rust
JavaScript,
```

JavaScript and TypeScript.

**Methods**

```rust
pub fn from_name(name: &str) -> Option<Lang>
```

The language with this name or file extension (`rust` or `rs`, `toml`, `json`,
`yaml` or `yml`, `sh`/`bash`/`zsh`/`shell`, `python` or `py`, `js`/`ts`/`javascript`).

```rust
pub fn from_path(path: &str) -> Option<Lang>
```

The language a file is written in, from its extension.

```rust
pub fn highlight(self, line: &str) -> String
```

One line of source coloured as this language: keywords, strings, numbers, comments,
and keys in config files. Each line is coloured on its own, so a string or comment that
spans lines is only coloured on its first. Without colour it comes back as it was.

```rust
use tinsel::Lang;

let line = Lang::Rust.highlight("let x = 1; // one");
assert_eq!(tinsel::text::strip_ansi(&line), "let x = 1; // one");
```

