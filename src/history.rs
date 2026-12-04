//! How long steps took before, so they can say how long they'll take now.
//!
//! One small text file per program in the user's cache directory
//! (`$XDG_CACHE_HOME/tinsel` or `~/.cache/tinsel`), a line per step:
//! `deploy › Build package<TAB>41.2 39.8 44.0`. The last few runs are kept, and the
//! estimate is their median, so one unusually slow run doesn't throw it off. A step that
//! hasn't run for a while is marked with how many saves it has missed (`~3`), and forgotten
//! after [`FORGET`], so a label with a build number in it doesn't stay for ever.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use crate::block::Block;
use crate::message::Tone;
use crate::style::paint;
use crate::style::palette::{AMBER, MUTED, ROSE, SAGE};
use crate::table::{Align, Table};
use crate::{format, sparkline};

const KEEP: usize = 10;
/// How many saves in a row a step can miss before it's forgotten.
const FORGET: u32 = 50;

// 0 = up to TINSEL_NO_HISTORY, 1 = on, 2 = off
static ENABLED: AtomicU8 = AtomicU8::new(0);

/// Turn remembered step timings on or off for every [`Live`](crate::Live) display: with it
/// off, nothing is read from or written to the cache, and steps show no estimates. Without
/// this, setting `TINSEL_NO_HISTORY` to anything but an empty value turns it off. [`Live::no_history`](crate::Live::no_history)
/// turns it off for one display.
///
/// ```
/// tinsel::set_history(false);
/// ```
pub fn set_history(on: bool) {
    ENABLED.store(if on { 1 } else { 2 }, Ordering::Relaxed);
}

pub(crate) struct History {
    path: PathBuf,
    runs: BTreeMap<String, Vec<f64>>,
    /// How many saves in a row each step has missed, as read.
    missed: BTreeMap<String, u32>,
    /// The steps recorded since loading.
    recorded: BTreeSet<String>,
}

impl History {
    /// The history for a program, or `None` if there's nowhere to keep it or it's turned off.
    pub(crate) fn open(app: &str) -> Option<History> {
        Some(History::load(&cache_dir()?, app))
    }

    /// The history for a program, kept in `dir` rather than the cache, for tests.
    #[cfg(test)]
    pub(crate) fn open_in(dir: &Path, app: &str) -> Option<History> {
        Some(History::load(dir, app))
    }

    /// The history for a program, kept in `dir`.
    fn load(dir: &Path, app: &str) -> History {
        let path = dir.join(format!("{}.tsv", sanitize(app)));
        let (runs, missed) = std::fs::read_to_string(&path).map(|s| parse(&s)).unwrap_or_default();
        History {
            path,
            runs,
            missed,
            recorded: BTreeSet::new(),
        }
    }

