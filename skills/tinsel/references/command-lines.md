<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# Command lines

On this page: `Args`, `Cli`, `CliError`, `CliErrorKind`, `Shell`.

## Args

`tinsel::Args` · struct

```rust
pub struct Args
```

The arguments a program was given, from `Cli::parse`. Flags, options and arguments are
looked up by name: a flag or option by its long or short name (`quiet`, `--quiet` or
`q`), an argument by the name in its spec (`app` for `<APP>`).

Asking for a name the `Cli` doesn't describe panics, so a typo shows up the first time
the code runs rather than as a flag that never seems to be set.

**Methods**

```rust
pub fn flag(&self, name: &str) -> bool
```

Whether a flag was given.

```rust
pub fn count(&self, name: &str) -> usize
```

How many times a flag was given, for `-v`, `-vv`, `-vvv`.

```rust
pub fn value(&self, name: &str) -> Option<&str>
```

An option's value, the last one given if it was given more than once.

```rust
pub fn values(&self, name: &str) -> Vec<&str>
```

Every value given for an option, in order, for options that can be given again.

```rust
pub fn value_as<T: FromStr>(&self, name: &str) -> Option<T>
```

An option's value as a number, a path or anything else that parses from text. A
value that doesn't parse is drawn as a `Report` on stderr, and the program exits
with status 2, as for any other mistake on the command line.

```rust
let cli = tinsel::Cli::new("serve", "serve files").flag("-p, --port <PORT>", "where to listen");
let args = cli.try_parse_from(["--port", "8080"])?;
assert_eq!(args.value_as::<u16>("port"), Some(8080));
```

```rust
pub fn try_value_as<T: FromStr>(&self, name: &str) -> Result<Option<T>, CliError>
```

An option's value parsed as `value_as` does, with a value that
doesn't parse as an error rather than an exit.

**Errors**

A `CliError` of kind `CliErrorKind::BadValue` when the value doesn't parse.

```rust
pub fn arg(&self, name: &str) -> Option<&str>
```

A positional argument, by the name in its spec: `app` for `<APP>`. For one that
takes the rest (`<FILES>...`), the first of them.

```rust
pub fn args(&self, name: &str) -> Vec<&str>
```

Every word a positional argument took: all of them for `<FILES>...`, one or none
for the others.

```rust
pub fn command(&self) -> Option<(&str, &Args)>
```

The subcommand that was given, by name, with its own arguments.

## Cli

`tinsel::Cli` · struct

```rust
pub struct Cli
```

A program's command line: its flags, options, arguments and subcommands, described once.
`parse` reads the arguments the program was started with, and the same
description draws `--help` as a `Help`.

Flags are written as they'd appear in help: `-q, --quiet` is a flag, and anything with a
value after it, `-r, --region <NAME>`, is an option that takes one. Arguments are `<APP>`
when they're needed, `[TAG]` when they're not, and `<FILES>...` for any number of them
(only the last can be). `-h, --help` comes free, and so does `-V, --version` once there's
a `version`.

```rust
use tinsel::Cli;

let cli = Cli::new("deploy", "ship an app to the cloud")
    .flag("-r, --region <NAME>", "where to deploy")
    .flag("-q, --quiet", "only print problems")
    .arg("<APP>", "what to ship");

let args = cli.try_parse_from(["my-app", "--region", "us-east-1"])?;
assert_eq!(args.arg("app"), Some("my-app"));
assert_eq!(args.value("region"), Some("us-east-1"));
assert!(!args.flag("quiet"));
```

A mistake is drawn as a `Report`, with the flag or command that was probably meant:

```text
  ✕  there's no --regon flag
  →  did you mean --region?
```

This covers what most programs need and stops there: there are no rules between flags,
no defaults from the environment, and subcommands go one level deep. A flag the
subcommand doesn't have but the program does is the program's, so `deploy status -q` works.

**Methods**

```rust
pub fn completions(&self, shell: Shell) -> String
```

A script that teaches `shell` to complete this program's flags, subcommands and
arguments with Tab. Values and arguments named like `<FILE>`, `<PATH>` or `<DIR>`
complete paths. Print it from a command of your own and point people at it:

```rust
use tinsel::{Cli, Shell};

let cli = Cli::new("deploy", "ship an app")
    .flag("-c, --config <FILE>", "settings to use")
    .command(Cli::new("logs", "recent logs"))
    .command(Cli::new("completions", "tab completion for your shell").arg("<SHELL>", "bash, zsh or fish"));

let args = cli.try_parse_from(["completions", "fish"])?;
if let Some(("completions", sub)) = args.command() {
    let shell: Shell = sub.arg("shell").unwrap_or_default().parse().unwrap();
    let script = cli.completions(shell);
    assert!(script.contains("complete -c deploy -n __fish_use_subcommand -a logs"));
}
```

```text
deploy completions bash > ~/.local/share/bash-completion/completions/deploy
deploy completions zsh > "${fpath[1]}/_deploy"
deploy completions fish > ~/.config/fish/completions/deploy.fish
```

