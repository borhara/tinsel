use std::fmt;

use crate::block::Block;
use crate::style::paint;
use crate::style::palette::{LINE, ROSE, SOFT, TEXT};

/// A hierarchy drawn with thin guides. Branches are brighter than leaves.
///
/// ```no_run
/// use tinsel::Tree;
/// Tree::new("my-app")
///     .child(Tree::new("core").leaf("src").leaf("tests"))
///     .leaf("README.md")
///     .print();
/// ```
#[derive(Clone, Debug)]
pub struct Tree {
    label: String,
    children: Vec<Tree>,
}

impl Tree {
    /// A tree (or branch) with this label and no children yet.
    pub fn new(label: impl Into<String>) -> Self {
        Tree {
            label: label.into(),
            children: Vec::new(),
        }
    }

    /// Add a branch with children of its own.
    #[must_use]
    pub fn child(mut self, tree: Tree) -> Self {
        self.children.push(tree);
        self
    }

    /// Add a child with no children.
    #[must_use]
    pub fn leaf(self, label: impl Into<String>) -> Self {
        self.child(Tree::new(label))
    }

    /// Its label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Its children, in the order they were added.
    pub fn children(&self) -> &[Tree] {
        &self.children
    }

    /// The branch at `path`, the index of each child on the way down: itself for `[]`, its
    /// second child's first for `[1, 0]`. `None` if there's no branch there.
    ///
    /// ```
    /// use tinsel::Tree;
    ///
    /// let tree = Tree::new("my-app").child(Tree::new("src").leaf("main.rs"));
    /// assert_eq!(tree.get(&[0, 0]).map(Tree::label), Some("main.rs"));
    /// assert!(tree.get(&[1]).is_none());
    /// ```
    pub fn get(&self, path: &[usize]) -> Option<&Tree> {
        path.iter().try_fold(self, |tree, &i| tree.children.get(i))
    }

    /// The tree as lines.
    pub fn lines(&self) -> Block {
        let mut out = vec![format!("  {}", paint(ROSE, &self.label))];
        self.render_children("", &mut out);
        out.into()
    }

    fn render_children(&self, prefix: &str, out: &mut Vec<String>) {
        for (i, child) in self.children.iter().enumerate() {
            let last = i == self.children.len() - 1;
            let color = if child.children.is_empty() { SOFT } else { TEXT };
            let guide = if last { "└─ " } else { "├─ " };
            out.push(format!(
                "  {}{}{}",
                paint(LINE, prefix),
                paint(LINE, guide),
                paint(color, &child.label)
            ));
            child.render_children(&format!("{prefix}{}", if last { "   " } else { "│  " }), out);
        }
    }

    /// Print the tree.
    pub fn print(&self) {
        self.lines().print();
    }
}

impl fmt::Display for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lines().fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_and_formats_like_its_lines() {
        crate::set_color_mode(crate::ColorMode::None);
        let tree = Tree::new("app").leaf("src");
        assert_eq!(tree.to_string(), tree.lines().to_string());
        let out = crate::output::capture(|| tree.print());
        assert!(out.contains("app\n") && out.contains("src\n"), "{out}");
    }
}
