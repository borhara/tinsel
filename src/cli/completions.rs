//! Tab completion scripts for bash, zsh and fish, written from a [`Cli`]'s description.

use std::fmt::Write;
use std::str::FromStr;

use super::{Arg, Cli, Flag};

/// A shell to write tab completions for, with [`Cli::completions`]. Parses from its name,
/// `"bash"`, `"zsh"` or `"fish"`, as a program's `completions <SHELL>` command would take it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Shell {
    /// bash, through `complete -F`.
    Bash,
    /// zsh, through `_arguments`.
    Zsh,
    /// fish, through `complete -c`.
    Fish,
}

impl Shell {
    /// Every shell tinsel writes completions for.
    pub const ALL: [Shell; 3] = [Shell::Bash, Shell::Zsh, Shell::Fish];

    /// The shell's name, as it parses.
    pub fn name(self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
        }
    }

    /// The shell the user logs in with, from `SHELL`, if it's one of these.
    pub fn from_env() -> Option<Shell> {
        let path = std::env::var("SHELL").ok()?;
        path.rsplit('/').next()?.parse().ok()
    }
}

impl FromStr for Shell {
    type Err = String;

    fn from_str(s: &str) -> Result<Shell, String> {
        Shell::ALL
            .into_iter()
            .find(|shell| shell.name().eq_ignore_ascii_case(s))
            .ok_or_else(|| format!("{s:?} isn't a shell tinsel completes for: bash, zsh or fish"))
    }
}

impl std::fmt::Display for Shell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// What a value or argument is completed with, going by its name: `<FILE>` and `<PATH>` take
/// files, `<DIR>` folders, and anything else is left to whoever types it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Files,
    Dirs,
    Nothing,
}

fn kind(name: &str) -> Kind {
    let name = name.to_ascii_lowercase();
    if name == "dir" || name.ends_with("dir") || name.contains("folder") || name.contains("directory") {
        Kind::Dirs
    } else if name.contains("file") || name.contains("path") {
        Kind::Files
    } else {
        Kind::Nothing
    }
}

/// What the arguments of `cli` are completed with: files if any of them takes files, and so on.
fn args_kind(args: &[Arg]) -> Kind {
    let kinds: Vec<Kind> = args.iter().map(|a| kind(&a.name)).collect();
    if kinds.contains(&Kind::Files) {
        Kind::Files
    } else if kinds.contains(&Kind::Dirs) {
        Kind::Dirs
    } else {
        Kind::Nothing
    }
}

impl Cli {
    /// A script that teaches `shell` to complete this program's flags, subcommands and
    /// arguments with Tab. Values and arguments named like `<FILE>`, `<PATH>` or `<DIR>`
    /// complete paths. Print it from a command of your own and point people at it:
    ///
    /// ```
    /// use tinsel::{Cli, Shell};
    ///
    /// let cli = Cli::new("deploy", "ship an app")
    ///     .flag("-c, --config <FILE>", "settings to use")
    ///     .command(Cli::new("logs", "recent logs"))
    ///     .command(Cli::new("completions", "tab completion for your shell").arg("<SHELL>", "bash, zsh or fish"));
    ///
    /// let args = cli.try_parse_from(["completions", "fish"])?;
    /// if let Some(("completions", sub)) = args.command() {
    ///     let shell: Shell = sub.arg("shell").unwrap_or_default().parse().unwrap();
    ///     let script = cli.completions(shell);
    ///     assert!(script.contains("complete -c deploy -n __fish_use_subcommand -a logs"));
    /// }
    /// # Ok::<(), tinsel::CliError>(())
    /// ```
    ///
    /// ```text
    /// deploy completions bash > ~/.local/share/bash-completion/completions/deploy
    /// deploy completions zsh > "${fpath[1]}/_deploy"
    /// deploy completions fish > ~/.config/fish/completions/deploy.fish
    /// ```
    pub fn completions(&self, shell: Shell) -> String {
        match shell {
            Shell::Bash => self.bash(),
            Shell::Zsh => self.zsh(),
            Shell::Fish => self.fish(),
        }
    }

