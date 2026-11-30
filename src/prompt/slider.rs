//! A number picked along a bar.

use super::*;
use crate::style::{RAMP, sample};

/// A whole number from `min` to `max`, picked by sliding a knob along a bar with ←→: for a
/// setting with a range, where typing the number would be fiddly. Starts on `default`.
/// [`Slider`] has more options.
///
/// ```no_run
/// let replicas = tinsel::prompt::slider("Replicas", 1, 10, 3)?;
/// # Ok::<(), tinsel::prompt::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::Cancelled`] on Ctrl-C or Esc, [`Error::NotATerminal`] when there's no terminal to ask
/// on and no line to read, [`Error::Invalid`] when a line read from a pipe isn't a number in
/// the range, and [`Error::Io`] when the terminal can't be used.
pub fn slider(question: &str, min: i64, max: i64, default: i64) -> Result<i64> {
    Slider::new(question, min, max).default(default).ask()
}

/// A number along a bar, with options: steps, a unit after it, going back. [`slider`] is the
/// shortcut. Starts at `min` unless given a [`default`](Slider::default).
///
/// ```no_run
/// use tinsel::prompt::Slider;
///
/// let quality = Slider::new("Quality", 0, 100).step(5).default(80).suffix("%").ask()?;
/// # Ok::<(), tinsel::prompt::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct Slider {
    pub(super) question: String,
    pub(super) default: i64,
    pub(super) back: bool,
    min: i64,
    max: i64,
    step: i64,
    suffix: String,
}

/// Columns the bar takes.
const BAR: usize = 24;

impl Slider {
    /// A number from `min` to `max`, either way round.
    pub fn new(question: impl Into<String>, min: i64, max: i64) -> Self {
        let (min, max) = (min.min(max), min.max(max));
        Slider {
            question: question.into(),
            default: min,
            back: false,
            min,
            max,
            step: 1,
            suffix: String::new(),
        }
    }

    /// Where the knob starts, kept within the range.
    #[must_use]
    pub fn default(mut self, value: i64) -> Self {
        self.default = value;
        self
    }

    /// How far ←→ move it: 1 unless this says otherwise. Page Up and Down move ten times as far.
    #[must_use]
    pub fn step(mut self, step: i64) -> Self {
        self.step = step.max(1);
        self
    }

    /// Text after the number, like `%` or ` pods`.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Let ← at the bottom of the range go back to the question before, as [`Error::Back`].
    #[must_use]
    pub fn back(mut self) -> Self {
        self.back = true;
        self
    }

    /// Ask the question. Without a terminal, reads a number from stdin, or takes the default
    /// for an empty line.
    ///
    /// # Errors
    ///
    /// As [`slider`]'s, and [`Error::Back`] on ← when asked with `.back()`.
    pub fn ask(self) -> Result<i64> {
        if !interactive() {
            return self.unasked();
        }
        self.run(&mut Ui::open()?)
    }

    /// The number as it's shown, with its suffix.
    pub(super) fn shown(&self, value: i64) -> String {
        format!("{value}{}", self.suffix)
    }

    pub(super) fn unasked(&self) -> Result<i64> {
        match read_piped()? {
            Some(line) => self.answer_from(&line),
            None => Ok(self.start()),
        }
    }

    /// The answer a line read from a pipe gives.
    pub(super) fn answer_from(&self, line: &str) -> Result<i64> {
        let said = line.trim();
        if said.is_empty() {
            return Ok(self.start());
        }
        let number = said.strip_suffix(self.suffix.trim()).unwrap_or(said).trim();
        match number.parse::<i64>() {
            Ok(n) if (self.min..=self.max).contains(&n) => Ok(n),
            _ => Err(Error::Invalid(format!(
                "“{said}” isn't a number from {} to {}",
                self.min, self.max
            ))),
        }
    }

    /// The default, within the range.
    fn start(&self) -> i64 {
        self.default.clamp(self.min, self.max)
    }

    /// The bar with its knob at `value`.
    fn bar(&self, value: i64) -> String {
        let span = (self.max - self.min).max(1) as f64;
        let at = (((value - self.min) as f64 / span) * (BAR - 1) as f64).round() as usize;
        (0..BAR)
            .map(|i| match i.cmp(&at) {
                std::cmp::Ordering::Less => paint(sample(RAMP, i as f32 / (BAR - 1) as f32), "━"),
                std::cmp::Ordering::Equal => paint(ROSE, "●"),
                std::cmp::Ordering::Greater => paint(TRACK, "─"),
            })
            .collect()
    }

    pub(super) fn run(&self, ui: &mut Ui) -> Result<i64> {
        let question = self.question.as_str();
        let mut value = self.start();
        let by = |n: i64, steps: i64| {
            n.saturating_add(steps.saturating_mul(self.step))
                .clamp(self.min, self.max)
        };
        loop {
            ui.draw(&[
                format!(
                    "{}  {}  {}{}",
                    ask(question),
                    self.bar(value),
                    bold(&paint(BLUSH, &self.shown(value))),
                    back_hint(self.back)
                ),
                keys("←→ change · pgup/pgdn faster · home/end the ends · enter choose"),
            ]);
            value = match ui.key()? {
                Key::Left | Key::Char('h') if value == self.min && self.back => return Err(ui.back()),
                Key::Left | Key::Char('h') | Key::Down | Key::Char('j') => by(value, -1),
                Key::Right | Key::Char('l') | Key::Up | Key::Char('k') => by(value, 1),
                Key::PageDown => by(value, -10),
                Key::PageUp => by(value, 10),
                Key::Home => self.min,
                Key::End => self.max,
                Key::Enter => break,
                Key::Esc | Key::Interrupt => return Err(cancel(&mut ui.frame, question)),
                _ => value,
            };
        }
        ui.draw(&[answered(question, &self.shown(value))]);
        Ok(value)
    }
}
