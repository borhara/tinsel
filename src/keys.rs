//! The keys someone can press, shared by apps and the questions prompts ask: apps read them
//! from the terminal, and prompts are scripted with them in tests. [`app`](crate::app)
//! has them too, as `app::Key` and the rest.

/// A key someone pressed.
///
/// Keys pressed on their own are their own variants, so `Key::Up`, `Key::Char('x')` and
/// `Key::Ctrl('r')` match as you'd expect. For a shortcut held with modifiers, match on
/// [`Key::unmodified`], which key, and [`Key::mods`], what was held with it, rather than on
/// the variant it comes as.
///
/// ```
/// use tinsel::app::{Key, Mods};
///
/// fn shortcut(key: Key) -> Option<&'static str> {
///     match (key.unmodified(), key.mods()) {
///         (Key::Left, m) if m == Mods::CTRL => Some("back a word"),
///         (Key::Tab, m) if m == Mods::SHIFT => Some("previous field"),
///         (Key::Char('x'), m) if m == Mods::CTRL | Mods::ALT => Some("cut"),
///         _ => None,
///     }
/// }
///
/// assert_eq!(shortcut(Key::BackTab), Some("previous field"));
/// ```
///
/// Underneath, a key held with modifiers comes as one of these:
///
/// - Alt (Option on a Mac, where the terminal sends it as Meta) and a character is
///   [`Key::Alt`]: `Key::Alt('b')`.
/// - Any other key held with Shift, Alt or Ctrl is [`Key::Mod`], the modifiers and the key:
///   Ctrl-← is `Key::Mod(Mods::CTRL, NamedKey::Left)`, Shift-Alt-↑ is
///   `Key::Mod(Mods::SHIFT | Mods::ALT, NamedKey::Up)`. Shift-Tab stays [`Key::BackTab`].
/// - A character held with modifiers that have no variant of their own, Ctrl-Shift-a,
///   Ctrl-Alt-x or Ctrl-1, is [`Key::Chord`]. Only terminals that speak the kitty keyboard
///   protocol (kitty, Ghostty, WezTerm, foot, iTerm2, Alacritty) send these, and in those an
///   app also hears Ctrl-I, Ctrl-M and Ctrl-[ as themselves rather than Tab, Enter and Esc.
///
/// ```
/// use tinsel::app::{Key, Mods, NamedKey};
///
/// let key = Key::Mod(Mods::CTRL, NamedKey::Left);
/// assert!(matches!(key, Key::Mod(m, NamedKey::Left) if m.ctrl()));
/// assert_eq!(key.unmodified(), Key::Left);
/// assert_eq!(Key::modified(NamedKey::Up, Mods::NONE), Key::Up);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Key {
    /// A printable character, space included.
    Char(char),
    /// Ctrl and a letter, as the lowercase letter. Ctrl-C is `Ctrl('c')`.
    Ctrl(char),
    /// Alt (or Meta, or Option) and a character, as typed: Alt-Shift-x is `Alt('X')`.
    Alt(char),
    /// Return.
    Enter,
    /// Tab.
    Tab,
    /// Shift-Tab.
    BackTab,
    /// Backspace.
    Backspace,
    /// Forward delete.
    Delete,
    /// Escape, on its own.
    Esc,
    /// ↑
    Up,
    /// ↓
    Down,
    /// ←
    Left,
    /// →
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// A function key, F1 to F24.
    F(u8),
    /// A key that isn't a character, held with modifiers (never [`Mods::NONE`]).
    Mod(Mods, NamedKey),
    /// A character held with modifiers that [`Key::Ctrl`] and [`Key::Alt`] don't cover:
    /// Ctrl-Shift-a is `Chord(Mods::CTRL | Mods::SHIFT, 'a')`, a letter always lowercase.
    /// Only some terminals can send these (see [`Key`]).
    Chord(Mods, char),
}

impl Key {
    /// `key` held with `mods`, as the terminal would send it: the plain variant with no
    /// modifiers, [`Key::BackTab`] for Shift-Tab, and [`Key::Mod`] otherwise.
    pub fn modified(key: NamedKey, mods: Mods) -> Key {
        if mods.is_empty() {
            return key.into();
        }
        if mods == Mods::SHIFT && key == NamedKey::Tab {
            return Key::BackTab;
        }
        Key::Mod(mods, key)
    }

