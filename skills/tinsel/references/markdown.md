<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::markdown

On this page: `markdown`, `wrapped`.

Markdown drawn for the terminal, in tinsel's colours: for changelogs, long help text and
what's-new notes. `markdown` wraps it to the terminal, and
`wrapped` to a width of your own.

## markdown

`tinsel::markdown::markdown` · fn

```rust
pub fn markdown(src: &str) -> Block
```

Markdown as styled lines, wrapped to the terminal: headings, paragraphs, lists (nested,
numbered, and task lists), quotes, rules, tables, and fenced code blocks coloured by
language. Inline, it understands `**bold**`, `*italic*`, `` `code` `` and `links`.

```rust
tinsel::markdown("## What's new\n\n- **Faster** builds\n- A `--json` flag").print();
```

## wrapped

`tinsel::markdown::wrapped` · fn

```rust
pub fn wrapped(src: &str, width: usize) -> Block
```

Like `markdown`, wrapped to `width` columns rather than the
terminal's: for a pane beside something else.

```rust
let narrow = tinsel::markdown::wrapped("A paragraph long enough to wrap onto a second line.", 24);
assert!(narrow.lines().len() > 1);
```