    /// A history kept nowhere, for tests: an empty path has no folder, so it's never saved.
    /// (`/nonexistent/…` would be, on Windows, where it's a folder on the current drive.)
    #[cfg(test)]
    pub(crate) fn scratch() -> History {
        History {
            path: PathBuf::new(),
            runs: BTreeMap::new(),
            missed: BTreeMap::new(),
            recorded: BTreeSet::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn runs(&self, key: &str) -> &[f64] {
        self.runs.get(key).map_or(&[], Vec::as_slice)
    }

    /// The typical duration of a step, in seconds, from its recent runs.
    pub(crate) fn estimate(&self, key: &str) -> Option<f64> {
        History::median(self.runs.get(key)?)
    }

    fn median(runs: &[f64]) -> Option<f64> {
        let mut runs = runs.to_vec();
        if runs.is_empty() {
            return None;
        }
        runs.sort_by(|a, b| a.total_cmp(b));
        let mid = runs.len() / 2;
        Some(if runs.len() % 2 == 0 {
            (runs[mid - 1] + runs[mid]) / 2.0
        } else {
            runs[mid]
        })
    }

    pub(crate) fn record(&mut self, key: &str, secs: f64) {
        if !plausible(secs) {
            return;
        }
        let key = clean(key);
        let runs = self.runs.entry(key.clone()).or_default();
        runs.push(secs);
        if runs.len() > KEEP {
            runs.drain(..runs.len() - KEEP);
        }
        self.recorded.insert(key);
    }

    /// Write the history back, if anything was recorded. Written to a temporary file and
    /// renamed into place, so a crash never leaves half a file.
    pub(crate) fn save(&self) {
        if self.recorded.is_empty() {
            return;
        }
        let Some(dir) = self.path.parent() else { return };
        if std::fs::create_dir_all(dir).is_err() {
            return;
        }
        let body: String = self
            .runs
            .iter()
            .filter_map(|(key, runs)| {
                let missed = if self.recorded.contains(key) {
                    0
                } else {
                    self.missed.get(key).copied().unwrap_or(0) + 1
                };
                if missed > FORGET {
                    return None;
                }
                let mut line: Vec<String> = runs.iter().map(|r| format!("{r:.2}")).collect();
                // not a number, so older versions of tinsel just skip it
                if missed > 0 {
                    line.push(format!("~{missed}"));
                }
                Some(format!("{key}\t{}\n", line.join(" ")))
            })
            .collect();
        let tmp = self.path.with_extension(format!("tsv.{}", std::process::id()));
        if std::fs::write(&tmp, body).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }
}

/// What's been learned about step timings, as a table per program: recent runs as a
/// sparkline, the usual time, the last time, and whether the last run was unusually slow or fast.
pub(crate) fn report(app: Option<&str>) -> Block {
    report_in(cache_dir().as_deref(), app)
}

/// [`report`] for the histories kept in `dir`.
fn report_in(dir: Option<&Path>, app: Option<&str>) -> Block {
    let apps: Vec<String> = match (dir, app) {
        (None, _) => Vec::new(),
        (Some(_), Some(a)) => vec![a.to_string()],
        (Some(d), None) => {
            let entries = std::fs::read_dir(d).into_iter().flatten().flatten();
            let mut names: Vec<String> = entries
                .filter_map(|e| e.file_name().to_str()?.strip_suffix(".tsv").map(String::from))
                .collect();
            names.sort();
            names
        }
    };
    let mut out = Block::new();
    for app in &apps {
        let history = dir.map(|d| History::load(d, app)).filter(|h| !h.runs.is_empty());
        let Some(history) = history else {
            continue;
        };
        if !out.is_empty() {
            out.push(String::new());
        }
        out.push(format!("  {}", paint(ROSE, app)));
        let mut table = Table::new(["step", "recent", "usual", "last", "trend"]).align(4, Align::Left);
        for (key, runs) in &history.runs {
            let (Some(&last), Some(usual)) = (runs.last(), history.estimate(key)) else {
                continue;
            };
            let earlier = History::median(&runs[..runs.len() - 1]);
            let trend = match earlier {
                Some(before) if last > before * 1.25 => {
                    paint(AMBER, &format!("{:.0}% slower", (last / before - 1.0) * 100.0))
                }
                Some(before) if last < before * 0.8 => {
                    paint(SAGE, &format!("{:.0}% faster", (1.0 - last / before) * 100.0))
                }
                Some(_) => paint(MUTED, "steady"),
                None => paint(MUTED, "first run"),
            };
            let secs = |s: f64| format::duration(Duration::from_secs_f64(s));
            table = table.row([
                key.split_once(" › ").map_or(key.as_str(), |(_, step)| step).to_string(),
                sparkline(runs),
                secs(usual),
                secs(last),
                trend,
            ]);
        }
        out.extend(table.lines());
    }
    if out.is_empty() {
        out.push(Tone::Hint.line("no step timings recorded yet: they're kept after a Live run on a terminal"));
    }
    out
}

/// The key a step's runs are kept under: its parent's key (or the display's title) and its label.
pub(crate) fn key(parent: &str, label: &str) -> String {
    clean(&format!("{parent} › {label}"))
}

/// Where histories are kept, or `None` if there's nowhere or they're turned off.
/// Whether step times are remembered, and where or why not, for [`doctor`](crate::doctor).
pub(crate) fn why() -> (bool, String) {
    match (ENABLED.load(Ordering::Relaxed), cache_dir()) {
        (2, _) => (false, "set in code".into()),
        (0, None) if crate::term::env_flag("TINSEL_NO_HISTORY") => (false, "TINSEL_NO_HISTORY is set".into()),
        (_, None) if cfg!(windows) => (false, "there's no HOME or LOCALAPPDATA to keep it in".into()),
        (_, None) => (false, "there's no HOME or XDG_CACHE_HOME to keep it in".into()),
        (_, Some(dir)) => (true, format!("in {}", dir.display())),
    }
}

fn cache_dir() -> Option<PathBuf> {
    let on = match ENABLED.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => !crate::term::env_flag("TINSEL_NO_HISTORY"),
    };
    let local = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
    } else {
        None
    };
    on.then(|| cache_dir_from(std::env::var_os("XDG_CACHE_HOME"), std::env::var_os("HOME"), local))?
}