    /// The flags as typed, with the built-in ones: `-q --quiet -h --help`.
    fn flag_words(&self) -> Vec<String> {
        let mut words = Vec::new();
        for flag in &self.flags {
            words.extend(flag.short.map(|c| format!("-{c}")));
            words.extend(flag.long.as_ref().map(|l| format!("--{l}")));
        }
        for (short, long) in self.builtins() {
            words.extend(short.map(str::to_string));
            words.push(long.into());
        }
        words
    }

    /// `-h, --help` and `-V, --version` where they apply, without a short name another flag
    /// has taken.
    fn builtins(&self) -> Vec<(Option<&'static str>, &'static str)> {
        let mut out = vec![(self.find("-h").is_none().then_some("-h"), "--help")];
        if self.version.is_some() {
            out.push((self.find("-V").is_none().then_some("-V"), "--version"));
        }
        out
    }

    fn bash(&self) -> String {
        let func = format!("_{}", ident(&self.name));
        let mut s = String::new();
        let _ = writeln!(s, "# bash completion for {}, written by tinsel", self.name);
        let _ = writeln!(s, "{func}() {{");
        s += "    local cur=${COMP_WORDS[COMP_CWORD]} prev=${COMP_WORDS[COMP_CWORD-1]} cmd= i\n";
        if !self.commands.is_empty() {
            let names: Vec<&str> = self.commands.iter().map(|c| c.name.as_str()).collect();
            s += "    for ((i = 1; i < COMP_CWORD; i++)); do\n";
            let _ = writeln!(
                s,
                "        case ${{COMP_WORDS[i]}} in\n            {}) cmd=${{COMP_WORDS[i]}}; break ;;\n        esac",
                names.join("|")
            );
            s += "    done\n";
        }
        // the program's options take values in its subcommands too
        bash_values(&mut s, &self.flags, "    ");
        s += "    local flags words= files=\n    case $cmd in\n";
        for command in &self.commands {
            let _ = writeln!(s, "        {})", command.name);
            bash_values(&mut s, &command.flags, "            ");
            let mut flags = command.flag_words();
            flags.extend(self.flags.iter().flat_map(|f| {
                f.short
                    .map(|c| format!("-{c}"))
                    .into_iter()
                    .chain(f.long.as_ref().map(|l| format!("--{l}")))
            }));
            let _ = writeln!(s, "            flags={}", quote_sh(&flags.join(" ")));
            bash_files(&mut s, args_kind(&command.args), "            ");
            s += "            ;;\n";
        }
        s += "        *)\n";
        let _ = writeln!(s, "            flags={}", quote_sh(&self.flag_words().join(" ")));
        if !self.commands.is_empty() {
            let names: Vec<&str> = self.commands.iter().map(|c| c.name.as_str()).collect();
            let _ = writeln!(s, "            words={}", quote_sh(&names.join(" ")));
        }
        bash_files(&mut s, args_kind(&self.args), "            ");
        s += "            ;;\n    esac\n";
        s += "    if [[ $cur == -* ]]; then\n        COMPREPLY=($(compgen -W \"$flags\" -- \"$cur\"))\n    else\n";
        s += "        COMPREPLY=($(compgen -W \"$words\" -- \"$cur\"))\n";
        s += "        [[ $files ]] && COMPREPLY+=($(compgen $files -- \"$cur\"))\n    fi\n}\n";
        let _ = writeln!(s, "complete -o filenames -F {func} {}", self.name);
        s
    }

