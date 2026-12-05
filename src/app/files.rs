//! Folders and files to move through and pick from.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use super::widgets::{centered, scrollbar};
use super::{Event, Frame, Key, Keymap, Rect, Widget};
use crate::style::palette::{BERRY, MUTED, RED, ROSE, SOFT, TEXT, TRACK};
use crate::style::{bold, mix, paint};
use crate::text::{self, Fuzzy, fuzzy, highlight};

/// One thing in the folder.
#[derive(Clone, Debug)]
struct Entry {
    name: String,
    dir: bool,
    size: u64,
}

/// A folder's folders and files to move through and pick a file from: folders first, each
/// file's size beside it, typing to narrow them down. It reads the folder when it opens one,
/// not as it's drawn, so drawing it costs nothing.
///
/// ↑↓ (and Page Up/Down, Home, End, Tab) move, Enter or → opens a folder, Enter picks a file,
/// ← or Backspace goes up to the folder above, letters narrow the list and Esc clears them.
///
/// ```no_run
/// use tinsel::app::{App, Event, FilePicker, Flow, Frame};
///
/// struct Open {
///     files: FilePicker,
///     picked: Option<std::path::PathBuf>,
/// }
///
/// impl App for Open {
///     fn view(&self, frame: &mut Frame) {
///         frame.render(frame.area(), &self.files);
///     }
///
///     fn event(&mut self, event: &Event) -> Flow {
///         self.picked = self.files.handle(event);
///         if self.picked.is_some() { Flow::Quit } else { Flow::Continue }
///     }
/// }
///
/// let open = tinsel::app::run(Open { files: FilePicker::new("."), picked: None })?;
/// println!("{:?}", open.picked);
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Debug)]
pub struct FilePicker {
    dir: PathBuf,
    entries: Vec<Entry>,
    error: Option<String>,
    query: String,
    /// What's showing, best match first while there's a query: an index into `entries` each.
    shown: Vec<(usize, Option<Fuzzy>)>,
    selected: usize,
    hidden: bool,
    top: Cell<usize>,
}

