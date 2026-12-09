<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::prompt

On this page: `Error`, `Result`, `intro`, `outro`, `outro_cancel`, `Date`, `date`, `editor`, `Question`, `Form`, `Answers`, `confirm`, `Confirm`, `Input`, `input`, `password`, `confirm_typing`, `number`, `select`, `Select`, `multiselect`, `MultiSelect`, `Dropdown`, `rank`, `Rank`, `script`, `typed`, `Script`, `slider`, `Slider`, `toggle`, `Toggle`.

Questions: yes/no (or a switch), a line of text, a password, a number (or a slider), a
date, one of a list, several of a list, a list put in order, or a longer answer in the
user's editor. `intro` and `outro` run a thin rail down the side of a set of them.

Drawn on stderr, so stdout stays clean for piping. Each question collapses to a single
`●  question  answer` line once answered.

Every question returns a `Result`, whose error says what happened in a way you can
match on: `Error::Cancelled` when someone presses Ctrl-C or Esc, `Error::NotATerminal`
when there's no one to ask (no terminal on stdin, or none on stderr to show the question
on). Without a terminal on stdin, `confirm` and the text questions (`input`, `number`,
`date`) read a line, so scripts can still drive them (`echo yes | my-cli`); an answer
read that way that doesn't make sense or fails validation is an `Error::Invalid`.

```rust
use tinsel::prompt;

fn main() -> Result<(), prompt::Error> {
    let name = prompt::input("Project name", Some("my-app"))?;
    let target = prompt::select("Deploy to", &["staging", "production"])?;
    if prompt::confirm("Go?", true)? {
        tinsel::success(&format!("deploying {name} to target #{target}"));
    }
    Ok(())
}
```

For more control over a text question (a placeholder, validation), build an `Input`:

```rust
use tinsel::prompt::Input;

let port = Input::new("Port")
    .placeholder("8080")
    .validate(|s| match s.parse::<u16>() {
        Ok(p) if p >= 1024 => Ok(()),
        _ => Err("pick a port from 1024 to 65535".into()),
    })
    .ask()?;
```

Lists have builders too: `Select` and `MultiSelect` add groups under headings,
options that can't be picked (and why), a hint and validation, and `Dropdown` is for
long lists like versions, with notes and badges and room to type an answer of your own.
`Select` and `MultiSelect` answer with the numbers of the options chosen, so the same
label can appear twice; `Dropdown` answers with the text, since an answer typed in
has no number. All three start on the options given to `selected`.

**Testing a flow of questions**

`script` answers questions from a list of keys instead of the keyboard, on the current
thread, for as long as the `Script` it returns lives. Questions then draw nothing, and
`Script::answered` says what each one ended on, so a test can run the real code that
asks them.

```rust
use tinsel::keys::Key;
use tinsel::prompt::{self, Select};

let keys = prompt::script([Key::Down, Key::Enter]);
let picked = Select::new("Deploy to").options(["staging", "production"]).ask()?;
assert_eq!(picked, 1);
assert_eq!(keys.answered(), ["●  Deploy to  production"]);
```

**Going back**

A `Form` asks several questions as one, going back and forth between them, and shows
all the answers at the end to change any of them.

For questions asked one after another, `.back()` lets ← go back: the question returns
`Error::Back` and you ask the one before it again. → always answers, as Enter does (in
typed answers, from the end of the line), so a flow can be stepped through with the arrows.

```rust
use tinsel::prompt::{Error, Input, Select};

let (mut name, mut target) = (String::new(), 0);
let mut step = 0;
while step < 2 {
    let asked = match step {
        0 => Input::new("Project name").ask().map(|n| name = n),
        _ => Select::new("Deploy to").options(["staging", "production"]).back().ask().map(|t| target = t),
    };
    match asked {
        Ok(()) => step += 1,
        Err(Error::Back) => step -= 1,
        Err(e) => return Err(e),
    }
}
```

## Error

`tinsel::prompt::Error` · enum

```rust
pub enum Error
```

Why a question didn't get an answer.

**Variants**

```rust
Cancelled,
```

The person pressed Ctrl-C or Esc: they want to stop altogether. Exiting with status
130 is the convention.

```rust
Back,
```

The person pressed ← to go back to the question before, to change their answer. Only
questions asked with `.back()` (on `Confirm`, `Input`, `Select`, `MultiSelect`
and `Dropdown`) return it, so the caller can ask the previous question again; the
question is cleared from the screen. Unlike `Error::Cancelled`, the person wants to
carry on.

```rust
NotATerminal,
```

There's no terminal to ask on (stdin is a pipe or a file, or stderr, where questions
are drawn, isn't a terminal), and this question has no sensible non-interactive
answer.

```rust
NoOptions,
```

A list question was given nothing to choose from.

```rust
Invalid(String),
```

An answer read without a terminal (from a pipe or file) didn't pass validation. On a
terminal the person is simply asked again.

```rust
Io(io::Error),
```

Reading the keyboard, setting up the terminal or running the editor failed.

## Result

`tinsel::prompt::Result` · type

```rust
pub type Result<T> = std::result::Result<T, Error>
```

What every question returns.

## intro

`tinsel::prompt::intro` · fn

```rust
pub fn intro(title: &str)
```

Open a run of questions with a title: from here to `outro`, a thin line runs down the
side of them, joining each answer to the next.