    fn zsh(&self) -> String {
        let func = format!("_{}", ident(&self.name));
        let mut s = String::new();
        let _ = writeln!(
            s,
            "#compdef {}\n\n# zsh completion for {0}, written by tinsel",
            self.name
        );
        let _ = writeln!(s, "{func}() {{\n    local line state");
        s += "    _arguments -C \\\n";
        for spec in self.zsh_flags() {
            let _ = writeln!(s, "        {spec} \\");
        }
        if self.commands.is_empty() {
            for spec in zsh_args(&self.args) {
                let _ = writeln!(s, "        {spec} \\");
            }
            s.truncate(s.len() - 3);
            s += "\n}\n";
        } else {
            s += "        '1: :->command' \\\n        '*:: :->args'\n";
            s += "    case $state in\n        command)\n            _values command \\\n";
            for command in &self.commands {
                let _ = writeln!(
                    s,
                    "                {} \\",
                    quote_sh(&format!("{}[{}]", command.name, bracketed(&command.about)))
                );
            }
            s.truncate(s.len() - 3);
            s += "\n            ;;\n        args)\n            case $line[1] in\n";
            for command in &self.commands {
                // the program's flags work after a subcommand too
                let specs: Vec<String> = command
                    .zsh_flags()
                    .into_iter()
                    .chain(self.flags.iter().map(zsh_flag))
                    .chain(zsh_args(&command.args))
                    .collect();
                let _ = writeln!(
                    s,
                    "                {})\n                    _arguments \\",
                    command.name
                );
                for spec in &specs {
                    let _ = writeln!(s, "                        {spec} \\");
                }
                s.truncate(s.len() - 3);
                s += "\n                    ;;\n";
            }
            s += "            esac\n            ;;\n    esac\n}\n";
        }
        let _ = writeln!(
            s,
            "\nif [ \"$funcstack[1]\" = \"{func}\" ]; then\n    {func} \"$@\"\nelse\n    compdef {func} {}\nfi",
            self.name
        );
        s
    }

    /// Each flag as `_arguments` takes it: `'(-q --quiet)'{-q,--quiet}'[only print problems]'`.
    fn zsh_flags(&self) -> Vec<String> {
        let mut specs: Vec<String> = self.flags.iter().map(zsh_flag).collect();
        for (short, long) in self.builtins() {
            let about = if long == "--help" {
                "show this help"
            } else {
                "show the version"
            };
            specs.push(zsh_flag(&Flag {
                spec: String::new(),
                about: about.into(),
                short: short.and_then(|s| s.chars().nth(1)),
                long: Some(long[2..].into()),
                value: None,
            }));
        }
        specs
    }

    fn fish(&self) -> String {
        let name = &self.name;
        let mut s = format!("# fish completion for {name}, written by tinsel\n");
        let top = if self.commands.is_empty() {
            String::new()
        } else {
            " -n __fish_use_subcommand".into()
        };
        if args_kind(&self.args) == Kind::Nothing {
            let _ = writeln!(s, "complete -c {name}{top} -f");
        }
        // the program's flags work after a subcommand too, so they're offered everywhere
        for flag in &self.flags {
            let _ = writeln!(s, "complete -c {name}{}", fish_flag(flag));
        }
        for (short, long) in self.builtins() {
            let short = short.map_or(String::new(), |s| format!(" -s {}", &s[1..]));
            let about = if long == "--help" {
                "show this help"
            } else {
                "show the version"
            };
            let _ = writeln!(
                s,
                "complete -c {name}{top}{short} -l {} -d {}",
                &long[2..],
                quote_sh(about)
            );
        }
        for command in &self.commands {
            let _ = writeln!(
                s,
                "complete -c {name}{top} -a {} -d {}",
                command.name,
                quote_sh(&command.about)
            );
        }
        for command in &self.commands {
            let when = format!(" -n '__fish_seen_subcommand_from {}'", command.name);
            match args_kind(&command.args) {
                Kind::Files => {
                    let _ = writeln!(s, "complete -c {name}{when} -F");
                }
                Kind::Dirs => {
                    let _ = writeln!(s, "complete -c {name}{when} -f -a '(__fish_complete_directories)'");
                }
                Kind::Nothing => {
                    let _ = writeln!(s, "complete -c {name}{when} -f");
                }
            }
            for flag in &command.flags {
                let _ = writeln!(s, "complete -c {name}{when}{}", fish_flag(flag));
            }
            let short = if command.find("-h").is_none() { " -s h" } else { "" };
            let _ = writeln!(s, "complete -c {name}{when}{short} -l help -d 'show this help'");
        }
        s
    }
}

