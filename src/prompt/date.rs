//! Dates, picked from a calendar or typed.

use super::*;
pub use crate::date::Date;

/// A date picked from a calendar: ←→ move a day, ↑↓ a week, PgUp/PgDn (or `[` `]`) a month,
/// `t` jumps to today. Starts on `default`, or today.
///
/// ```no_run
/// let when = tinsel::prompt::date("Release on", None)?;
/// println!("{when}");   // 2026-11-12
/// # Ok::<(), tinsel::prompt::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::Cancelled`] on Ctrl-C or Esc, [`Error::NotATerminal`] when there's no terminal to ask
/// on and no line to read, [`Error::Invalid`] when a line read from a pipe isn't an answer it
/// takes, and [`Error::Io`] when the terminal can't be used.
pub fn date(question: &str, default: Option<Date>) -> Result<Date> {
    let today = Date::today();
    let start = default.unwrap_or(today);
    if !interactive() {
        let line = read_piped_line()?;
        if line.trim().is_empty() {
            return Ok(start);
        }
        return line.parse().map_err(Error::Invalid);
    }
    let mut ui = Ui::open()?;
    let mut at = start;
    loop {
        let mut lines = vec![format!("{}  {}", ask(question), paint(BLUSH, &at.to_string()))];
        lines.extend(calendar(at, today));
        lines.push(keys("←→ day · ↑↓ week · pgup/pgdn month · t today · enter choose"));
        ui.draw(&lines);
        at = match ui.key()? {
            Key::Left | Key::Char('h') => at.add_days(-1),
            Key::Right | Key::Char('l') => at.add_days(1),
            Key::Up | Key::Char('k') => at.add_days(-7),
            Key::Down | Key::Char('j') => at.add_days(7),
            Key::PageUp | Key::Char('[') => at.add_months(-1),
            Key::PageDown | Key::Char(']') => at.add_months(1),
            Key::Char('t') => today,
            Key::Enter => break,
            Key::Esc | Key::Interrupt => return Err(cancel(&mut ui.frame, question)),
            _ => at,
        };
    }
    ui.draw(&[answered(question, &at.to_string())]);
    Ok(at)
}

/// A month laid out Monday to Sunday, the chosen day as a pill and today underlined.
pub(super) fn calendar(at: Date, today: Date) -> Vec<String> {
    crate::date::month(at, today, "    ", &[])
}