```rust
use tinsel::prompt;

prompt::intro("create-app");
let name = prompt::input("Project name", Some("my-app"))?;
let ts = prompt::toggle("TypeScript", true)?;
prompt::outro("all set: cd my-app to start");
```

```text
  ┌  create-app
  │
  ●  Project name  my-app
  │
  ●  TypeScript  on
  │
  └  all set: cd my-app to start
```

## outro

`tinsel::prompt::outro` · fn

```rust
pub fn outro(message: &str)
```

Close the run of questions `intro` opened, with a last word.

## outro_cancel

`tinsel::prompt::outro_cancel` · fn

```rust
pub fn outro_cancel(message: &str)
```

Close the run of questions `intro` opened, when they were cancelled or something went
wrong: the last word is in red.

```rust
use tinsel::prompt;

prompt::intro("create-app");
if let Err(prompt::Error::Cancelled) = prompt::input("Project name", None) {
    prompt::outro_cancel("nothing was made");
    std::process::exit(130);
}
```

## Date

`tinsel::prompt::Date` · struct

```rust
pub struct Date
```

A calendar date, as returned by `prompt::date` and shown by
`app::Calendar`. Shown and parsed as `YYYY-MM-DD`.

Always a day that exists: make one with `Date::new`, which turns down a 13th month or a
February 30th, or parse one from text.

```rust
use tinsel::prompt::Date;

let pi_day = Date::new(2026, 3, 14).unwrap();
assert_eq!((pi_day.year(), pi_day.month(), pi_day.day()), (2026, 3, 14));
assert_eq!("2026-03-14".parse(), Ok(pi_day));
assert_eq!(Date::new(2026, 2, 30), None);
```

**Methods**

```rust
pub fn new(year: i32, month: u8, day: u8) -> Option<Date>
```

A date, if it exists (no February 30th).

```rust
pub fn year(self) -> i32
```

The year, e.g. 2026.

```rust
pub fn month(self) -> u8
```

The month, 1-12.

```rust
pub fn day(self) -> u8
```

The day of the month, from 1.

```rust
pub fn today() -> Date
```

Today, in the local time zone where that can be found (Unix), otherwise in UTC.

```rust
pub fn unix_days(self) -> i64
```

Days since 1970-01-01, less than 0 before it: a day as a number, to count between,
keep or group by.

```rust
use tinsel::prompt::Date;

assert_eq!(Date::new(1970, 1, 2).unwrap().unix_days(), 1);
let (a, b) = (Date::new(2026, 2, 27).unwrap(), Date::new(2026, 3, 2).unwrap());
assert_eq!(b.unix_days() - a.unix_days(), 3);
```

```rust
pub fn from_unix_days(z: i64) -> Option<Date>
```

The date `z` days after 1970-01-01 (before, for less than 0), unless its year doesn't
fit in an `i32`.

```rust
use tinsel::prompt::Date;

assert_eq!(Date::from_unix_days(20_791), Date::new(2026, 12, 4));
assert_eq!(Date::from_unix_days(-1), Date::new(1969, 12, 31));
```

```rust
pub fn add_days(self, n: i64) -> Date
```

`n` days on (back, for less than 0), or the same day if that would leave the years an
`i32` can hold.

```rust
use tinsel::prompt::Date;

let day = Date::new(2026, 12, 31).unwrap();
assert_eq!(day.add_days(1), Date::new(2027, 1, 1).unwrap());
```

```rust
pub fn add_months(self, n: i32) -> Date
```

The same day `n` months on, or the month's last day if it's shorter. Stays put if
that would leave the years an `i32` can hold.

```rust
use tinsel::prompt::Date;

let day = Date::new(2026, 1, 31).unwrap();
assert_eq!(day.add_months(1), Date::new(2026, 2, 28).unwrap());
```

```rust
pub fn weekday(self) -> usize
```

The day of the week, 0 for Monday through 6 for Sunday.

## date

`tinsel::prompt::date` · fn

```rust
pub fn date(question: &str, default: Option<Date>) -> Result<Date>
```

A date picked from a calendar: ←→ move a day, ↑↓ a week, PgUp/PgDn (or `` ``) a month,
`t` jumps to today. Starts on `default`, or today.

