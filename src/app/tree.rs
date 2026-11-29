//! A [`Tree`] you can move through: branches that open and close, a cursor row, scrolling.

use std::cell::Cell;
use std::collections::BTreeSet;

use super::widgets::scrollbar;
use super::{Event, Frame, Key, Keymap, Rect, Widget};
use crate::Tree;
use crate::style::palette::{BERRY, LINE, MUTED, ROSE, SOFT, TEXT, TRACK};
use crate::style::{bold, mix, paint};

/// Where the cursor is in a [`TreeView`] and which branches are open: the tree's state. Keep
/// one in your app beside the [`Tree`], move it in [`event`](super::App::event), and hand it
/// to the view in [`view`](super::App::view).
///
/// Branches are found by their path, the index of each child on the way down from the root,
/// so the cursor stays on the same branch as others above it open and close.
///
/// ```
/// use tinsel::Tree;
/// use tinsel::app::{Event, Key, TreeState};
///
/// let tree = Tree::new("my-app").child(Tree::new("src").leaf("main.rs")).leaf("README.md");
/// let mut state = TreeState::new();
/// state.handle(&tree, &Event::Key(Key::Down));
/// state.handle(&tree, &Event::Key(Key::Right));
/// state.handle(&tree, &Event::Key(Key::Right));
/// assert_eq!(state.selected(), &[0, 0]);
/// assert_eq!(state.selected_in(&tree).map(Tree::label), Some("main.rs"));
/// ```
#[derive(Clone, Debug, Default)]
pub struct TreeState {
    selected: Vec<usize>,
    open: BTreeSet<Vec<usize>>,
    // the first visible row from the last draw, so the view scrolls as little as possible
    top: Cell<usize>,
    keymap: Keymap,
}

impl TreeState {
    /// The cursor on the root, every branch closed.
    pub fn new() -> Self {
        TreeState::default()
    }

    /// Which keys move the cursor: vim's h/j/k/l and g/G as well as the arrows unless this
    /// says [`Keymap::Arrows`].
    #[must_use]
    pub fn keymap(mut self, keymap: Keymap) -> Self {
        self.keymap = keymap;
        self
    }

    /// The path to the branch the cursor is on: empty for the root, `[1, 0]` for the first
    /// child of the root's second.
    pub fn selected(&self) -> &[usize] {
        &self.selected
    }

    /// The branch the cursor is on in `tree`, if it's still there.
    pub fn selected_in<'t>(&self, tree: &'t Tree) -> Option<&'t Tree> {
        tree.get(&self.selected)
    }

    /// Put the cursor on the branch at `path`, opening every branch on the way to it.
    pub fn select(&mut self, path: &[usize]) {
        for end in 0..path.len() {
            self.open.insert(path[..end].to_vec());
        }
        self.selected = path.to_vec();
    }

    /// Whether the branch at `path` is open. The root always is.
    pub fn is_open(&self, path: &[usize]) -> bool {
        path.is_empty() || self.open.contains(path)
    }

    /// Open the branch at `path`, or close it.
    pub fn set_open(&mut self, path: &[usize], open: bool) {
        if open {
            self.open.insert(path.to_vec());
        } else {
            self.open.remove(path);
        }
    }

    /// Open every branch of `tree`.
    pub fn open_all(&mut self, tree: &Tree) {
        fn walk(tree: &Tree, path: &mut Vec<usize>, open: &mut BTreeSet<Vec<usize>>) {
            if !tree.children().is_empty() {
                open.insert(path.clone());
            }
            for (i, child) in tree.children().iter().enumerate() {
                path.push(i);
                walk(child, path, open);
                path.pop();
            }
        }
        walk(tree, &mut Vec::new(), &mut self.open);
    }

    /// Close every branch, leaving the cursor on whichever of the root's children held it.
    pub fn close_all(&mut self) {
        self.open.clear();
        self.selected.truncate(1);
    }

    /// Move through `tree` in response to an event: ↑↓ (and the rest [`navigate`](super::navigate)
    /// knows) a row at a time, → to open a branch or step into it, ← to close it or step out
    /// to its parent, Enter or Space to open or close it. Returns whether anything changed.
    pub fn handle(&mut self, tree: &Tree, event: &Event) -> bool {
        let rows = rows(tree, self);
        let at = rows.iter().position(|r| r.path == self.selected).unwrap_or(0);
        let vim = self.keymap == Keymap::Vim;
        let branch = rows.get(at).is_some_and(|r| r.branch);
        let open = self.is_open(&self.selected);
        match event {
            Event::Key(Key::Right) | Event::Key(Key::Char('l')) if vim || *event == Event::Key(Key::Right) => {
                if !branch {
                    return false;
                }
                if open {
                    self.selected.push(0);
                } else {
                    self.open.insert(self.selected.clone());
                }
                true
            }
            Event::Key(Key::Left) | Event::Key(Key::Char('h')) if vim || *event == Event::Key(Key::Left) => {
                if branch && open && !self.selected.is_empty() {
                    self.open.remove(&self.selected);
                    true
                } else {
                    self.selected.pop().is_some()
                }
            }
            Event::Key(Key::Enter | Key::Char(' ')) => {
                if !branch || self.selected.is_empty() {
                    return false;
                }
                if !self.open.remove(&self.selected) {
                    self.open.insert(self.selected.clone());
                }
                true
            }
            _ => {
                let mut to = at;
                if !super::navigate(&mut to, rows.len(), event, self.keymap) {
                    return false;
                }
                self.selected = rows[to].path.clone();
                true
            }
        }
    }
}

