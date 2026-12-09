//! The agent skill in skills/tinsel, kept true to the code.
//!
//! Its examples are copied here between `// skill` and `// skill end`, as tests/readme.rs does
//! the README's, so they have to compile, and `copies_match_the_skill` checks the copies are
//! still the skill's own. Its API reference is src/bin/tinsel/reference.md cut into a file per
//! page: `references_match_the_api_reference` checks they still are, and writes them again
//! with `TINSEL_WRITE_SKILL=1 cargo test --test skill`.

// the examples bind values they don't go on to use, and keep the skill's way of writing things
#![allow(unused, clippy::redundant_closure)]

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use tinsel::{Block, Live, Step};

type Result = std::result::Result<(), Box<dyn Error>>;

const SKILL: &str = include_str!("../skills/tinsel/SKILL.md");
const REFERENCE: &str = include_str!("../src/bin/tinsel/reference.md");
const REFERENCES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/skills/tinsel/references");

fn load_config() -> std::io::Result<String> {
    Ok(String::new())
}

#[rustfmt::skip]
fn spinner() -> Result {
    fn count_files() -> usize {
        3
    }
    // skill
    let files = tinsel::spin("Counting files", || count_files());
    tinsel::success(&format!("found {files} files"));
    tinsel::hint("run with --verbose to list them");

    let config = tinsel::try_spin("Loading config", || load_config())?;   // an Err ends on a ✕ line
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn step_list() -> Result {
    fn health_check() -> std::io::Result<()> {
        Ok(())
    }
    // skill
    use tinsel::prelude::*;

    let live = Live::new("deploy", "my-app → production");   // what's being done, and to what
    let build = live.step("Build");
    let upload = live.step("Upload");
    let release = live.step("Release");

    build.start();
    build.detail("compiling main.rs");          // a dim line under the step
    build.done();

    upload.start();
    upload.progress(0.5, "6 / 12 MB");          // from 0 to 1, with text beside the percentage
    upload.done();

    release.start();
    if let Err(e) = health_check() {
        release.fail(e.to_string());
        live.finish_with_card(Card::failure("release failed").kv("logs", "my-app logs --since 5m"));
        std::process::exit(1);
    }
    release.done();

    let took = format!("in {:.1}s", live.elapsed().as_secs_f32());
    live.finish_with_card(Card::success("deployed").aside(&took).kv("url", "https://my-app.example.com"));
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn parallel_steps() -> Result {
    fn compile(_: &Step) {}
    let live = Live::new("release", "v2.1.0");
    // skill
    let build = live.step("Build");
    let targets: Vec<Step> = ["linux-x64", "macos-arm64"].into_iter().map(|t| build.step(t)).collect();
    build.start();
    std::thread::scope(|s| {
        for t in &targets {
            s.spawn(move || { t.start(); compile(t); t.done(); });
        }
    });
    build.done();
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn commands() -> Result {
    fn download(_: &str) -> std::io::Result<()> {
        Ok(())
    }
    let live = Live::new("deploy", "my-app");
    let url = "https://example.com";
    // skill
    use std::process::Command;
    use std::time::Duration;

    let output: String = live.step("Compile").run(Command::new("cargo").args(["build", "--release"]))?;
    live.step("Push image")
        .command(Command::new("docker").args(["push", "my-app:latest"]))
        .timeout(Duration::from_secs(120))
        .retries(2)                    // succeeding after a retry ends on a warning
        .run()?;                       // Result<String, tinsel::RunError>
    live.step("Load config").try_run(load_config)?;   // done on Ok, failed on Err
    live.step("Fetch").retry(3, || download(url))?;
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn progress() -> Result {
    fn index(_: &str) {}
    struct State;
    fn status_table(_: &State) -> Block {
        Block::new()
    }
    let files = ["a.rs"];
    let total_bytes = 34_200_000;
    let chunk = [0u8; 1024];
    let state = Arc::new(Mutex::new(State));
    // skill
    use tinsel::ProgressIterator;

    for file in files.iter().progress("Indexing") {
        index(file);
    }

    let bar = tinsel::Progress::new("Downloading", total_bytes).bytes();
    bar.inc(chunk.len() as u64);
    bar.finish();                     // dropping it finishes it too

    let region = tinsel::Region::new(move || status_table(&state.lock().unwrap())).keep();
    region.log("api is up");          // printed above, and stays
    region.finish();                  // cleared away unless it's kept
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn messages() -> Result {
    let err = std::io::Error::other("app.toml not found");
    let config = "host = \"0.0.0.0\"\nworkers = 4\nport = \"eighty\"\n".to_string();
    // skill
    tinsel::success("deployed to production");     // ●
    tinsel::info("3 files changed");               // ›
    tinsel::warn("the cache is nearly full");      // ▲
    tinsel::error("couldn't reach the registry");  // ✕, on stderr
    tinsel::hint("pass --offline to skip it");     // →
    let line: String = tinsel::Tone::Success.line("ready");   // the line, not printed

    tinsel::Report::from_error("couldn't start", &err)   // with err's whole source() chain
        .hint("create app.toml, or pass --config <path>")
        .eprint();

    tinsel::Report::new("couldn't read app.toml")
        .cause("port must be a number")
        .code(tinsel::Code::around(&config, 3, 1).path("app.toml").caret(8, 8, "not a number"))
        .eprint();
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn data() -> Result {
    // skill
    use tinsel::{Border, Table, badge, palette};

    Table::new(["service", "status", "p95"])
        .row(["api".to_string(), badge(palette::SAGE, "healthy"), "84ms".into()])
        .row(["auth".to_string(), badge(palette::AMBER, "slow"), "1.2s".into()])
        .sort_by_desc(2)               // by value, units and all: 1.2s before 84ms
        .border(Border::Rounded)
        .print();

    tinsel::pairs(&[("version", "v2.14.0"), ("region", "eu-west-2")]).print();
    tinsel::Tree::new("my-app")
        .child(tinsel::Tree::new("api").leaf("eu-west-2a").leaf("eu-west-2b"))
        .print();
    println!("  latency  {}", tinsel::sparkline(&[84.0, 90.0, 340.0, 95.0]));
    println!("{}", tinsel::meter("disk   ", 88.0, 100.0, 24));
    tinsel::Card::success("deployed").aside("in 10.0s").kv("url", "https://my-app.example.com").print();
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn questions() -> Result {
    fn deploy(_: usize) {}
    // skill
    use tinsel::prompt;

    match prompt::select("Deploy to", &["staging", "production"]) {
        Ok(i) => deploy(i),                                        // the option's number
        Err(prompt::Error::Cancelled) => std::process::exit(130),   // Ctrl-C or Esc
        Err(e) => tinsel::Report::from_error("couldn't ask", &e).eprint(),
    }

    let name = prompt::input("Project name", Some("my-app"))?;
    let go = prompt::confirm("Create it?", true)?;
    let token = prompt::password("Token")?;
    let replicas: u32 = prompt::number("Replicas", Some(3))?;
    let picked: Vec<usize> = prompt::multiselect("Include", &["tests", "ci", "docs"], &[0, 1])?;
    let day = prompt::date("Go live on", None)?;                     // a calendar
    let notes = prompt::editor("Release notes", "## What's new\n")?;  // opens $EDITOR
    prompt::confirm_typing("Delete my-app?", "my-app")?;              // type it to go on

    let port = prompt::Input::new("Port")
        .placeholder("8080")
        .validate(|s| s.parse::<u16>().map(|_| ()).map_err(|_| "a port is 1-65535".into()))
        .ask()?;
    let service = prompt::Select::new("Service")
        .heading("Frontend").option("web").disabled("docs", "deploys paused")
        .heading("Backend").options(["api", "worker"])
        .ask()?;                                                      // headings take no number
    let version = prompt::Dropdown::new("Roll back to")
        .option("v1.2.0").note("3 days ago").badge("latest")
        .option("v1.1.0")
        .allow_custom()
        .ask()?;                                                      // the text, not a number
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn form() -> Result {
    fn ship(_: &str, _: usize, _: &[usize], _: bool) {}
    // skill
    use tinsel::prompt::{Confirm, Form, Input, MultiSelect, Select};

    let answers = Form::new()
        .question("name", Input::new("Project name").default("my-app"))
        .question("target", Select::new("Deploy to").options(["staging", "production"]))
        .question("services", MultiSelect::new("Services").options(["api", "web"]).selected(&[0]))
        .question("tag", Confirm::new("Tag the release?").default(true))
        .ask()?;
    ship(answers.text("name"), answers.choice("target"), answers.choices("services"), answers.yes("tag"));
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn command_line() -> Result {
    fn show_status() {}
    fn deploy_app(_: &str, _: &str) {}
    // skill
    let cli = tinsel::Cli::new("deploy", "ship an app to the cloud")
        .version(env!("CARGO_PKG_VERSION"))
        .flag("-q, --quiet", "only print problems")         // written as the help shows it
        .flag("-r, --region <NAME>", "where to deploy")     // <NAME>: it takes a value
        .arg("<APP>", "what to ship")                       // [TAG] isn't needed; <FILES>... takes the rest
        .command(tinsel::Cli::new("status", "what's running where"))
        .command(tinsel::Cli::new("completions", "tab completion").arg("<SHELL>", "bash, zsh or fish"))
        .example("deploy my-app --region us-east-1", "ship to the US east region");
    let args = cli.parse();   // --help and --version print and exit; a mistake says what was meant

    let quiet = args.flag("quiet");
    let region = args.value("region").unwrap_or("eu-west-2");
    let replicas: u32 = args.value_as("replicas").unwrap_or(1);
    match args.command() {
        Some(("status", _)) => show_status(),
        Some(("completions", sub)) => {
            let shell: tinsel::Shell = sub.arg("shell").unwrap_or_default().parse()?;
            print!("{}", cli.completions(shell));
        }
        _ => deploy_app(args.arg("app").unwrap_or_default(), region),
    }
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn full_screen() -> Result {
    // skill
    use tinsel::app::{self, App, Event, Flow, Frame, Key, Keymap, List, Panel, Size::*, hints};

    struct Picker {
        items: Vec<&'static str>,
        selected: usize,
    }

    impl App for Picker {
        fn view(&self, frame: &mut Frame) {
            let [main, footer] = frame.area().rows([Fill(1), Fixed(1)]);
            let list = List::new(self.items.clone()).selected(self.selected);
            frame.render(main, Panel::new("pick one").body(list).focused(true));
            frame.render(footer.shrink(1, 0), hints(&[("↑↓", "choose"), ("enter", "done")]));
        }

        fn event(&mut self, event: &Event) -> Flow {
            app::navigate(&mut self.selected, self.items.len(), event, Keymap::Vim);
            match event {
                Event::Key(Key::Enter | Key::Esc | Key::Char('q')) => Flow::Quit,
                _ => Flow::Continue,
            }
        }
    }

    let picker = app::run(Picker { items: vec!["vanilla", "pistachio"], selected: 0 })?;
    // skill end
    Ok(())
}

#[rustfmt::skip]
fn output() -> Result {
    let (json, quiet) = (false, false);
    // skill
    if json {
        tinsel::set_output(tinsel::Output::Json);   // every message, step, error and block as a JSON line
    } else if quiet {
        tinsel::set_output(tinsel::Output::Quiet);  // only what needs attention
    }
    tinsel::set_target(tinsel::Target::Stderr);     // when stdout carries data
    // skill end
    Ok(())
}

mod my_cli {
    pub fn deploy(to: &str) {
        tinsel::success(&format!("deployed to {to}"));
    }
}

#[rustfmt::skip]
// skill
#[test]
fn deploy_says_where_it_went() {
    let printed = tinsel::capture(|| my_cli::deploy("production"));   // without colour, as in a pipe
    assert!(printed.contains("●  deployed to production"));
}

#[test]
fn deploy_shows_the_build_time() {
    tinsel::set_color_mode(tinsel::ColorMode::None);
    let live = tinsel::Live::headless("deploy", "my-app"); // never draws, on a clock you move
    let build = live.step("Build");
    build.start();
    live.advance(std::time::Duration::from_millis(1200));
    build.done();
    assert!(live.snapshot().plain().ends_with("1.2s"));
}
// skill end

/// Each block between the markers in `source`, without the indent its marker has.
fn copies(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<(usize, Vec<&str>)> = None;
    for line in source.lines() {
        match (line.trim(), &mut open) {
            ("// skill", None) => open = Some((line.len() - line.trim_start().len(), Vec::new())),
            ("// skill end", Some((_, lines))) => {
                found.push(lines.join("\n"));
                open = None;
            }
            (_, Some((indent, lines))) => lines.push(line.get(*indent..).unwrap_or("")),
            _ => {}
        }
    }
    found
}

/// Each Rust code block in the skill, which are all fragments for its doc tests to skip.
fn fragments(skill: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<Vec<&str>> = None;
    for line in skill.lines() {
        match (line, &mut open) {
            ("```rust,ignore", None) => open = Some(Vec::new()),
            ("```", Some(lines)) => {
                found.push(lines.join("\n"));
                open = None;
            }
            (_, Some(lines)) => lines.push(line),
            _ => {}
        }
    }
    found
}

#[test]
fn copies_match_the_skill() {
    let skill = fragments(SKILL);
    let here = copies(include_str!("skill.rs"));
    assert!(!skill.is_empty());
    for (i, (theirs, ours)) in skill.iter().zip(&here).enumerate() {
        assert_eq!(
            ours,
            theirs,
            "example {} in the skill has changed: copy it here again",
            i + 1
        );
    }
    assert_eq!(
        here.len(),
        skill.len(),
        "the skill has {} examples, and tests/skill.rs copies {}",
        skill.len(),
        here.len()
    );
}

#[test]
fn skill_has_no_rust_blocks_left_unchecked() {
    let unchecked = SKILL
        .lines()
        .filter(|line| line.starts_with("```rust") && *line != "```rust,ignore")
        .count();
    assert_eq!(
        unchecked, 0,
        "write the skill's Rust blocks as ```rust,ignore and copy them here"
    );
}

/// The reference's pages as (file name, contents), cut at `#` headings outside code blocks as
/// `tinsel docs` cuts them, each with a list of the items on it under its heading.
fn reference_files() -> Vec<(String, String)> {
    let mut pages: Vec<(String, Vec<&str>)> = Vec::new();
    let mut fenced = false;
    for line in REFERENCE.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if !fenced {
            if let Some(title) = line.strip_prefix("# ") {
                pages.push((title.to_string(), Vec::new()));
            }
        }
        if let Some((_, lines)) = pages.last_mut() {
            lines.push(line);
        }
    }
    pages
        .into_iter()
        .map(|(title, lines)| {
            let mut fenced = false;
            let mut items = Vec::new();
            for line in &lines {
                if line.trim_start().starts_with("```") {
                    fenced = !fenced;
                }
                if !fenced {
                    if let Some(item) = line.strip_prefix("## ") {
                        items.push(format!("`{item}`"));
                    }
                }
            }
            let mut text = String::from(
                "<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->\n\n",
            );
            text.push_str(lines[0]);
            text.push_str("\n\nOn this page: ");
            text.push_str(&items.join(", "));
            text.push_str(".\n");
            for line in &lines[1..] {
                text.push_str(line);
                text.push('\n');
            }
            (file_name(&title), text)
        })
        .collect()
}

/// `Live work` → `live-work.md`, `tinsel::style::palette` → `style-palette.md`.
fn file_name(title: &str) -> String {
    let words: Vec<String> = title
        .trim_start_matches("tinsel::")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    format!("{}.md", words.join("-"))
}

#[test]
fn references_match_the_api_reference() {
    let dir = Path::new(REFERENCES);
    let want = reference_files();
    assert!(want.len() > 1, "the API reference has no pages");
    if std::env::var_os("TINSEL_WRITE_SKILL").is_some() {
        if dir.exists() {
            fs::remove_dir_all(dir).unwrap();
        }
        fs::create_dir_all(dir).unwrap();
        for (name, text) in &want {
            fs::write(dir.join(name), text).unwrap();
        }
    }
    let mut have: Vec<String> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    have.sort();
    let mut names: Vec<String> = want.iter().map(|(name, _)| name.clone()).collect();
    names.sort();
    let again = "write them again with TINSEL_WRITE_SKILL=1 cargo test --test skill";
    assert_eq!(
        have, names,
        "the skill's reference files aren't the API reference's pages: {again}"
    );
    for (name, text) in &want {
        let file = fs::read_to_string(dir.join(name)).unwrap();
        assert!(file == *text, "skills/tinsel/references/{name} is out of date: {again}");
    }
}

#[test]
fn skill_lists_every_reference_file() {
    for (name, _) in reference_files() {
        assert!(
            SKILL.contains(&name),
            "SKILL.md doesn't say what's in references/{name}: add it to its list"
        );
    }
}