/// `case $prev in` for the options in `flags` that take a value: nothing offered after one,
/// or paths where the value's name asks for them.
fn bash_values(s: &mut String, flags: &[Flag], indent: &str) {
    let options: Vec<(String, Kind)> = flags
        .iter()
        .filter_map(|f| {
            let value = f.value.as_ref()?;
            let names: Vec<String> = f
                .short
                .map(|c| format!("-{c}"))
                .into_iter()
                .chain(f.long.as_ref().map(|l| format!("--{l}")))
                .collect();
            Some((names.join("|"), kind(value)))
        })
        .collect();
    if options.is_empty() {
        return;
    }
    let _ = writeln!(s, "{indent}case $prev in");
    for (names, kind) in options {
        let reply = match kind {
            Kind::Files => "COMPREPLY=($(compgen -f -- \"$cur\")); ",
            Kind::Dirs => "COMPREPLY=($(compgen -d -- \"$cur\")); ",
            Kind::Nothing => "",
        };
        let _ = writeln!(s, "{indent}    {names}) {reply}return ;;");
    }
    let _ = writeln!(s, "{indent}esac");
}

fn bash_files(s: &mut String, kind: Kind, indent: &str) {
    match kind {
        Kind::Files => {
            let _ = writeln!(s, "{indent}files=-f");
        }
        Kind::Dirs => {
            let _ = writeln!(s, "{indent}files=-d");
        }
        Kind::Nothing => {}
    }
}

fn zsh_flag(flag: &Flag) -> String {
    let about = format!("[{}]", bracketed(&flag.about));
    let value = match &flag.value {
        Some(v) => {
            let action = match kind(v) {
                Kind::Files => "_files",
                Kind::Dirs => "_files -/",
                Kind::Nothing => "",
            };
            format!(":{}:{action}", v.replace(':', " "))
        }
        None => String::new(),
    };
    let tail = quote_sh(&format!("{about}{value}"));
    match (flag.short, &flag.long) {
        (Some(c), Some(l)) => format!("'(-{c} --{l})'{{-{c},--{l}}}{tail}"),
        (Some(c), None) => quote_sh(&format!("-{c}{about}{value}")),
        (None, Some(l)) => quote_sh(&format!("--{l}{about}{value}")),
        (None, None) => String::new(),
    }
}

/// Positional arguments as `_arguments` takes them: `'1:app:'`, `'2::tag:'`, `'*:files:_files'`.
fn zsh_args(args: &[Arg]) -> Vec<String> {
    args.iter()
        .enumerate()
        .map(|(i, arg)| {
            let action = match kind(&arg.name) {
                Kind::Files => "_files",
                Kind::Dirs => "_files -/",
                Kind::Nothing => "",
            };
            let at = if arg.many { "*".to_string() } else { (i + 1).to_string() };
            let optional = if arg.required || arg.many { "" } else { ":" };
            quote_sh(&format!("{at}:{optional}{}:{action}", arg.name.replace(':', " ")))
        })
        .collect()
}

fn fish_flag(flag: &Flag) -> String {
    let mut s = String::new();
    if let Some(c) = flag.short {
        let _ = write!(s, " -s {c}");
    }
    if let Some(l) = &flag.long {
        let _ = write!(s, " -l {l}");
    }
    match flag.value.as_deref().map(kind) {
        Some(Kind::Files) => s += " -r -F",
        Some(Kind::Dirs) => s += " -r -f -a '(__fish_complete_directories)'",
        Some(Kind::Nothing) => s += " -r -f",
        None => {}
    }
    let _ = write!(s, " -d {}", quote_sh(&flag.about));
    s
}