/// One row the view shows: the branch's path, whether it has children, and for each level
/// above it whether that level's branch was the last of its parent's, for the guides.
struct Row<'t> {
    path: Vec<usize>,
    tree: &'t Tree,
    branch: bool,
    lasts: Vec<bool>,
}

/// The rows showing with `state`'s branches open: the root, then the children of every open
/// branch, depth first.
fn rows<'t>(tree: &'t Tree, state: &TreeState) -> Vec<Row<'t>> {
    fn walk<'t>(
        tree: &'t Tree,
        path: &mut Vec<usize>,
        lasts: &mut Vec<bool>,
        state: &TreeState,
        out: &mut Vec<Row<'t>>,
    ) {
        out.push(Row {
            path: path.clone(),
            tree,
            branch: !tree.children().is_empty(),
            lasts: lasts.clone(),
        });
        if !state.is_open(path) {
            return;
        }
        let n = tree.children().len();
        for (i, child) in tree.children().iter().enumerate() {
            path.push(i);
            lasts.push(i + 1 == n);
            walk(child, path, lasts, state, out);
            lasts.pop();
            path.pop();
        }
    }
    let mut out = Vec::new();
    walk(tree, &mut Vec::new(), &mut Vec::new(), state, &mut out);
    out
}

/// A [`Tree`] to move through: branches open and close with ← → (or Enter), the cursor row
/// lit up, scrolling to keep it in view, guides drawn as a printed tree draws them.
///
/// ```
/// use tinsel::Tree;
/// use tinsel::app::{Frame, TreeState, TreeView};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let tree = Tree::new("my-app").child(Tree::new("src").leaf("main.rs")).leaf("README.md");
/// let mut state = TreeState::new();
/// state.select(&[0, 0]);
/// let mut frame = Frame::new(20, 4);
/// frame.render(frame.area(), TreeView::new(&tree).state(&state));
/// assert_eq!(
///     frame.snapshot().plain(),
///     "  ▾ my-app\n  ├─▾ src\n› │ └─ main.rs\n  └─ README.md"
/// );
/// ```
#[derive(Clone, Debug)]
pub struct TreeView<'a> {
    tree: &'a Tree,
    state: Option<&'a TreeState>,
    focused: bool,
}

impl<'a> TreeView<'a> {
    /// A view of `tree`, the cursor on its root and every branch closed until it's given a
    /// [`state`](TreeView::state).
    pub fn new(tree: &'a Tree) -> Self {
        TreeView {
            tree,
            state: None,
            focused: true,
        }
    }

    /// Where the cursor is and which branches are open.
    #[must_use]
    pub fn state(mut self, state: &'a TreeState) -> Self {
        self.state = Some(state);
        self
    }

    /// Whether the view has the keys: when it doesn't, the cursor row is drawn quieter, for an
    /// app with several panels. Focused unless this says otherwise.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
}

