//! A line down the side of a run of questions, from an opening title to a closing word.

use std::cell::Cell;

use super::*;
use crate::style::palette::LINE;

thread_local! {
    /// Whether [`intro`] has opened a rail on this thread that [`outro`] hasn't closed.
    static RAIL: Cell<bool> = const { Cell::new(false) };
}

/// Whether a rail is open, so each question leaves a piece of it under its answer.
pub(super) fn open() -> bool {
    RAIL.with(Cell::get)
}

/// The piece of rail between one question and the next.
pub(super) fn piece() -> String {
    format!("  {}", paint(LINE, "│"))
}

/// Draw `line` below the questions, on stderr where they're drawn, or into the running
/// [`script`]'s record. Nothing's drawn without a terminal, where the questions aren't
/// either.
pub(super) fn put(line: String) {
    if scripted() {
        SCRIPT.with(|s| {
            if let Some(s) = s.borrow_mut().as_mut() {
                s.answered.push(text::strip_ansi(&line).trim().to_string());
            }
        });
    } else if interactive() {
        eprintln!("{}", crate::glyphs::for_terminal(&line));
    }
}

/// Open a run of questions with a title: from here to [`outro`], a thin line runs down the
/// side of them, joining each answer to the next.
///
/// ```no_run
/// use tinsel::prompt;
///
/// prompt::intro("create-app");
/// let name = prompt::input("Project name", Some("my-app"))?;
/// let ts = prompt::toggle("TypeScript", true)?;
/// prompt::outro("all set: cd my-app to start");
/// # Ok::<(), prompt::Error>(())
/// ```
///
/// ```text
///   ┌  create-app
///   │
///   ●  Project name  my-app
///   │
///   ●  TypeScript  on
///   │
///   └  all set: cd my-app to start
/// ```
pub fn intro(title: &str) {
    RAIL.with(|r| r.set(true));
    put(format!("  {}  {}", paint(LINE, "┌"), bold(&paint(ROSE, title))));
    put(piece());
}

/// Close the run of questions [`intro`] opened, with a last word.
pub fn outro(message: &str) {
    RAIL.with(|r| r.set(false));
    put(format!("  {}  {}", paint(LINE, "└"), paint(TEXT, message)));
}

/// Close the run of questions [`intro`] opened, when they were cancelled or something went
/// wrong: the last word is in red.
///
/// ```no_run
/// use tinsel::prompt;
///
/// prompt::intro("create-app");
/// if let Err(prompt::Error::Cancelled) = prompt::input("Project name", None) {
///     prompt::outro_cancel("nothing was made");
///     std::process::exit(130);
/// }
/// ```
pub fn outro_cancel(message: &str) {
    RAIL.with(|r| r.set(false));
    put(format!("  {}  {}", paint(LINE, "└"), paint(RED, message)));
}
