//! Which part of an app has the keys, moved along with Tab.

use super::{Event, Key};

/// Which of the parts of an app has the keys: its panels, or the fields of a form. Name the
/// parts however suits you (an enum is usual), in the order Tab goes through them. Tab and
/// Shift-Tab move along, going round at either end, and [`is`](Focus::is) says whether a
/// part should draw itself focused and take the keys.
///
/// ```
/// use tinsel::app::{Event, Focus, Key};
///
/// #[derive(Clone, Copy, PartialEq, Debug)]
/// enum Part { Search, Results, Preview }
///
/// let mut focus = Focus::new([Part::Search, Part::Results, Part::Preview]);
/// assert!(focus.is(Part::Search));
/// focus.handle(&Event::Key(Key::Tab));
/// assert_eq!(focus.current(), Part::Results);
/// focus.handle(&Event::Key(Key::BackTab));
/// focus.handle(&Event::Key(Key::BackTab));
/// assert_eq!(focus.current(), Part::Preview);
/// ```
#[derive(Clone, Debug)]
pub struct Focus<T> {
    parts: Vec<T>,
    at: usize,
}

impl<T: Copy + PartialEq> Focus<T> {
    /// The parts in Tab's order, the first focused.
    ///
    /// # Panics
    ///
    /// With no parts, as something always has the focus.
    pub fn new(parts: impl IntoIterator<Item = T>) -> Self {
        let parts: Vec<T> = parts.into_iter().collect();
        assert!(!parts.is_empty(), "Focus needs a part to focus");
        Focus { parts, at: 0 }
    }

    /// The part with the focus.
    pub fn current(&self) -> T {
        self.parts[self.at]
    }

    /// Whether `part` has the focus.
    pub fn is(&self, part: T) -> bool {
        self.current() == part
    }

    /// Give `part` the focus, as a click on it would. Returns whether it's one of the parts.
    pub fn set(&mut self, part: T) -> bool {
        match self.parts.iter().position(|p| *p == part) {
            Some(at) => {
                self.at = at;
                true
            }
            None => false,
        }
    }

    /// On to the next part, back to the first after the last.
    pub fn next(&mut self) {
        self.at = (self.at + 1) % self.parts.len();
    }

    /// Back to the part before, round to the last from the first.
    pub fn prev(&mut self) {
        self.at = (self.at + self.parts.len() - 1) % self.parts.len();
    }

    /// Move the focus in response to an event: Tab on, Shift-Tab back. Returns whether it
    /// moved, so the part that has the keys can take any other event.
    pub fn handle(&mut self, event: &Event) -> bool {
        match event {
            Event::Key(Key::Tab) => self.next(),
            Event::Key(Key::BackTab) => self.prev(),
            _ => return false,
        }
        self.parts.len() > 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_goes_round_and_can_be_set() {
        let mut focus = Focus::new(["a", "b", "c"]);
        assert!(focus.handle(&Event::Key(Key::Tab)));
        assert!(focus.handle(&Event::Key(Key::Tab)));
        assert!(focus.handle(&Event::Key(Key::Tab)));
        assert_eq!(focus.current(), "a");
        assert!(!focus.handle(&Event::Key(Key::Char('x'))));
        assert!(focus.set("c") && focus.is("c"));
        assert!(!focus.set("d"));
        assert_eq!(focus.current(), "c");
        // with one part, Tab has nowhere to go
        assert!(!Focus::new([1]).handle(&Event::Key(Key::Tab)));
    }
}