```rust
pub fn new(name: impl Into<String>, about: impl Into<String>) -> Self
```

A program called `name`, which does `about`. Also how a subcommand starts, for
`command`.

```rust
pub fn version(mut self, version: impl Into<String>) -> Self
```

The version, shown in help and printed by `-V` or `--version`.

```rust
pub fn flag(mut self, spec: impl AsRef<str>, about: impl AsRef<str>) -> Self
```

A flag, `-q, --quiet`, or an option that takes a value, `--region <NAME>`. Either
name can be left out.

```rust
pub fn arg(mut self, spec: impl AsRef<str>, about: impl AsRef<str>) -> Self
```

A positional argument: `<APP>` is needed, `[TAG]` isn't, and `<FILES>...` takes the
rest. They're filled in the order they're added.

```rust
pub fn command(mut self, command: Cli) -> Self
```

A subcommand, described the same way.

```rust
use tinsel::Cli;

let cli = Cli::new("deploy", "ship an app")
    .flag("-q, --quiet", "only print problems")
    .command(Cli::new("logs", "recent logs").flag("--since <TIME>", "how far back"));

let args = cli.try_parse_from(["logs", "--since", "5m", "-q"])?;
let (name, logs) = args.command().unwrap();
assert_eq!((name, logs.value("since")), ("logs", Some("5m")));
assert!(args.flag("quiet"));
```

```rust
pub fn example(mut self, command: impl Into<String>, about: impl Into<String>) -> Self
```

An example command line for the help, and what it does.

```rust
pub fn footer(mut self, text: impl Into<String>) -> Self
```

A closing line for the help: where the docs are, how to report bugs.

```rust
pub fn help(&self) -> Help
```

The help this describes, with a usage line worked out from it.

```rust
pub fn parse(&self) -> Args
```

Read the arguments the program was started with. On `--help` or `--version` that's
printed and the program exits; on a mistake a `Report` says what's wrong on stderr
and the program exits with status 2.

```rust
pub fn try_parse_from<I, S>(&self, args: I) -> Result<Args, CliError>
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
```

Read these arguments (without the program's name), saying what went wrong instead of
exiting. `--help` and `--version` come back as errors too, for `CliError::exit` to
print.

**Errors**

A `CliError` for a flag, command or argument that isn't known, an option without
its value, a needed argument left out, an argument that isn't valid UTF-8, or `--help`
and `--version`.

## CliError

`tinsel::CliError` · struct

```rust
pub struct CliError
```

Why the arguments couldn't be read, or that someone asked for `--help` or `--version`.
`exit` prints whichever it is and exits the way programs do.

**Methods**

```rust
pub fn kind(&self) -> &CliErrorKind
```

What happened.

```rust
pub fn as_report(&self) -> Option<&Report>
```

The mistake as a `Report`, for printing it your own way. `None` for `--help` and
`--version`, which aren't mistakes.

```rust
pub fn exit(&self) -> !
```

Print what this is and exit: the help (with its entrance on a terminal) or the
version on stdout with status 0, or a mistake on stderr with status 2.

## CliErrorKind

`tinsel::CliErrorKind` · enum

```rust
pub enum CliErrorKind
```

What `Cli::try_parse_from` ran into.

**Variants**

```rust
Help,
```

`-h` or `--help` was given: the help is what to print.

```rust
Version(String),
```

`-V` or `--version` was given, with the line to print.

```rust
UnknownFlag(String),
```

A flag no one described, as typed.

```rust
UnknownCommand(String),
```

A subcommand that doesn't exist, as typed.

```rust
MissingValue(String),
```

An option given without its value.

```rust
UnexpectedValue(String),
```

A flag given a value with `=`, though it doesn't take one.

```rust
MissingArg(String),
```

A needed argument that was left out, by name.

```rust
UnexpectedArg(String),
```

A word left over once every argument had one.

```rust
BadValue(String),
```

An option's value that didn't parse as what was asked for.

```rust
NotUtf8(String),
```

An argument that isn't valid UTF-8, as near as it can be shown.

## Shell

`tinsel::Shell` · enum

```rust
pub enum Shell
```

A shell to write tab completions for, with `Cli::completions`. Parses from its name,
`"bash"`, `"zsh"` or `"fish"`, as a program's `completions <SHELL>` command would take it.

**Variants**

```rust
Bash,
```

bash, through `complete -F`.

```rust
Zsh,
```

zsh, through `_arguments`.

```rust
Fish,
```

fish, through `complete -c`.

**Methods**

```rust
pub const ALL: [Shell; 3] = [Shell::Bash, Shell::Zsh, Shell::Fish]
```

Every shell tinsel writes completions for.

```rust
pub fn name(self) -> &'static str
```

The shell's name, as it parses.

```rust
pub fn from_env() -> Option<Shell>
```

The shell the user logs in with, from `SHELL`, if it's one of these.

