//! Yes or no, as a switch.

use super::*;

/// Yes or no as a switch with a word either side, `○ off  ● on`, flipped with ←→ or Space:
/// quicker to read than y/N among other settings. Enter takes it as it stands. [`Toggle`]
/// has more options.
///
/// ```no_run
/// let notify = tinsel::prompt::toggle("Notifications", true)?;
/// # Ok::<(), tinsel::prompt::Error>(())
/// ```
///
/// # Errors
///
/// As [`confirm`]'s, which this answers the same as: a piped line can be either side's word
/// as well as yes or no.
pub fn toggle(question: &str, default: bool) -> Result<bool> {
    Toggle::new(question).default(default).ask()
}

/// A switch with options: its two words, and going back. [`toggle`] is the shortcut. Starts
/// off unless given a [`default`](Toggle::default).
///
/// ```no_run
/// use tinsel::prompt::Toggle;
///
/// let public = Toggle::new("Visibility").words("private", "public").ask()?;
/// # Ok::<(), tinsel::prompt::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct Toggle {
    pub(super) question: String,
    pub(super) default: bool,
    pub(super) back: bool,
    words: (String, String),
}

impl Toggle {
    /// A switch, off to start with.
    pub fn new(question: impl Into<String>) -> Self {
        Toggle {
            question: question.into(),
            default: false,
            back: false,
            words: ("off".into(), "on".into()),
        }
    }

    /// Which side it starts on: `true` for the right, "on".
    #[must_use]
    pub fn default(mut self, on: bool) -> Self {
        self.default = on;
        self
    }

    /// The words either side, "off" and "on" unless this says otherwise.
    #[must_use]
    pub fn words(mut self, off: impl Into<String>, on: impl Into<String>) -> Self {
        self.words = (off.into(), on.into());
        self
    }

    /// Let ← on the left side go back to the question before, as [`Error::Back`].
    #[must_use]
    pub fn back(mut self) -> Self {
        self.back = true;
        self
    }

    /// Ask the question. Without a terminal, reads a line from stdin: either side's word,
    /// yes or no, or nothing for the default.
    ///
    /// # Errors
    ///
    /// As [`toggle`]'s, and [`Error::Back`] on ← when asked with `.back()`.
    pub fn ask(self) -> Result<bool> {
        if !interactive() {
            return self.unasked();
        }
        self.run(&mut Ui::open()?)
    }

    /// The word for a side.
    pub(super) fn word(&self, on: bool) -> &str {
        if on { &self.words.1 } else { &self.words.0 }
    }

    pub(super) fn unasked(&self) -> Result<bool> {
        match read_piped()? {
            Some(line) => self.answer_from(&line),
            None => Ok(self.default),
        }
    }

    /// The answer a line read from a pipe gives.
    pub(super) fn answer_from(&self, line: &str) -> Result<bool> {
        let said = line.trim();
        if said.eq_ignore_ascii_case(&self.words.0) {
            return Ok(false);
        }
        if said.eq_ignore_ascii_case(&self.words.1) {
            return Ok(true);
        }
        yes_or_no(said, self.default, false)
            .map_err(|_| Error::Invalid(format!("“{said}” isn't {} or {}", self.words.0, self.words.1)))
    }

    pub(super) fn run(&self, ui: &mut Ui) -> Result<bool> {
        let question = self.question.as_str();
        let mut on = self.default;
        loop {
            let side = |this: bool| {
                if this == on {
                    format!("{} {}", paint(ROSE, "●"), bold(&paint(TEXT, self.word(this))))
                } else {
                    format!("{} {}", paint(TRACK, "○"), paint(MUTED, self.word(this)))
                }
            };
            ui.draw(&[format!(
                "{}  {}  {}{}",
                ask(question),
                side(false),
                side(true),
                back_hint(self.back)
            )]);
            match ui.key()? {
                Key::Left | Key::Char('h') if !on && self.back => return Err(ui.back()),
                Key::Left | Key::Char('h') => on = false,
                Key::Right | Key::Char('l') => on = true,
                Key::Space | Key::Tab | Key::Up | Key::Down | Key::Char('j' | 'k') => on = !on,
                Key::Char('y' | 'Y') => on = true,
                Key::Char('n' | 'N') => on = false,
                Key::Enter => break,
                Key::Esc | Key::Interrupt => return Err(cancel(&mut ui.frame, question)),
                _ => {}
            }
        }
        ui.draw(&[answered(question, self.word(on))]);
        Ok(on)
    }
}