impl FilePicker {
    /// A picker opened on `dir`. If it can't be read, the picker says why where the files
    /// would be.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        let mut picker = FilePicker {
            dir: dir.into(),
            entries: Vec::new(),
            error: None,
            query: String::new(),
            shown: Vec::new(),
            selected: 0,
            hidden: false,
            top: Cell::new(0),
        };
        picker.read();
        picker
    }

    /// Whether to show files and folders whose names start with a dot. Hidden unless this
    /// says otherwise.
    #[must_use]
    pub fn hidden(mut self, show: bool) -> Self {
        self.hidden = show;
        self.read();
        self
    }

    /// The folder open now.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// What's been typed to narrow the list down.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// The folder or file the cursor is on, if there's anything to be on.
    pub fn selected(&self) -> Option<PathBuf> {
        let (i, _) = self.shown.get(self.selected)?;
        Some(self.dir.join(&self.entries[*i].name))
    }

    /// Open `dir`, leaving the cursor on the first thing in it.
    pub fn open(&mut self, dir: impl Into<PathBuf>) {
        self.dir = dir.into();
        self.read();
    }

    /// Move through the folders in response to an event. Returns the file picked with
    /// Enter, if one was.
    pub fn handle(&mut self, event: &Event) -> Option<PathBuf> {
        let Event::Key(key) = event else {
            super::navigate(&mut self.selected, self.shown.len(), event, Keymap::Picker);
            return None;
        };
        let on = self.shown.get(self.selected).map(|(i, _)| &self.entries[*i]);
        let on_dir = on.is_some_and(|e| e.dir);
        match key {
            Key::Enter if on_dir => self.open_selected(),
            Key::Enter => return self.selected(),
            Key::Right if on_dir => self.open_selected(),
            Key::Left => self.up(),
            Key::Backspace if self.query.is_empty() => self.up(),
            Key::Backspace => {
                self.query.pop();
                self.narrow();
            }
            Key::Esc => {
                self.query.clear();
                self.narrow();
            }
            Key::Char(c) => {
                self.query.push(*c);
                self.narrow();
            }
            _ => {
                super::navigate(&mut self.selected, self.shown.len(), event, Keymap::Picker);
            }
        }
        None
    }

    fn open_selected(&mut self) {
        if let Some(path) = self.selected() {
            self.open(path);
        }
    }

    /// Up to the folder above, with the cursor on the one just left.
    fn up(&mut self) {
        let dir = if self.dir.as_os_str().is_empty() || self.dir == Path::new(".") {
            std::env::current_dir().unwrap_or_default()
        } else {
            self.dir.clone()
        };
        let Some(parent) = dir.parent() else { return };
        let left = dir.file_name().map(|n| n.to_string_lossy().into_owned());
        self.open(parent.to_path_buf());
        if let Some(left) = left {
            self.selected = self
                .shown
                .iter()
                .position(|(i, _)| self.entries[*i].name == left)
                .unwrap_or(0);
        }
    }

    /// Read the folder again, as it is now.
    fn read(&mut self) {
        self.query.clear();
        self.selected = 0;
        self.top.set(0);
        self.entries.clear();
        self.error = None;
        match std::fs::read_dir(&self.dir) {
            Ok(read) => {
                for entry in read.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.starts_with('.') && !self.hidden {
                        continue;
                    }
                    // a symlink to a folder opens like a folder
                    let meta = std::fs::metadata(entry.path()).or_else(|_| entry.metadata());
                    let (dir, size) = meta.map_or((false, 0), |m| (m.is_dir(), m.len()));
                    self.entries.push(Entry { name, dir, size });
                }
                self.entries.sort_by(|a, b| {
                    b.dir
                        .cmp(&a.dir)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        self.narrow();
    }

    /// Show what matches the query, best first, or everything in order without one.
    fn narrow(&mut self) {
        self.shown = if self.query.is_empty() {
            (0..self.entries.len()).map(|i| (i, None)).collect()
        } else {
            let mut hits: Vec<_> = self
                .entries
                .iter()
                .enumerate()
                .filter_map(|(i, e)| fuzzy(&e.name, &self.query).map(|f| (i, Some(f))))
                .collect();
            hits.sort_by_key(|(_, f)| f.as_ref().map_or(0, |f| -f.score));
            hits
        };
        self.selected = self.selected.min(self.shown.len().saturating_sub(1));
        if !self.query.is_empty() {
            self.selected = 0;
        }
    }
}

impl Widget for FilePicker {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        let shown = self.dir.display().to_string();
        let query = if self.query.is_empty() {
            String::new()
        } else {
            format!("  {} {}", paint(MUTED, "/"), paint(TEXT, &self.query))
        };
        let room = area.width.saturating_sub(text::width(&query));
        frame.print(area, 0, &(paint(MUTED, &text::truncate_start(&shown, room)) + &query));
        let list = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
        if list.is_empty() {
            return;
        }
        if let Some(error) = &self.error {
            centered(frame, list, &paint(RED, error));
            return;
        }
        if self.shown.is_empty() {
            let why = if self.query.is_empty() {
                "nothing here"
            } else {
                "nothing matches"
            };
            centered(frame, list, &paint(MUTED, why));
            return;
        }
        let (n, h) = (self.shown.len(), list.height);
        let top = super::keep_in_view(self.top.get().min(n.saturating_sub(h)), self.selected, h);
        self.top.set(top);
        let overflow = n > h;
        let text_w = list.width.saturating_sub(overflow as usize);
        for (y, (i, hit)) in self.shown.iter().skip(top).take(h).enumerate() {
            let entry = &self.entries[*i];
            let chosen = top + y == self.selected;
            let color = if entry.dir { TEXT } else { SOFT };
            let hits = hit.as_ref().map_or(&[][..], |f| &f.hits[..]);
            let name = highlight(&entry.name, hits, |s| bold(&paint(ROSE, s)), |_, s| paint(color, s));
            let name = if chosen { bold(&name) } else { name };
            let (mark, slash) = if entry.dir {
                (paint(MUTED, "▸ "), paint(MUTED, "/"))
            } else {
                ("  ".into(), String::new())
            };
            let lead = if chosen { paint(ROSE, "› ") } else { "  ".into() };
            let row = Rect::new(list.x, list.y + y, text_w, 1);
            if !entry.dir {
                frame.print_right(row, 0, &paint(MUTED, &crate::format::bytes(entry.size)));
            }
            let size_w = if entry.dir {
                0
            } else {
                text::width(&crate::format::bytes(entry.size)) + 2
            };
            let name_row = Rect::new(row.x, row.y, row.width.saturating_sub(size_w), 1);
            frame.print(name_row, 0, &format!("{lead}{mark}{name}{slash}"));
            if chosen {
                frame.tint(row, mix(TRACK, BERRY, 0.35));
            }
        }
        if overflow {
            scrollbar(frame, Rect::new(list.x + list.width - 1, list.y, 1, h), top, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own under the system's temporary one, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir = std::env::temp_dir().join(format!("tinsel-files-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("src/app")).unwrap();
            std::fs::create_dir_all(dir.join("docs")).unwrap();
            std::fs::write(dir.join("Cargo.toml"), "[package]\n").unwrap();
            std::fs::write(dir.join("README.md"), "hi").unwrap();
            std::fs::write(dir.join(".env"), "SECRET=1").unwrap();
            std::fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn press(p: &mut FilePicker, keys: &[Key]) -> Option<PathBuf> {
        keys.iter().fold(None, |_, k| p.handle(&Event::Key(*k)))
    }

    fn names(p: &FilePicker) -> Vec<&str> {
        p.shown.iter().map(|(i, _)| p.entries[*i].name.as_str()).collect()
    }

    #[test]
    fn folders_come_first_and_hidden_files_stay_hidden() {
        let s = Scratch::new("order");
        let p = FilePicker::new(&s.0);
        assert_eq!(names(&p), ["docs", "src", "Cargo.toml", "README.md"]);
        assert!(names(&FilePicker::new(&s.0).hidden(true)).contains(&".env"));
    }

    #[test]
    fn folders_open_and_files_are_picked() {
        let s = Scratch::new("open");
        let mut p = FilePicker::new(&s.0);
        assert_eq!(press(&mut p, &[Key::Down, Key::Enter]), None);
        assert_eq!(p.dir(), s.0.join("src"));
        assert_eq!(names(&p), ["app", "main.rs"]);
        assert_eq!(press(&mut p, &[Key::Down, Key::Enter]), Some(s.0.join("src/main.rs")));
        press(&mut p, &[Key::Left]);
        assert_eq!(p.dir(), s.0);
        assert_eq!(
            p.selected(),
            Some(s.0.join("src")),
            "the cursor is on the folder just left"
        );
    }

    #[test]
    fn typing_narrows_and_backspace_goes_up_once_its_gone() {
        let s = Scratch::new("type");
        let mut p = FilePicker::new(&s.0);
        press(&mut p, &[Key::Char('r'), Key::Char('m')]);
        assert_eq!(names(&p), ["README.md", "Cargo.toml"], "the best match first");
        assert_eq!(p.query(), "rm");
        press(&mut p, &[Key::Char('e')]);
        assert_eq!(names(&p), ["README.md"]);
        press(&mut p, &[Key::Esc]);
        assert_eq!(names(&p).len(), 4);
        press(&mut p, &[Key::Char('z'), Key::Backspace, Key::Backspace]);
        assert_eq!(p.dir(), s.0.parent().unwrap(), "backspace with nothing typed goes up");
    }

    #[test]
    fn draws_folders_with_a_slash_files_with_sizes_and_says_when_it_cant_read() {
        crate::set_color_mode(crate::ColorMode::None);
        let s = Scratch::new("draw");
        let p = FilePicker::new(&s.0);
        let mut frame = Frame::new(30, 5);
        frame.render(frame.area(), &p);
        let drawn = frame.snapshot().plain();
        let lines: Vec<&str> = drawn.lines().collect();
        assert_eq!(lines[1], "› ▸ docs/");
        assert!(
            lines[4].starts_with("    README.md") && lines[4].ends_with("2 B"),
            "{drawn}"
        );
        let gone = FilePicker::new(s.0.join("nope"));
        let mut frame = Frame::new(40, 3);
        frame.render(frame.area(), &gone);
        // the OS's own words, which differ between Unix and Windows; the start fits in 40 columns
        let why = std::fs::read_dir(s.0.join("nope")).unwrap_err().to_string();
        let why: String = why.chars().take(20).collect();
        assert!(frame.snapshot().plain().contains(&why), "{}", frame.snapshot().plain());
    }
}