/// `$XDG_CACHE_HOME/tinsel`, or `~/.cache/tinsel`, or (on Windows, with no HOME)
/// `%LOCALAPPDATA%\tinsel`. A value that's empty or relative is ignored, as the XDG spec
/// says, rather than leaving the history wherever the program happens to be run from.
fn cache_dir_from(xdg: Option<OsString>, home: Option<OsString>, local: Option<OsString>) -> Option<PathBuf> {
    let absolute = |dir: Option<OsString>| dir.map(PathBuf::from).filter(|d| d.is_absolute());
    let base = absolute(xdg)
        .or_else(|| absolute(home).map(|h| h.join(".cache")))
        .or_else(|| absolute(local))?;
    Some(base.join("tinsel"))
}

/// Keys can't contain the file's separators.
fn clean(key: &str) -> String {
    key.replace(['\t', '\n', '\r'], " ")
}

fn sanitize(app: &str) -> String {
    let s: String = app
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "-_.".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() || s.starts_with('.') {
        format!("app{s}")
    } else {
        s
    }
}

/// Whether `secs` could be how long a step took. The file is anyone's to edit, and `inf`,
/// `NaN`, a negative or a time too long for a `Duration` would panic wherever it's shown.
fn plausible(secs: f64) -> bool {
    // about 30 years
    (0.0..1e9).contains(&secs)
}

