//! A list put in order.

use super::*;
use crate::style::palette::PETAL;

/// The options put in order, best first: move to one, pick it up with Space, carry it up or
/// down with ↑↓, put it down with Space again, and Enter when they're in order. Returns the
/// options' numbers in the order chosen. [`Rank`] has more options.
///
/// ```no_run
/// let order = tinsel::prompt::rank("Regions, nearest first", &["eu-west", "us-east", "ap-south"])?;
/// # Ok::<(), tinsel::prompt::Error>(())
/// ```
///
/// # Errors
///
/// [`Error::Cancelled`] on Ctrl-C or Esc, [`Error::NoOptions`] with nothing to put in order,
/// [`Error::NotATerminal`] when there's no terminal to ask on and no line to read,
/// [`Error::Invalid`] when a line read from a pipe isn't an order it can follow, and
/// [`Error::Io`] when the terminal can't be used.
pub fn rank<S: AsRef<str>>(question: &str, options: &[S]) -> Result<Vec<usize>> {
    Rank::new(question).options(options.iter().map(AsRef::as_ref)).ask()
}

/// Options to put in order, with going back. [`rank`] is the shortcut.
///
/// ```no_run
/// use tinsel::prompt::Rank;
///
/// let order = Rank::new("Run these first").options(["lint", "test", "build"]).ask()?;
/// # Ok::<(), tinsel::prompt::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct Rank {
    pub(super) question: String,
    pub(super) options: Vec<String>,
    pub(super) back: bool,
    /// The order to start from, as the options' numbers: as given, unless a [`Form`] has an
    /// earlier answer.
    pub(super) initial: Option<Vec<usize>>,
}

impl Rank {
    /// Nothing to put in order yet.
    pub fn new(question: impl Into<String>) -> Self {
        Rank {
            question: question.into(),
            options: Vec::new(),
            back: false,
            initial: None,
        }
    }

    /// Add an option.
    #[must_use]
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.options.push(option.into());
        self
    }

    /// Add several options, in the order they start in.
    #[must_use]
    pub fn options<S: Into<String>>(mut self, options: impl IntoIterator<Item = S>) -> Self {
        self.options.extend(options.into_iter().map(Into::into));
        self
    }

    /// Let ← go back to the question before, as [`Error::Back`], while nothing's picked up.
    #[must_use]
    pub fn back(mut self) -> Self {
        self.back = true;
        self
    }

    /// Ask the question. Without a terminal, reads a line from stdin: the options' names or
    /// numbers (from 1) separated by commas, best first, any left out following in the order
    /// given; or nothing, for the order given.
    ///
    /// # Errors
    ///
    /// As [`rank`]'s, and [`Error::Back`] on ← when asked with `.back()`.
    pub fn ask(self) -> Result<Vec<usize>> {
        if self.options.is_empty() {
            return Err(Error::NoOptions);
        }
        if !interactive() {
            return self.unasked();
        }
        self.run(&mut Ui::open()?)
    }

    /// The options' names in `order`, as an answer is shown.
    pub(super) fn shown(&self, order: &[usize]) -> String {
        let names: Vec<&str> = order.iter().map(|&i| self.options[i].as_str()).collect();
        summary(&names)
    }

    pub(super) fn unasked(&self) -> Result<Vec<usize>> {
        match read_piped()? {
            Some(line) => self.answer_from(&line),
            None => Ok(self.start()),
        }
    }

    /// The answer a line read from a pipe gives.
    pub(super) fn answer_from(&self, line: &str) -> Result<Vec<usize>> {
        let start = self.start();
        let mut order = Vec::new();
        for said in line.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let number = said
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=self.options.len()).contains(n));
            let found = self
                .options
                .iter()
                .position(|o| o.eq_ignore_ascii_case(said))
                .or(number.map(|n| n - 1));
            match found {
                Some(i) if !order.contains(&i) => order.push(i),
                Some(_) => return Err(Error::Invalid(format!("“{said}” is in the order twice"))),
                None => return Err(Error::Invalid(format!("there's no option “{said}” to put in order"))),
            }
        }
        let rest: Vec<usize> = start.into_iter().filter(|i| !order.contains(i)).collect();
        order.extend(rest);
        Ok(order)
    }

    fn start(&self) -> Vec<usize> {
        let n = self.options.len();
        match &self.initial {
            Some(order) if order.len() == n && (0..n).all(|i| order.contains(&i)) => order.clone(),
            _ => (0..n).collect(),
        }
    }

    pub(super) fn run(&self, ui: &mut Ui) -> Result<Vec<usize>> {
        let question = self.question.as_str();
        let mut order = self.start();
        let (mut at, mut held) = (0, false);
        let wide = order.len().to_string().len();
        loop {
            let mut lines = vec![format!("{}{}", ask(question), back_hint(self.back && !held))];
            for (row, &i) in order.iter().enumerate() {
                let number = paint(MUTED, &format!("{:>wide$}.", row + 1));
                let name = &self.options[i];
                lines.push(match (row == at, held) {
                    (true, true) => format!("  {} {number} {}", paint(ROSE, "↕"), bold(&paint(PETAL, name))),
                    (true, false) => format!("  {} {number} {}", paint(ROSE, "›"), bold(&paint(TEXT, name))),
                    _ => format!("    {number} {}", paint(SOFT, name)),
                });
            }
            let hint = if held {
                "↑↓ carry it · space put it down · enter done"
            } else {
                "↑↓ move · space pick up · enter done"
            };
            lines.push(keys(hint));
            ui.draw(&lines);
            match ui.key()? {
                Key::Up | Key::Char('k') if at > 0 => {
                    if held {
                        order.swap(at, at - 1);
                    }
                    at -= 1;
                }
                Key::Down | Key::Char('j') if at + 1 < order.len() => {
                    if held {
                        order.swap(at, at + 1);
                    }
                    at += 1;
                }
                Key::Home | Key::Char('g') if held => {
                    let item = order.remove(at);
                    order.insert(0, item);
                    at = 0;
                }
                Key::End | Key::Char('G') if held => {
                    let item = order.remove(at);
                    order.push(item);
                    at = order.len() - 1;
                }
                Key::Home | Key::Char('g') => at = 0,
                Key::End | Key::Char('G') => at = order.len() - 1,
                Key::Space => held = !held,
                Key::Left if self.back && !held => return Err(ui.back()),
                Key::Enter => break,
                Key::Esc if held => held = false,
                Key::Esc | Key::Interrupt => return Err(cancel(&mut ui.frame, question)),
                _ => {}
            }
        }
        ui.draw(&[answered(question, &self.shown(&order))]);
        Ok(order)
    }
}