    /// The modifiers held with this key: Ctrl for [`Key::Ctrl`], Alt for [`Key::Alt`],
    /// Shift for [`Key::BackTab`], none for the rest.
    pub fn mods(self) -> Mods {
        match self {
            Key::Ctrl(_) => Mods::CTRL,
            Key::Alt(_) => Mods::ALT,
            Key::BackTab => Mods::SHIFT,
            Key::Mod(mods, _) | Key::Chord(mods, _) => mods,
            _ => Mods::NONE,
        }
    }

    /// The key without its modifiers: Ctrl-← is ←, Alt-b and Ctrl-B are `Char('b')`,
    /// Shift-Tab is Tab.
    #[must_use]
    pub fn unmodified(self) -> Key {
        match self {
            Key::Ctrl(c) | Key::Alt(c) | Key::Chord(_, c) => Key::Char(c),
            Key::BackTab => Key::Tab,
            Key::Mod(_, key) => key.into(),
            key => key,
        }
    }
}

/// Keys that aren't characters, for [`Key::Mod`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NamedKey {
    /// Return.
    Enter,
    /// Tab.
    Tab,
    /// Backspace.
    Backspace,
    /// Forward delete.
    Delete,
    /// ↑
    Up,
    /// ↓
    Down,
    /// ←
    Left,
    /// →
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// A function key, F1 to F24.
    F(u8),
}

impl From<NamedKey> for Key {
    fn from(key: NamedKey) -> Key {
        match key {
            NamedKey::Enter => Key::Enter,
            NamedKey::Tab => Key::Tab,
            NamedKey::Backspace => Key::Backspace,
            NamedKey::Delete => Key::Delete,
            NamedKey::Up => Key::Up,
            NamedKey::Down => Key::Down,
            NamedKey::Left => Key::Left,
            NamedKey::Right => Key::Right,
            NamedKey::Home => Key::Home,
            NamedKey::End => Key::End,
            NamedKey::PageUp => Key::PageUp,
            NamedKey::PageDown => Key::PageDown,
            NamedKey::F(n) => Key::F(n),
        }
    }
}

/// Which of Shift, Alt and Ctrl were held, for [`Key::Mod`] and
/// [`Mouse::mods`](crate::app::Mouse::mods). Combine them with `|`; the constants work in
/// patterns too.
///
/// ```
/// use tinsel::app::Mods;
///
/// let held = Mods::CTRL | Mods::SHIFT;
/// assert!(held.ctrl() && held.shift() && !held.alt());
/// assert!(held.contains(Mods::CTRL));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mods(u8);

impl Mods {
    /// Nothing held.
    pub const NONE: Mods = Mods(0);
    /// Shift.
    pub const SHIFT: Mods = Mods(1);
    /// Alt, Meta or Option: terminals don't tell them apart.
    pub const ALT: Mods = Mods(2);
    /// Ctrl.
    pub const CTRL: Mods = Mods(4);

    /// Whether Shift was held.
    pub fn shift(self) -> bool {
        self.contains(Mods::SHIFT)
    }

    /// Whether Alt was held.
    pub fn alt(self) -> bool {
        self.contains(Mods::ALT)
    }

    /// Whether Ctrl was held.
    pub fn ctrl(self) -> bool {
        self.contains(Mods::CTRL)
    }

    /// Whether everything in `other` was held.
    pub fn contains(self, other: Mods) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether nothing was held.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// From the number the kitty keyboard protocol puts after a key's code: one more than a
    /// mask of Shift 1, Alt 2, Ctrl 4, Super 8, Hyper 16, Meta 32 (taken as Alt), and the
    /// lock keys, which are left out. `None` with Super or Hyper held, which an app can't
    /// be told about, so the key isn't taken for one without them.
    pub(crate) fn from_kitty(param: &str) -> Option<Mods> {
        let bits = param.parse::<u8>().unwrap_or(1).saturating_sub(1);
        if bits & 24 != 0 {
            return None;
        }
        Some(Mods((bits & 7) | if bits & 32 != 0 { 2 } else { 0 }))
    }

    /// From the number xterm puts after a `;` in a key's escape sequence: one more than
    /// a mask of Shift 1, Alt 2, Ctrl 4 and Meta 8 (taken as Alt).
    pub(crate) fn from_xterm(param: &str) -> Mods {
        let bits = param.parse::<u8>().unwrap_or(1).saturating_sub(1);
        Mods((bits & 7) | if bits & 8 != 0 { 2 } else { 0 })
    }
}

impl std::ops::BitOr for Mods {
    type Output = Mods;

    fn bitor(self, other: Mods) -> Mods {
        Mods(self.0 | other.0)
    }
}

impl std::ops::BitOrAssign for Mods {
    fn bitor_assign(&mut self, other: Mods) {
        self.0 |= other.0;
    }
}