/// Each step's runs, and how many saves in a row it has missed where that isn't none.
fn parse(body: &str) -> (BTreeMap<String, Vec<f64>>, BTreeMap<String, u32>) {
    let mut runs = BTreeMap::new();
    let mut missed = BTreeMap::new();
    for line in body.lines() {
        let Some((key, times)) = line.split_once('\t') else {
            continue;
        };
        let words = times.split_whitespace();
        if let Some(n) = words.clone().find_map(|w| w.strip_prefix('~')?.parse().ok()) {
            missed.insert(key.to_string(), n);
        }
        let times = words.filter_map(|r| r.parse().ok()).filter(|&r| plausible(r));
        runs.insert(key.to_string(), times.collect());
    }
    (runs, missed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history() -> History {
        History::scratch()
    }

    #[test]
    fn estimates_with_the_median() {
        let mut h = history();
        for secs in [40.0, 42.0, 300.0] {
            h.record("deploy › Build", secs);
        }
        assert_eq!(h.estimate("deploy › Build"), Some(42.0));
        h.record("deploy › Build", 44.0);
        assert_eq!(h.estimate("deploy › Build"), Some(43.0));
        assert_eq!(h.estimate("deploy › Upload"), None);
    }

    #[test]
    fn keeps_only_recent_runs() {
        let mut h = history();
        for i in 0..25 {
            h.record("k", i as f64);
        }
        assert_eq!(h.runs["k"].len(), KEEP);
        assert_eq!(h.runs["k"][0], 15.0);
    }

    #[test]
    fn reads_what_it_writes() {
        let (parsed, _) = parse("deploy › Build\t41.20 39.80\nbroken line\n");
        assert_eq!(parsed["deploy › Build"], vec![41.2, 39.8]);
        assert_eq!(parsed.len(), 1);
    }

    #[test]
    fn steps_that_stop_running_are_forgotten() {
        let dir = scratch_dir("forget");
        let mut h = History::load(&dir, "x");
        h.record("x › build 1", 1.0);
        h.record("x › test", 2.0);
        h.save();
        for _ in 0..FORGET {
            let mut h = History::load(&dir, "x");
            h.record("x › test", 2.0);
            h.save();
        }
        let body = std::fs::read_to_string(dir.join("x.tsv")).unwrap();
        assert!(body.contains(&format!("x › build 1\t1.00 ~{FORGET}\n")), "{body}");
        assert_eq!(History::load(&dir, "x").estimate("x › build 1"), Some(1.0));
        let mut h = History::load(&dir, "x");
        h.record("x › test", 2.0);
        h.save();
        let body = std::fs::read_to_string(dir.join("x.tsv")).unwrap();
        assert!(
            !body.contains("build 1") && body.contains("x › test\t2.00 2.00"),
            "{body}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn times_that_cant_be_durations_are_left_out() {
        let (parsed, _) = parse("Build\tinf -1 NaN 1e400 1e300 2.5 -0\n");
        assert_eq!(parsed["Build"], vec![2.5, -0.0]);
        let mut h = history();
        h.record("Build", f64::INFINITY);
        h.record("Build", -3.0);
        assert!(h.runs("Build").is_empty());
    }

    #[test]
    fn can_be_turned_off_from_code() {
        set_history(false);
        assert!(History::open("tinsel-test").is_none());
        set_history(true);
        assert!(cache_dir().is_some() || std::env::var_os("HOME").is_none());
        ENABLED.store(0, Ordering::Relaxed);
        let _ = cache_dir();
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(sanitize("my app/../x"), "my_app_.._x");
        assert_eq!(sanitize(".hidden"), "app.hidden");
    }
    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tinsel-history-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// An absolute path on this platform: Windows wants a drive.
    fn abs(dir: &str) -> String {
        if cfg!(windows) {
            format!("C:{dir}")
        } else {
            dir.to_string()
        }
    }

    fn some(dir: &str) -> Option<OsString> {
        Some(OsString::from(dir))
    }

    #[test]
    fn the_cache_lives_under_xdg_or_home() {
        let (x, h, l) = (abs("/x"), abs("/h"), abs("/l"));
        let under = |base: &str, rest: &[&str]| Some(rest.iter().fold(PathBuf::from(base), |p, r| p.join(r)));
        assert_eq!(cache_dir_from(some(&x), some(&h), some(&l)), under(&x, &["tinsel"]));
        assert_eq!(
            cache_dir_from(None, some(&h), some(&l)),
            under(&h, &[".cache", "tinsel"])
        );
        assert_eq!(cache_dir_from(None, None, some(&l)), under(&l, &["tinsel"]));
        assert_eq!(cache_dir_from(None, None, None), None);
    }

    #[test]
    fn an_empty_or_relative_cache_or_home_is_ignored() {
        let (h, l) = (abs("/h"), abs("/l"));
        let home_cache = Some(PathBuf::from(&h).join(".cache").join("tinsel"));
        assert_eq!(cache_dir_from(some(""), some(&h), None), home_cache);
        assert_eq!(cache_dir_from(some("cache"), some(&h), None), home_cache);
        assert_eq!(cache_dir_from(some("./cache"), some(&h), None), home_cache);
        assert_eq!(
            cache_dir_from(None, some(""), some(&l)),
            Some(PathBuf::from(&l).join("tinsel"))
        );
        assert_eq!(cache_dir_from(some(""), some("home"), None), None);
        assert_eq!(cache_dir_from(None, None, some("relative")), None);
    }

    #[test]
    fn the_program_is_named_after_its_executable() {
        assert!(!crate::term::program_name().is_empty());
    }

    #[test]
    fn saves_and_reports_what_it_learned() {
        crate::set_color_mode(crate::ColorMode::None);
        let dir = scratch_dir("report");
        let mut h = History::load(&dir, "my app");
        h.save();
        assert!(!dir.exists(), "nothing recorded, nothing written");
        for (key, runs) in [
            ("deploy › Build", &[40.0, 40.0, 80.0][..]),
            ("deploy › Upload", &[10.0, 10.0, 5.0]),
            ("deploy › Test", &[20.0, 21.0]),
            ("deploy › Lint", &[3.0]),
        ] {
            for &secs in runs {
                h.record(key, secs);
            }
        }
        h.runs.insert("deploy › Never".into(), Vec::new());
        h.save();
        History::load(&dir, "other").save();
        std::fs::write(dir.join("empty.tsv"), "").unwrap();
        std::fs::write(dir.join("notes.txt"), "not a history").unwrap();

        let all = report_in(Some(&dir), None).plain();
        assert!(all.starts_with("  my_app\n"), "{all}");
        for want in ["100% slower", "50% faster", "steady", "first run"] {
            assert!(all.contains(want), "{want} in {all}");
        }
        assert!(
            !all.contains("Never") && !all.contains("empty") && !all.contains("notes"),
            "{all}"
        );
        assert_eq!(report_in(Some(&dir), Some("my_app")).plain(), all);

        let mut second = History::load(&dir, "second");
        second.record("x › y", 1.0);
        second.save();
        assert!(report_in(Some(&dir), None).plain().contains("\n\n  second\n"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn says_so_when_theres_nothing_to_report() {
        crate::set_color_mode(crate::ColorMode::None);
        let none = report_in(None, None).plain();
        assert!(none.contains("no step timings recorded yet"), "{none}");
        assert_eq!(report_in(Some(&scratch_dir("missing")), None).plain(), none);
        assert_eq!(crate::timings(Some("tinsel-never-ran")).plain(), none);
    }

    #[test]
    fn a_history_that_cant_be_written_is_let_go() {
        let mut h = History::load(Path::new("/dev/null/nowhere"), "x");
        h.record("k", 1.0);
        h.save();
    }

    #[test]
    fn a_history_in_a_read_only_place_is_let_go() {
        let dir = scratch_dir("read-only");
        std::fs::create_dir_all(&dir).unwrap();
        let mut perms = std::fs::metadata(&dir).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&dir, perms.clone()).unwrap();
        let mut h = History::load(&dir, "x");
        h.record("k", 1.0);
        h.save();
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        std::fs::set_permissions(&dir, perms).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