```rust
let when = tinsel::prompt::date("Release on", None)?;
println!("{when}");   // 2026-11-12
```

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NotATerminal` when there's no terminal to ask
on and no line to read, `Error::Invalid` when a line read from a pipe isn't an answer it
takes, and `Error::Io` when the terminal can't be used.

## editor

`tinsel::prompt::editor` · fn

```rust
pub fn editor(question: &str, initial: &str) -> Result<String>
```

A longer answer written in the user's editor (`$VISUAL`, then `$EDITOR`, then `vi`, or
Notepad on Windows), starting from `initial`. Returns what was saved. For commit messages,
release notes, anything more than a line.

```rust
let notes = tinsel::prompt::editor("Release notes", "## What's new\n\n")?;
```

**Errors**

`Error::NotATerminal` without a terminal (or while a `script` answers the questions,
since an editor can't be scripted), `Error::Cancelled` if the editor exits with an error
(`:cq` in vim), and `Error::Io` if it can't be started or its file read.

## Question

`tinsel::prompt::Question` · enum

```rust
pub enum Question<'a>
```

One question in a `Form`: any of the builders, which turn into one with `into()`.

**Variants**

```rust
Confirm(Confirm),
```

Yes or no.

```rust
Input(Input<'a>),
```

A line of text.

```rust
Select(Select<'a>),
```

One of a list.

```rust
MultiSelect(MultiSelect<'a>),
```

Several of a list.

```rust
Dropdown(Dropdown<'a>),
```

One of a long list, or an answer typed in.

```rust
Toggle(Toggle),
```

Yes or no, as a switch.

```rust
Slider(Slider),
```

A number along a bar.

```rust
Rank(Rank),
```

The options put in order.

## Form

`tinsel::prompt::Form` · struct

```rust
pub struct Form<'a>
```

Questions asked one after another as a group: ← goes back to the one before (with its
answer still there to change), and once they're all answered, a last question shows the
answers and offers to change any of them before going on.

Each question is given a name to find its answer by. Without a terminal the questions are
answered as they would be on their own (lines read from stdin, or what's `selected`), and
there's no review.

```rust
use tinsel::prompt::{Confirm, Form, Input, MultiSelect, Select};

let answers = Form::new()
    .question("name", Input::new("Project name").default("my-app"))
    .question("target", Select::new("Deploy to").options(["staging", "production"]))
    .question("services", MultiSelect::new("Services").options(["api", "web", "worker"]))
    .question("tag", Confirm::new("Tag the release?").default(true))
    .ask()?;

let name = answers.text("name");
let target = answers.choice("target");
let services = answers.choices("services");
let tag = answers.yes("tag");
```

```text
  ●  Project name  my-app
  ●  Deploy to  production
  ●  Services  api, worker
  ●  Tag the release?  yes
  ?  All good?
    › yes, carry on
    change
      Project name                     my-app
      Deploy to                    production
      …
```

**Methods**

```rust
pub fn new() -> Self
```

A form with no questions yet.

```rust
pub fn question(mut self, name: impl Into<String>, question: impl Into<Question<'a>>) -> Self
```

Add a question, and the name its answer is found by in the `Answers`. Its own
`.back()` needn't be set: every question after the first can go back.

```rust
pub fn ask(mut self) -> Result<Answers>
```

Ask the questions, then offer to change any answer before returning them all.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc at any question, `Error::NoOptions` when a list has
nothing to choose, and otherwise whatever a question asked on its own would return
without a terminal (`Error::NotATerminal`, `Error::Invalid`) or when the terminal can't
be used (`Error::Io`).

## Answers

`tinsel::prompt::Answers` · struct

```rust
pub struct Answers
```

The answers to a `Form`, by the name each question was given.

Asking for a name the form doesn't have, or for the wrong kind of answer (`text` for a
yes or no question, say), panics: it's a mistake in the code, not something the person
answering could have done. `has` checks first.

**Methods**

```rust
pub fn has(&self, name: &str) -> bool
```

Whether the form has a question called `name`, for one that's only asked sometimes.

```rust
use tinsel::keys::Key;
use tinsel::prompt::{self, Confirm, Form, Input};

let releasing = false;
let mut form = Form::new().question("name", Input::new("Project name"));
if releasing {
    form = form.question("tag", Confirm::new("Tag the release?"));
}
let answers = form.ask()?;
let tag = answers.has("tag") && answers.yes("tag");
assert!(!tag);
```

```rust
pub fn yes(&self, name: &str) -> bool
```

A `Confirm`'s answer.

```rust
pub fn text(&self, name: &str) -> &str
```

An `Input`'s or a `Dropdown`'s answer.

```rust
pub fn choice(&self, name: &str) -> usize
```

A `Select`'s answer: the number of the option chosen.

```rust
pub fn number(&self, name: &str) -> i64
```

A `Slider`'s answer.

```rust
pub fn order(&self, name: &str) -> &[usize]
```

A `Rank`'s answer: the options' numbers, best first.

```rust
pub fn choices(&self, name: &str) -> &[usize]
```

A `MultiSelect`'s answer: the numbers of the options ticked, in order.

## confirm

`tinsel::prompt::confirm` · fn

```rust
pub fn confirm(question: &str, default: bool) -> Result<bool>
```

Yes or no. Enter takes the default. `Confirm` has more options.

Without a terminal it reads a line instead: `y`, `yes`, `n` or `no` in any case, and an
empty line (or the end of the input) takes the default. Anything else is an
`Error::Invalid`, unless the question is `lenient`.

```rust
if tinsel::prompt::confirm("Deploy to production?", false)? {
    tinsel::success("deploying");
}
```

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NotATerminal` when there's no terminal to ask
on and no line to read, `Error::Invalid` when a line read from a pipe isn't an answer it
takes, and `Error::Io` when the terminal can't be used.

## Confirm

`tinsel::prompt::Confirm` · struct

```rust
pub struct Confirm
```

A yes or no question with options. `confirm` is the shortcut. Answers no unless given
a `default`.

```rust
use tinsel::prompt::Confirm;

let tag = Confirm::new("Tag the release?").default(true).back().ask()?;
```

**Methods**

```rust
pub fn new(question: impl Into<String>) -> Self
```

A yes or no question.

```rust
pub fn default(mut self, yes: bool) -> Self
```

The answer when Enter or → is pressed (or an empty line is piped in).

```rust
pub fn back(mut self) -> Self
```

Let ← go back to the question before, as `Error::Back`.

```rust
pub fn end_of_input(mut self, yes: bool) -> Self
```

The answer when there's no terminal and the piped input has already ended, so a
script that runs out of answers can say no. The `default` unless set.

```rust
pub fn lenient(mut self) -> Self
```

Read a piped answer the way shell scripts often do: anything starting with `y` or `Y`
is yes, anything else is no, and an empty line takes the `default`.
Without it, only `y`, `yes`, `n` and `no` (in any case) are answers, and anything else
is an `Error::Invalid`. Keys typed at a terminal work the same either way.

```rust
use tinsel::prompt::Confirm;

// `echo yep | my-cli` says yes, `echo nope | my-cli` says no
let go = Confirm::new("Go?").lenient().ask()?;
```

```rust
pub fn ask(self) -> Result<bool>
```

Ask the question. Without a terminal, reads the answer from stdin as `confirm` does.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::Back` on ← when asked with `.back()`,
`Error::NotATerminal` when there's no terminal to ask on and no line to read,
`Error::Invalid` when a line read from a pipe isn't an answer it takes, and `Error::Io` when
the terminal can't be used.

## Input

`tinsel::prompt::Input` · struct

```rust
pub struct Input<'a>
```

A text question with options: a default, a placeholder, hidden input, and validation that
asks again until the answer passes. `input` and `password` are shortcuts for the
common cases.

The answer can be edited as you'd expect: ←→ move, Home/End (or Ctrl-A/Ctrl-E) jump,
Ctrl-U clears, Ctrl-W deletes a word. With `suggestions`,
`complete` or `paths`, the best match shows dim
after the cursor; Tab takes it, and pressing Tab again moves through the others.

**Methods**

```rust
pub fn new(question: impl Into<String>) -> Self
```

A text question.

```rust
pub fn suggestions<S: Into<String>>(self, options: impl IntoIterator<Item = S>) -> Self
```

Offer these answers as you type: those starting with what's typed (ignoring case).

```rust
let region = tinsel::prompt::Input::new("Region")
    .suggestions(["eu-west-1", "eu-west-2", "us-east-1"])
    .ask()?;
```

```rust
pub fn complete(mut self, complete: impl Fn(&str) -> Vec<String> + 'a) -> Self
```

Offer whatever `complete` returns for the text typed so far, best first. Each
suggestion is a whole answer, not just the rest of it.

```rust
pub fn paths(self) -> Self
```

Complete file and folder paths, like a shell: Tab fills in names from the folder
typed so far (`~` is your home folder), and folders end in `/`.

```rust
pub fn default(mut self, value: impl Into<String>) -> Self
```

The answer if Enter is pressed without typing anything, shown dim until you type.

```rust
pub fn initial(mut self, text: impl Into<String>) -> Self
```

Text already typed in when the question opens, with the cursor at its end, to edit or
take as it is: the current value, say. Without a terminal, an empty line takes it.

```rust
let name = tinsel::prompt::Input::new("Name").initial("api-gateway").ask()?;
```

```rust
pub fn placeholder(mut self, text: impl Into<String>) -> Self
```

Dim example text shown until you type. Unlike a default, it's never the answer.

```rust
pub fn password(mut self) -> Self
```

Show what's typed as dots. A password is never read from a pipe: without a terminal,
`ask` is an `Error::NotATerminal`. A `default` shows
as dots too, and how long it is stays hidden.

```rust
pub fn validate(mut self, check: impl Fn(&str) -> std::result::Result<(), String> + 'a) -> Self
```

Check the answer when Enter is pressed. An `Err` is shown under the question, which
is asked again. The default is checked too, if it's used.

```rust
pub fn back(mut self) -> Self
```

Let ← go back to the question before, as `Error::Back`, when the cursor is at the
start of the line (so ← still moves through what's typed).

```rust
use tinsel::prompt::{Error, Input};

match Input::new("Project name").back().ask() {
    Ok(name) => println!("{name}"),
    Err(Error::Back) => { /* ask the question before again */ }
    Err(e) => return Err(e),
}
```

```rust
pub fn ask(self) -> Result<String>
```

Ask the question.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::Back` on ← when asked with `.back()`,
`Error::NotATerminal` when there's no terminal to ask on and no line to read,
`Error::Invalid` when a line read from a pipe isn't an answer it takes, and `Error::Io` when
the terminal can't be used. A `password` is never read from a pipe, so
without a terminal it's an `Error::NotATerminal`.

## input

`tinsel::prompt::input` · fn

```rust
pub fn input(question: &str, default: Option<&str>) -> Result<String>
```

A line of text. An empty answer takes the default, shown dim until you type.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NotATerminal` when there's no terminal to ask
on and no line to read, `Error::Invalid` when a line read from a pipe isn't an answer it
takes, and `Error::Io` when the terminal can't be used.

## password

`tinsel::prompt::password` · fn

```rust
pub fn password(question: &str) -> Result<String>
```

A line of text shown as dots.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NotATerminal` without a terminal, since a
password is never read from a pipe, and `Error::Io` when the terminal can't be used.

## confirm_typing

`tinsel::prompt::confirm_typing` · fn

```rust
pub fn confirm_typing(question: &str, expected: &str) -> Result<()>
```

Make someone type `expected` exactly before going on: for things that can't be undone,
like deleting an app. Returns once they have; Esc or Ctrl-C is `Error::Cancelled`.

```rust
tinsel::prompt::confirm_typing("Delete my-app and all its data?", "my-app")?;
```

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NotATerminal` when there's no terminal to ask
on and no line to read, `Error::Invalid` when a line read from a pipe isn't an answer it
takes, and `Error::Io` when the terminal can't be used.

## number

`tinsel::prompt::number` · fn

```rust
pub fn number<T>(question: &str, default: Option<T>) -> Result<T>
where
    T: FromStr + fmt::Display,
```

A number of any type that parses from text (`u16`, `f64`, …). Anything that doesn't parse
is refused and asked again.

```rust
let replicas: u32 = tinsel::prompt::number("Replicas", Some(3))?;
```

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NotATerminal` when there's no terminal to ask
on and no line to read, `Error::Invalid` when a line read from a pipe isn't an answer it
takes, and `Error::Io` when the terminal can't be used.

## select

`tinsel::prompt::select` · fn

```rust
pub fn select(question: &str, options: &[&str]) -> Result<usize>
```

One of a list, moved through with ↑↓ (or j/k). Returns the chosen index. In lists longer
than eight, typing narrows the list to options containing those letters in order, and
Esc clears what's typed before it cancels. `Select` has more options.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NoOptions` when there's nothing to choose,
`Error::NotATerminal` when there's no terminal to ask on, and `Error::Io` when the
terminal can't be used.

## Select

`tinsel::prompt::Select` · struct

```rust
pub struct Select<'a>
```

One of a list, with options: where to start, groups under headings, options that can't be
picked (and why), notes and badges, a hint, validation and going back. `select` is the
shortcut. Returns the number of the chosen option, counting from 0 in the order they
were added.

↑↓ (or j/k) move, PgUp/PgDn move a page. Lists longer than `rows` filter
as you type, and Esc clears the filter before it cancels.

Without a terminal, the `selected` option is the answer, if there is one;
otherwise it's `Error::NotATerminal`.

```rust
use tinsel::prompt::Select;

let target = Select::new("Deploy to")
    .hint("production needs a second approval")
    .heading("Shared")
    .option("staging")
    .option("production")
    .disabled("legacy", "retired")
    .heading("Yours")
    .option("preview")
    .selected(0)
    .ask()?;
```

**Methods**

```rust
pub fn option(mut self, label: impl Into<String>) -> Self
```

Add an option. Options are numbered from 0 in the order they're added,
disabled ones included, and the answer is given as those numbers.

```rust
pub fn options<S: Into<String>>(mut self, labels: impl IntoIterator<Item = S>) -> Self
```

Add several options.
```rust
let answer = tinsel::prompt::Select::new("Deploy to").options(["staging", "production"]).ask()?;
```

```rust
pub fn disabled(mut self, label: impl Into<String>, reason: impl Into<String>) -> Self
```

Add an option that can't be picked, drawn dim with the reason after it. The
cursor skips over it, but it still takes up a number.
```rust
let answer = tinsel::prompt::Select::new("Deploy to")
    .option("staging")
    .disabled("production", "frozen until Monday")
    .ask()?;
```

```rust
pub fn heading(mut self, title: impl Into<String>) -> Self
```

Start a group: a heading over the options added after it. It's not an option,
so it can't be picked and takes up no number.
```rust
let answer = tinsel::prompt::Select::new("Service")
    .heading("Frontend")
    .options(["web", "docs"])
    .heading("Backend")
    .options(["api", "worker"])
    .ask()?;
```

```rust
pub fn note(mut self, text: impl Into<String>) -> Self
```

Muted text lined up on the right of the option added last, such as when it
was made.
```rust
let answer = tinsel::prompt::Select::new("Version")
    .option("v1.2.0").note("3 days ago").badge("latest")
    .option("v1.1.0").note("2 weeks ago")
    .ask()?;
```

```rust
pub fn badge(mut self, label: impl Into<String>) -> Self
```

A small badge after the option added last, such as `latest` or `current`.
Call it again for another.

```rust
pub fn dim(mut self) -> Self
```

Draw the option added last quieter than the rest, for ones that are less
likely to be wanted (a pre-release, say). It can still be picked.

```rust
pub fn hint(mut self, text: impl Into<String>) -> Self
```

A muted line under the question, to say more about what's being asked.

```rust
pub fn back(mut self) -> Self
```

Let ← go back to the question before, as `Error::Back`.

```rust
pub fn rows(mut self, rows: usize) -> Self
```

How many rows to show at once (8 unless set); longer lists scroll, with a
count of what's above and below.

```rust
pub fn new(question: impl Into<String>) -> Self
```

A question with one answer from a list.

```rust
pub fn selected(mut self, index: usize) -> Self
```

Start on this option (by number), and answer with it when there's no terminal.

```rust
pub fn validate(mut self, check: impl Fn(usize) -> std::result::Result<(), String> + 'a) -> Self
```

Check the choice when Enter is pressed. An `Err` is shown under the question, which
stays open.

```rust
let size = tinsel::prompt::Select::new("Size")
    .options(["small", "large"])
    .validate(|i| if i == 1 { Err("large needs a paid plan".into()) } else { Ok(()) })
    .ask()?;
```

```rust
pub fn ask(self) -> Result<usize>
```

Ask the question. The answer is the chosen option's number, counted from 0 in the
order options were added (headings don't count).

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::Back` on ← when asked with `.back()`,
`Error::NoOptions` when there's nothing to choose, `Error::NotATerminal` when there's no
terminal to ask on (unless an option is `selected`), and `Error::Io` when
the terminal can't be used.

## multiselect

`tinsel::prompt::multiselect` · fn

```rust
pub fn multiselect(question: &str, options: &[&str], selected: &[usize]) -> Result<Vec<usize>>
```

Several of a list: space toggles, `a` toggles all, enter confirms. Returns the chosen
indices in order. In lists longer than eight, typing filters and Ctrl-A toggles all of
what's shown. `MultiSelect` has more options.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NoOptions` when there's nothing to choose,
`Error::NotATerminal` when there's no terminal to ask on, and `Error::Io` when the
terminal can't be used.

## MultiSelect

`tinsel::prompt::MultiSelect` · struct

```rust
pub struct MultiSelect<'a>
```

Several of a list, with options: some ticked to start with, groups under headings,
options that can't be picked (and why), notes and badges, a hint, validation and going
back. `multiselect` is the shortcut. Returns the numbers of the chosen options in
order, counting from 0 in the order they were added.

Space toggles, `a` toggles all (Ctrl-A, all of what's shown, in lists that filter as you
type), Enter is done.

Without a terminal, the `selected` options are the answer, if any were
given; otherwise it's `Error::NotATerminal`.

```rust
use tinsel::prompt::MultiSelect;

let services = MultiSelect::new("Restart")
    .options(["api", "web", "worker"])
    .selected(&[0])
    .validate(|picked| if picked.is_empty() { Err("pick at least one".into()) } else { Ok(()) })
    .ask()?;
```

**Methods**

```rust
pub fn option(mut self, label: impl Into<String>) -> Self
```

Add an option. Options are numbered from 0 in the order they're added,
disabled ones included, and the answer is given as those numbers.

```rust
pub fn options<S: Into<String>>(mut self, labels: impl IntoIterator<Item = S>) -> Self
```

Add several options.
```rust
let answer = tinsel::prompt::MultiSelect::new("Deploy to").options(["staging", "production"]).ask()?;
```

```rust
pub fn disabled(mut self, label: impl Into<String>, reason: impl Into<String>) -> Self
```

Add an option that can't be picked, drawn dim with the reason after it. The
cursor skips over it, but it still takes up a number.
```rust
let answer = tinsel::prompt::MultiSelect::new("Deploy to")
    .option("staging")
    .disabled("production", "frozen until Monday")
    .ask()?;
```

```rust
pub fn heading(mut self, title: impl Into<String>) -> Self
```

Start a group: a heading over the options added after it. It's not an option,
so it can't be picked and takes up no number.
```rust
let answer = tinsel::prompt::MultiSelect::new("Service")
    .heading("Frontend")
    .options(["web", "docs"])
    .heading("Backend")
    .options(["api", "worker"])
    .ask()?;
```

```rust
pub fn note(mut self, text: impl Into<String>) -> Self
```

Muted text lined up on the right of the option added last, such as when it
was made.
```rust
let answer = tinsel::prompt::MultiSelect::new("Version")
    .option("v1.2.0").note("3 days ago").badge("latest")
    .option("v1.1.0").note("2 weeks ago")
    .ask()?;
```

```rust
pub fn badge(mut self, label: impl Into<String>) -> Self
```

A small badge after the option added last, such as `latest` or `current`.
Call it again for another.

```rust
pub fn dim(mut self) -> Self
```

Draw the option added last quieter than the rest, for ones that are less
likely to be wanted (a pre-release, say). It can still be picked.

```rust
pub fn hint(mut self, text: impl Into<String>) -> Self
```

A muted line under the question, to say more about what's being asked.

```rust
pub fn back(mut self) -> Self
```

Let ← go back to the question before, as `Error::Back`.

```rust
pub fn rows(mut self, rows: usize) -> Self
```

How many rows to show at once (8 unless set); longer lists scroll, with a
count of what's above and below.

```rust
pub fn new(question: impl Into<String>) -> Self
```

A question with any number of answers from a list.

```rust
pub fn selected(mut self, indices: &[usize]) -> Self
```

Tick these options (by number) to start with, and answer with them when there's no
terminal. Options that can't be picked stay unticked.

```rust
pub fn validate(mut self, check: impl Fn(&[usize]) -> std::result::Result<(), String> + 'a) -> Self
```

Check the choices when Enter is pressed. An `Err` is shown under the question, which
stays open.

```rust
pub fn ask(self) -> Result<Vec<usize>>
```

Ask the question. The answer is the numbers of the ticked options, in order, counted
as `Select::ask` counts them.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::Back` on ← when asked with `.back()`,
`Error::NoOptions` when there's nothing to choose, `Error::NotATerminal` when there's no
terminal to ask on (unless options are `selected`), and `Error::Io`
when the terminal can't be used.

## Dropdown

`tinsel::prompt::Dropdown` · struct

```rust
pub struct Dropdown<'a>
```

One of a long list, such as versions or branches, as a dropdown: a window of rows that
scrolls, filtering as you type, with notes lined up on the right, badges, and options
drawn quieter than the rest. With `allow_custom`, what's typed
can be the answer too. Returns the chosen option's label, or the typed answer.

Without a terminal, the `selected` option is the answer, if there is one;
otherwise it's `Error::NotATerminal`.

```rust
use tinsel::prompt::Dropdown;

let version = Dropdown::new("Roll back to")
    .option("v1.2.0").note("3 days ago").badge("latest").badge("current")
    .option("v1.2.0-rc.1").note("5 days ago").dim()
    .option("v1.1.0").note("2 weeks ago")
    .option("v1.0.0").note("2 months ago")
    .selected(2)
    .allow_custom()
    .ask()?;
```

**Methods**

```rust
pub fn option(mut self, label: impl Into<String>) -> Self
```

Add an option. Options are numbered from 0 in the order they're added,
disabled ones included, and the answer is given as those numbers.

```rust
pub fn options<S: Into<String>>(mut self, labels: impl IntoIterator<Item = S>) -> Self
```

Add several options.
```rust
let answer = tinsel::prompt::Dropdown::new("Deploy to").options(["staging", "production"]).ask()?;
```

```rust
pub fn disabled(mut self, label: impl Into<String>, reason: impl Into<String>) -> Self
```

Add an option that can't be picked, drawn dim with the reason after it. The
cursor skips over it, but it still takes up a number.
```rust
let answer = tinsel::prompt::Dropdown::new("Deploy to")
    .option("staging")
    .disabled("production", "frozen until Monday")
    .ask()?;
```

```rust
pub fn heading(mut self, title: impl Into<String>) -> Self
```

Start a group: a heading over the options added after it. It's not an option,
so it can't be picked and takes up no number.
```rust
let answer = tinsel::prompt::Dropdown::new("Service")
    .heading("Frontend")
    .options(["web", "docs"])
    .heading("Backend")
    .options(["api", "worker"])
    .ask()?;
```

```rust
pub fn note(mut self, text: impl Into<String>) -> Self
```

Muted text lined up on the right of the option added last, such as when it
was made.
```rust
let answer = tinsel::prompt::Dropdown::new("Version")
    .option("v1.2.0").note("3 days ago").badge("latest")
    .option("v1.1.0").note("2 weeks ago")
    .ask()?;
```

```rust
pub fn badge(mut self, label: impl Into<String>) -> Self
```

A small badge after the option added last, such as `latest` or `current`.
Call it again for another.

```rust
pub fn dim(mut self) -> Self
```

Draw the option added last quieter than the rest, for ones that are less
likely to be wanted (a pre-release, say). It can still be picked.

```rust
pub fn hint(mut self, text: impl Into<String>) -> Self
```

A muted line under the question, to say more about what's being asked.

```rust
pub fn back(mut self) -> Self
```

Let ← go back to the question before, as `Error::Back`.

```rust
pub fn rows(mut self, rows: usize) -> Self
```

How many rows to show at once (8 unless set); longer lists scroll, with a
count of what's above and below.

```rust
pub fn new(question: impl Into<String>) -> Self
```

A question with one answer from a long list.

```rust
pub fn selected(mut self, index: usize) -> Self
```

Start on this option (by number), and answer with it when there's no terminal.

```rust
pub fn allow_custom(mut self) -> Self
```

Let the answer be something that isn't in the list: once something's typed that
isn't an option, it's offered at the end of the list to choose.

```rust
pub fn validate(mut self, check: impl Fn(&str) -> std::result::Result<(), String> + 'a) -> Self
```

Check the answer when Enter is pressed, whether an option or typed. An `Err` is
shown under the question, which stays open.

```rust
let tag = tinsel::prompt::Dropdown::new("Tag")
    .options(["v1.1.0", "v1.0.0"])
    .allow_custom()
    .validate(|s| if s.starts_with('v') { Ok(()) } else { Err("tags start with v".into()) })
    .ask()?;
```

```rust
pub fn ask(self) -> Result<String>
```

Ask the question. The answer is the chosen option's text rather than its number,
since with `allow_custom` it may be typed and have none.

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::Back` on ← when asked with `.back()`,
`Error::NoOptions` when there's nothing to choose, `Error::NotATerminal` when there's no
terminal to ask on (unless an option is `selected`), and `Error::Io`
when the terminal can't be used.

## rank

`tinsel::prompt::rank` · fn

```rust
pub fn rank<S: AsRef<str>>(question: &str, options: &[S]) -> Result<Vec<usize>>
```

The options put in order, best first: move to one, pick it up with Space, carry it up or
down with ↑↓, put it down with Space again, and Enter when they're in order. Returns the
options' numbers in the order chosen. `Rank` has more options.

```rust
let order = tinsel::prompt::rank("Regions, nearest first", &["eu-west", "us-east", "ap-south"])?;
```

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NoOptions` with nothing to put in order,
`Error::NotATerminal` when there's no terminal to ask on and no line to read,
`Error::Invalid` when a line read from a pipe isn't an order it can follow, and
`Error::Io` when the terminal can't be used.

## Rank

`tinsel::prompt::Rank` · struct

```rust
pub struct Rank
```

Options to put in order, with going back. `rank` is the shortcut.

```rust
use tinsel::prompt::Rank;

let order = Rank::new("Run these first").options(["lint", "test", "build"]).ask()?;
```

**Methods**

```rust
pub fn new(question: impl Into<String>) -> Self
```

Nothing to put in order yet.

```rust
pub fn option(mut self, option: impl Into<String>) -> Self
```

Add an option.

```rust
pub fn options<S: Into<String>>(mut self, options: impl IntoIterator<Item = S>) -> Self
```

Add several options, in the order they start in.

```rust
pub fn back(mut self) -> Self
```

Let ← go back to the question before, as `Error::Back`, while nothing's picked up.

```rust
pub fn ask(self) -> Result<Vec<usize>>
```

Ask the question. Without a terminal, reads a line from stdin: the options' names or
numbers (from 1) separated by commas, best first, any left out following in the order
given; or nothing, for the order given.

**Errors**

As `rank`'s, and `Error::Back` on ← when asked with `.back()`.

## script

`tinsel::prompt::script` · fn

```rust
pub fn script(keys: impl IntoIterator<Item = crate::keys::Key>) -> Script
```

Answer the questions asked on this thread from `keys` instead of the keyboard, until the
returned `Script` is dropped. For tests of code that asks questions.

Questions behave as they do in a terminal (a piped stdin is ignored) but draw nothing.
A question that needs a key after the last one fails with an `Error::Io` of kind
`UnexpectedEof`. `editor` can't be scripted, so it's an `Error::NotATerminal`
meanwhile. `typed` turns text into keys.

```rust
use tinsel::keys::Key;
use tinsel::prompt;

let mut keys = prompt::typed("v2");
keys.push(Key::Enter);
let _script = prompt::script(keys);
assert_eq!(prompt::input("Version", None)?, "v2");
```

## typed

`tinsel::prompt::typed` · fn

```rust
pub fn typed(text: &str) -> Vec<crate::keys::Key>
```

The keys to type `text`, one per character.

## Script

`tinsel::prompt::Script` · struct

```rust
pub struct Script
```

Questions on this thread answered from a list of keys; made by `script`. Dropping it
gives the keyboard back.

**Methods**

```rust
pub fn answered(&self) -> Vec<String>
```

What each question showed when it was done, without colour or indent, in the order
they were asked: `●  Question  answer` for an answer, `✕  Question  cancelled`
for Esc or Ctrl-C. A question left with ← shows nothing, so it isn't listed.

```rust
pub fn remaining(&self) -> usize
```

How many keys haven't been read yet.

## slider

`tinsel::prompt::slider` · fn

```rust
pub fn slider(question: &str, min: i64, max: i64, default: i64) -> Result<i64>
```

A whole number from `min` to `max`, picked by sliding a knob along a bar with ←→: for a
setting with a range, where typing the number would be fiddly. Starts on `default`.
`Slider` has more options.

```rust
let replicas = tinsel::prompt::slider("Replicas", 1, 10, 3)?;
```

**Errors**

`Error::Cancelled` on Ctrl-C or Esc, `Error::NotATerminal` when there's no terminal to ask
on and no line to read, `Error::Invalid` when a line read from a pipe isn't a number in
the range, and `Error::Io` when the terminal can't be used.

## Slider

`tinsel::prompt::Slider` · struct

```rust
pub struct Slider
```

A number along a bar, with options: steps, a unit after it, going back. `slider` is the
shortcut. Starts at `min` unless given a `default`.

```rust
use tinsel::prompt::Slider;

let quality = Slider::new("Quality", 0, 100).step(5).default(80).suffix("%").ask()?;
```

**Methods**

```rust
pub fn new(question: impl Into<String>, min: i64, max: i64) -> Self
```

A number from `min` to `max`, either way round.

```rust
pub fn default(mut self, value: i64) -> Self
```

Where the knob starts, kept within the range.

```rust
pub fn step(mut self, step: i64) -> Self
```

How far ←→ move it: 1 unless this says otherwise. Page Up and Down move ten times as far.

```rust
pub fn suffix(mut self, suffix: impl Into<String>) -> Self
```

Text after the number, like `%` or ` pods`.

```rust
pub fn back(mut self) -> Self
```

Let ← at the bottom of the range go back to the question before, as `Error::Back`.

```rust
pub fn ask(self) -> Result<i64>
```

Ask the question. Without a terminal, reads a number from stdin, or takes the default
for an empty line.

**Errors**

As `slider`'s, and `Error::Back` on ← when asked with `.back()`.

## toggle

`tinsel::prompt::toggle` · fn

```rust
pub fn toggle(question: &str, default: bool) -> Result<bool>
```

Yes or no as a switch with a word either side, `○ off  ● on`, flipped with ←→ or Space:
quicker to read than y/N among other settings. Enter takes it as it stands. `Toggle`
has more options.

```rust
let notify = tinsel::prompt::toggle("Notifications", true)?;
```

**Errors**

As `confirm`'s, which this answers the same as: a piped line can be either side's word
as well as yes or no.

## Toggle

`tinsel::prompt::Toggle` · struct

```rust
pub struct Toggle
```

A switch with options: its two words, and going back. `toggle` is the shortcut. Starts
off unless given a `default`.

```rust
use tinsel::prompt::Toggle;

let public = Toggle::new("Visibility").words("private", "public").ask()?;
```

**Methods**

```rust
pub fn new(question: impl Into<String>) -> Self
```

A switch, off to start with.

```rust
pub fn default(mut self, on: bool) -> Self
```

Which side it starts on: `true` for the right, "on".

```rust
pub fn words(mut self, off: impl Into<String>, on: impl Into<String>) -> Self
```

The words either side, "off" and "on" unless this says otherwise.

```rust
pub fn back(mut self) -> Self
```

Let ← on the left side go back to the question before, as `Error::Back`.

```rust
pub fn ask(self) -> Result<bool>
```

Ask the question. Without a terminal, reads a line from stdin: either side's word,
yes or no, or nothing for the default.

**Errors**

As `toggle`'s, and `Error::Back` on ← when asked with `.back()`.

