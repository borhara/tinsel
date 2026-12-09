<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::keys

On this page: `Key`, `NamedKey`, `Mods`.

The keys someone can press, shared by apps and the questions prompts ask: apps read them
from the terminal, and prompts are scripted with them in tests. `app`
has them too, as `app::Key` and the rest.

## Key

`tinsel::keys::Key` · enum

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

## NamedKey

`tinsel::keys::NamedKey` · enum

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

## Mods

`tinsel::keys::Mods` · struct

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