impl Widget for TreeView<'_> {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        let fallback = TreeState::default();
        let state = self.state.unwrap_or(&fallback);
        let rows = rows(self.tree, state);
        let at = rows.iter().position(|r| r.path == state.selected).unwrap_or(0);
        let (n, h) = (rows.len(), area.height);
        let top = super::keep_in_view(state.top.get().min(n.saturating_sub(h)), at, h);
        state.top.set(top);
        let overflow = n > h;
        let text_w = area.width.saturating_sub(overflow as usize);
        for (y, (i, row)) in rows.iter().enumerate().skip(top).take(h).enumerate() {
            let mut line = String::new();
            let chosen = i == at;
            line.push_str(&if chosen { paint(ROSE, "› ") } else { "  ".into() });
            // the guide lines for every ancestor level, then this row's own
            if let Some((own, above)) = row.lasts.split_last() {
                for last in above {
                    line.push_str(&paint(LINE, if *last { "  " } else { "│ " }));
                }
                line.push_str(&paint(LINE, if *own { "└─" } else { "├─" }));
            }
            let mark = match (row.branch, state.is_open(&row.path)) {
                (true, true) => paint(MUTED, "▾ "),
                (true, false) => paint(MUTED, "▸ "),
                (false, _) if row.lasts.is_empty() => String::new(),
                (false, _) => " ".into(),
            };
            line.push_str(&mark);
            let color = if row.branch { TEXT } else { SOFT };
            let label = paint(color, row.tree.label());
            line.push_str(&if chosen && self.focused { bold(&label) } else { label });
            let at = Rect::new(area.x, area.y + y, text_w, 1);
            frame.print(at, 0, &line);
            if chosen {
                let band = if self.focused { 0.35 } else { 0.15 };
                frame.tint(at, mix(TRACK, BERRY, band));
            }
        }
        if overflow && area.width > 0 {
            scrollbar(frame, Rect::new(area.x + area.width - 1, area.y, 1, h), top, n);
        }
    }

    fn size(&self) -> Option<(usize, usize)> {
        let fallback = TreeState::default();
        let rows = rows(self.tree, self.state.unwrap_or(&fallback));
        let widest = rows
            .iter()
            .map(|r| 2 + 2 * r.lasts.len() + 2 + crate::text::width(r.tree.label()))
            .max()
            .unwrap_or(0);
        Some((widest, rows.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Tree {
        Tree::new("root")
            .child(Tree::new("a").leaf("a1").leaf("a2"))
            .child(Tree::new("b").child(Tree::new("b1").leaf("b1x")))
            .leaf("c")
    }

    fn press(state: &mut TreeState, tree: &Tree, keys: &[Key]) {
        for k in keys {
            state.handle(tree, &Event::Key(*k));
        }
    }

    fn draw(tree: &Tree, state: &TreeState, w: usize, h: usize) -> String {
        crate::set_color_mode(crate::ColorMode::None);
        let mut frame = Frame::new(w, h);
        frame.render(frame.area(), TreeView::new(tree).state(state));
        frame.snapshot().plain()
    }

    #[test]
    fn branches_open_close_and_the_cursor_steps_in_and_out() {
        let t = tree();
        let mut s = TreeState::new();
        press(&mut s, &t, &[Key::Down, Key::Right]);
        assert!(s.is_open(&[0]));
        assert_eq!(s.selected(), &[0]);
        press(&mut s, &t, &[Key::Right, Key::Down]);
        assert_eq!(s.selected(), &[0, 1]);
        press(&mut s, &t, &[Key::Left]);
        assert_eq!(s.selected(), &[0], "a leaf steps out to its parent");
        press(&mut s, &t, &[Key::Left]);
        assert!(!s.is_open(&[0]), "an open branch closes first");
        press(&mut s, &t, &[Key::Down, Key::Enter]);
        assert!(s.is_open(&[1]));
        press(&mut s, &t, &[Key::End]);
        assert_eq!(s.selected(), &[2]);
        assert_eq!(s.selected_in(&t).map(Tree::label), Some("c"));
    }

    #[test]
    fn leaves_neither_open_nor_close() {
        let t = tree();
        let mut s = TreeState::new();
        s.select(&[2]);
        assert!(!s.handle(&t, &Event::Key(Key::Right)));
        assert!(!s.handle(&t, &Event::Key(Key::Enter)));
        assert!(
            !TreeState::new().handle(&t, &Event::Key(Key::Enter)),
            "nor does the root"
        );
    }

    #[test]
    fn arrows_leave_letters_alone() {
        let t = tree();
        let mut s = TreeState::new().keymap(Keymap::Arrows);
        s.select(&[0]);
        assert!(!s.handle(&t, &Event::Key(Key::Char('l'))));
        assert!(!s.handle(&t, &Event::Key(Key::Char('j'))));
        assert!(s.handle(&t, &Event::Key(Key::Right)));
    }

    #[test]
    fn opening_above_keeps_the_cursor_on_its_branch() {
        let t = tree();
        let mut s = TreeState::new();
        s.select(&[2]);
        s.set_open(&[0], true);
        assert_eq!(s.selected_in(&t).map(Tree::label), Some("c"));
    }

    #[test]
    fn draws_guides_for_every_level() {
        let t = tree();
        let mut s = TreeState::new();
        s.open_all(&t);
        s.select(&[1, 0, 0]);
        assert_eq!(
            draw(&t, &s, 24, 8),
            [
                "  ▾ root",
                "  ├─▾ a",
                "  │ ├─ a1",
                "  │ └─ a2",
                "  ├─▾ b",
                "  │ └─▾ b1",
                "› │   └─ b1x",
                "  └─ c",
            ]
            .join("\n")
        );
    }

    #[test]
    fn scrolls_to_keep_the_cursor_in_view() {
        let t = tree();
        let mut s = TreeState::new();
        s.open_all(&t);
        s.select(&[2]);
        let drawn = draw(&t, &s, 24, 3);
        assert!(drawn.lines().last().unwrap().starts_with("› └─ c"), "{drawn}");
        assert_eq!(drawn.lines().count(), 3);
    }

    #[test]
    fn closing_everything_leaves_the_cursor_where_it_can_be_seen() {
        let t = tree();
        let mut s = TreeState::new();
        s.open_all(&t);
        s.select(&[1, 0]);
        s.close_all();
        assert_eq!(s.selected(), &[1]);
        assert_eq!(draw(&t, &s, 12, 4), "  ▾ root\n  ├─▸ a\n› ├─▸ b\n  └─ c");
    }
}