/// A name a shell function can have.
fn ident(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// `text` in single quotes, inside which bash, zsh and fish all read `'\''` as a quote.
fn quote_sh(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// A description to go between `[` and `]` in zsh, where brackets would end it early.
fn bracketed(about: &str) -> String {
    about.replace('[', "\\[").replace(']', "\\]")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli() -> Cli {
        Cli::new("deploy", "ship an app")
            .version("1.0")
            .flag("-q, --quiet", "only print problems")
            .flag("-c, --config <FILE>", "settings [toml]")
            .command(
                Cli::new("ship", "what's shipped")
                    .flag("-r, --region <NAME>", "where")
                    .arg("<APP>", "what to ship"),
            )
            .command(Cli::new("open", "a folder").arg("<DIR>", "which"))
    }

    #[test]
    fn shells_go_by_their_names() {
        assert_eq!("zsh".parse(), Ok(Shell::Zsh));
        assert_eq!("Fish".parse(), Ok(Shell::Fish));
        assert!("tcsh".parse::<Shell>().unwrap_err().contains("bash, zsh or fish"));
        assert_eq!(Shell::Bash.to_string(), "bash");
    }

    #[test]
    fn bash_offers_flags_commands_and_paths() {
        let script = cli().completions(Shell::Bash);
        assert!(script.contains("ship|open) cmd=${COMP_WORDS[i]}; break ;;"), "{script}");
        assert!(script.contains("-c|--config) COMPREPLY=($(compgen -f -- \"$cur\")); return ;;"));
        assert!(script.contains("-r|--region) return ;;"));
        assert!(script.contains("flags='-q --quiet -c --config -h --help -V --version'"));
        assert!(script.contains("words='ship open'"));
        assert!(script.contains("files=-d"));
        assert!(script.ends_with("complete -o filenames -F _deploy deploy\n"));
    }

    #[test]
    fn zsh_describes_each_flag_and_command() {
        let script = cli().completions(Shell::Zsh);
        assert!(script.starts_with("#compdef deploy\n"));
        assert!(
            script.contains("'(-c --config)'{-c,--config}'[settings \\[toml\\]]:FILE:_files'"),
            "{script}"
        );
        assert!(script.contains("'ship[what'\\''s shipped]'"));
        assert!(script.contains("'1:dir:_files -/'"));
        // the program's flags are offered in a subcommand too
        let ship = &script[script.find("ship)").unwrap()..script.find("open)").unwrap()];
        assert!(ship.contains("{-q,--quiet}"), "{ship}");
    }

    #[test]
    fn fish_ties_flags_to_their_commands() {
        let script = cli().completions(Shell::Fish);
        assert!(
            script.contains("complete -c deploy -s c -l config -r -F -d 'settings [toml]'\n"),
            "{script}"
        );
        assert!(
            script
                .contains("complete -c deploy -n '__fish_seen_subcommand_from ship' -s r -l region -r -f -d 'where'\n")
        );
        assert!(script.contains("complete -c deploy -n __fish_use_subcommand -a ship -d 'what'\\''s shipped'\n"));
    }

    #[test]
    fn a_program_without_commands_completes_its_arguments() {
        let cli = Cli::new("view", "show files")
            .flag("-h, --hidden", "dotfiles too")
            .arg("<FILES>...", "what to show");
        let fish = cli.completions(Shell::Fish);
        // file completion stays on, and -h is taken, so help is only --help
        assert!(!fish.contains(" -f\n"), "{fish}");
        assert!(fish.contains("complete -c view -l help -d 'show this help'"));
        assert!(cli.completions(Shell::Zsh).contains("'*:files:_files'"));
        assert!(cli.completions(Shell::Bash).contains("files=-f"));
    }
}
