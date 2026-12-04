use std::borrow::Cow;
use std::cmp::Ordering;
use std::fmt;

use crate::block::Block;
use crate::style::palette::{BLUSH, LINE, MUTED, ROSE, TEXT, TRACK};
use crate::style::{Rgb, bold, mix, paint, paint_bg, push_bold, push_painted};
use crate::text;

/// Which side of a column cells hug.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Align {
    /// Text hugs the left edge: the default for words.
    Left,
    /// Text hugs the right edge: the default for numbers.
    Right,
}

/// How a [`Table`] is framed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Border {
    /// No frame: a dotted rule under the header and space between columns. The default.
    #[default]
    None,
    /// A soft rounded frame around the whole table, with space (not lines) between columns.
    Rounded,
    /// A grid: square corners and lines between every column, for when cells need edges.
    Square,
}

/// What to do with a cell wider than its column's limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Overflow {
    Truncate,
    Wrap,
}

#[derive(Clone, Debug, Default)]
struct Row {
    cells: Vec<String>,
    highlight: bool,
}

/// Rows under a header, columns sized to their widest cell. Columns of numbers right-align
/// on their own; cells can be styled (badges, coloured text) and still line up.
///
/// ```no_run
/// use tinsel::{Border, Table};
///
/// Table::new(["app", "status", "size"])
///     .row(["core", "live", "34.2 MB"])
///     .row(["queue", "building", "12.8 MB"])
///     .sort_by(2)               // numerically, units and all
///     .highlight_row(0)         // the first row, after sorting
///     .footer(["2 services", "", "47.0 MB"])
///     .border(Border::Rounded)
///     .print();
/// ```
#[derive(Clone, Debug, Default)]
pub struct Table {
    headers: Vec<String>,
    rows: Vec<Row>,
    footer: Option<Vec<String>>,
    align: Vec<Option<Align>>,
    limits: Vec<Option<(usize, Overflow)>>,
    border: Border,
    title: Option<String>,
    striped: bool,
    blank: bool,
}

impl Table {
    /// A table with these column headers.
    pub fn new<S: Into<String>>(headers: impl IntoIterator<Item = S>) -> Self {
        Table {
            headers: headers.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    /// Add a row of cells. Cells can be plain or styled (a [`badge`](crate::badge), say).
    /// A row can have fewer cells than there are headers (the rest show `·`), but not more:
    /// debug builds stop there and say so.
    #[must_use]
    pub fn row<S: Into<String>>(mut self, cells: impl IntoIterator<Item = S>) -> Self {
        let cells: Vec<String> = cells.into_iter().map(Into::into).collect();
        check_row("Table", &self.headers, cells.len(), self.rows.len());
        self.rows.push(Row {
            cells,
            highlight: false,
        });
        self
    }

    /// A closing row under a rule, for totals.
    #[must_use]
    pub fn footer<S: Into<String>>(mut self, cells: impl IntoIterator<Item = S>) -> Self {
        self.footer = Some(cells.into_iter().map(Into::into).collect());
        self
    }

    /// Override the automatic alignment of one column.
    #[must_use]
    pub fn align(mut self, column: usize, align: Align) -> Self {
        set(&mut self.align, column, Some(align));
        self
    }

    /// Cut cells in a column to at most `cols` wide, ending in `…`.
    #[must_use]
    pub fn max_width(mut self, column: usize, cols: usize) -> Self {
        set(&mut self.limits, column, Some((cols.max(1), Overflow::Truncate)));
        self
    }

    /// Wrap cells in a column onto more lines once they're wider than `cols`.
    #[must_use]
    pub fn wrap(mut self, column: usize, cols: usize) -> Self {
        set(&mut self.limits, column, Some((cols.max(1), Overflow::Wrap)));
        self
    }

    /// Draw a frame around the table (default: [`Border::None`]).
    #[must_use]
    pub fn border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }

    /// A title, set into the top border (or above the table, without one).
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Tint every other row faintly, to help the eye along wide tables.
    #[must_use]
    pub fn striped(mut self) -> Self {
        self.striped = true;
        self
    }

    /// Leave empty body cells blank, instead of marking each with a muted `·`.
    ///
    /// ```
    /// use tinsel::Table;
    ///
    /// tinsel::set_color_mode(tinsel::ColorMode::None);
    /// let table = Table::new(["name", "note"]).row(["api", ""]).blank_cells();
    /// assert_eq!(table.lines().plain(), "  name   note\n  ┈┈┈┈┈┈┈┈┈┈┈\n  api");
    /// ```
    #[must_use]
    pub fn blank_cells(mut self) -> Self {
        self.blank = true;
        self
    }

    /// Pick out row `index` (counting rows added so far, from 0) in the accent colour, on a
    /// soft tint, with a little `✦` beside it. Highlighted rows stay highlighted when sorted.
    #[must_use]
    pub fn highlight_row(mut self, index: usize) -> Self {
        if let Some(row) = self.rows.get_mut(index) {
            row.highlight = true;
        }
        self
    }

    /// The old name for [`highlight_row`](Table::highlight_row).
    #[deprecated(since = "1.4.0", note = "renamed to highlight_row")]
    #[must_use]
    pub fn highlight(self, index: usize) -> Self {
        self.highlight_row(index)
    }

    /// Sort the rows added so far by a column, smallest first. Columns of numbers sort by
    /// value, understanding units: `900 KB` comes before `1.2 MB`, `45s` before `1m05s`.
    #[must_use]
    pub fn sort_by(mut self, column: usize) -> Self {
        self.sort(column, false);
        self
    }

    /// Like [`sort_by`](Table::sort_by), largest first.
    #[must_use]
    pub fn sort_by_desc(mut self, column: usize) -> Self {
        self.sort(column, true);
        self
    }

    fn sort(&mut self, column: usize, desc: bool) {
        let numeric = self.column_align(column) == Align::Right;
        let cell = |r: &Row| text::strip_ansi(r.cells.get(column).map_or("", String::as_str));
        let bytes = numeric && self.rows.iter().any(|r| has_byte_unit(&cell(r)));
        self.rows.sort_by(|a, b| {
            let (a, b) = (cell(a), cell(b));
            let order = if numeric {
                // cells that aren't numbers go last whichever way round
                match (parse_number(&a, bytes), parse_number(&b, bytes)) {
                    (Some(x), Some(y)) => x.total_cmp(&y),
                    (Some(_), None) => return Ordering::Less,
                    (None, Some(_)) => return Ordering::Greater,
                    (None, None) => Ordering::Equal,
                }
            } else {
                a.to_lowercase().cmp(&b.to_lowercase())
            };
            if desc { order.reverse() } else { order }
        });
    }

    fn column_align(&self, col: usize) -> Align {
        if let Some(Some(a)) = self.align.get(col) {
            return *a;
        }
        let numeric = self.rows.iter().filter_map(|r| r.cells.get(col)).all(|c| {
            let stripped;
            let c = if c.contains('\x1b') {
                stripped = text::strip_ansi(c);
                stripped.trim()
            } else {
                c.trim()
            };
            c.is_empty() || c.starts_with(|ch: char| ch.is_ascii_digit() || ch == '-' || ch == '$')
        });
        if numeric && !self.rows.is_empty() {
            Align::Right
        } else {
            Align::Left
        }
    }

    /// A cell's lines once its column's limit is applied: tabs become spaces and a newline
    /// starts another line, as wrapping would.
    fn fit<'a>(&self, col: usize, raw: &'a str) -> Lines<'a> {
        let limit = self.limits.get(col).copied().flatten();
        // fast path: most cells are a single line that fits, so keep them as they are
        if !raw.contains(['\t', '\n', '\r']) {
            return match limit {
                Some((cols, Overflow::Truncate)) if text::width(raw) > cols => {
                    Lines::One(text::truncate(&text::strip_ansi(raw), cols).into())
                }
                Some((cols, Overflow::Wrap)) if text::width(raw) > cols => {
                    Lines::Many(text::wrap(&text::strip_ansi(raw), cols))
                }
                _ => Lines::One(raw.into()),
            };
        }
        let raw = text::expand_tabs(raw);
        raw.split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line))
            .flat_map(|line| match limit {
                Some((cols, _)) if text::width(line) <= cols => vec![line.to_string()],
                Some((cols, Overflow::Truncate)) => vec![text::truncate(&text::strip_ansi(line), cols)],
                Some((cols, Overflow::Wrap)) => text::wrap(&text::strip_ansi(line), cols),
                None => vec![line.to_string()],
            })
            .collect::<Vec<_>>()
            .into()
    }

    /// The table as lines.
    pub fn lines(&self) -> Block {
        let layout = self.layout();
        match self.border {
            Border::Square => self.grid(&layout),
            Border::None | Border::Rounded => self.soft(&layout),
        }
        .into()
    }

    /// Every cell fitted to its column, and how wide and which way round each column is.
    fn layout<'a>(&'a self) -> Layout<'a> {
        let cols = self
            .rows
            .iter()
            .map(|r| r.cells.len())
            .chain([self.headers.len()])
            .chain(self.footer.as_ref().map(Vec::len))
            .max()
            .unwrap_or(0);
        let fitted = |cells: &'a [String]| -> Vec<Lines<'a>> {
            (0..cols)
                .map(|c| self.fit(c, cells.get(c).map_or("", String::as_str)))
                .collect()
        };
        let header = fitted(&self.headers);
        let rows: Vec<(Vec<Lines>, bool)> = self.rows.iter().map(|r| (fitted(&r.cells), r.highlight)).collect();
        let footer = self.footer.as_deref().map(fitted);
        let widths: Vec<usize> = (0..cols)
            .map(|c| {
                let all = rows
                    .iter()
                    .map(|(r, _)| &r[c])
                    .chain([&header[c]])
                    .chain(footer.iter().map(|f| &f[c]));
                all.flat_map(|lines| lines.iter().map(text::width))
                    .max()
                    .unwrap_or(0)
                    .max(1)
            })
            .collect();
        let aligns = (0..cols).map(|c| self.column_align(c)).collect();
        Layout {
            cols,
            header,
            rows,
            footer,
            widths,
            aligns,
        }
    }

    /// The band behind body row `n`: a pink tint when highlighted, a faint one on alternate
    /// rows when striped.
    fn band(&self, n: usize, marked: bool) -> Option<Rgb> {
        if marked {
            Some(mix(STRIPE, ROSE, 0.2))
        } else if self.striped && n % 2 == 1 {
            Some(STRIPE)
        } else {
            None
        }
    }

    /// The default look, framed or not: space between columns, a dotted line under the
    /// header, soft pink edges, and a little ✦ beside highlighted rows.
    fn soft(&self, l: &Layout) -> Vec<String> {
        let boxed = self.border == Border::Rounded;
        let inner = l.widths.iter().sum::<usize>() + 3 * l.cols.saturating_sub(1);
        let frame = |s: &str| paint(mix(LINE, ROSE, 0.35), s);
        let dots = |s: &str| paint(mix(BLUSH, TRACK, 0.55), s);
        // what goes between the frame's edges: a 2-column lead (where ✦ goes), the row, 2 spaces
        let wrap = |lead: &str, inside: String, band: Option<Rgb>| {
            if boxed {
                let inside = format!("{lead}{}  ", text::pad(&inside, inner));
                let inside = band.map_or_else(|| inside.clone(), |b| paint_bg(b, &inside));
                format!("  {} {inside}{}", frame("│"), frame("│"))
            } else if let Some(b) = band {
                format!("{lead}{}", paint_bg(b, &text::pad(&inside, inner)))
            } else {
                format!("{lead}{}", inside.trim_end())
            }
        };
        let blank = || wrap("  ", String::new(), None);
        let rule = || wrap("  ", dots(&"┈".repeat(inner)), None);
        let mut out = Vec::new();

        let title = self.title.as_deref().map(|t| bold(&paint(ROSE, &format!("✦ {t}"))));
        if boxed {
            let across = inner + 5;
            out.push(match &title {
                Some(t) => {
                    let t = text::truncate(&text::strip_ansi(t), across.saturating_sub(4));
                    let rest = across.saturating_sub(text::width(&t) + 3);
                    format!(
                        "  {}{}{}",
                        frame("╭─ "),
                        bold(&paint(ROSE, &t)),
                        frame(&format!(" {}╮", "─".repeat(rest)))
                    )
                }
                None => format!("  {}", frame(&format!("╭{}╮", "─".repeat(across)))),
            });
        } else if let Some(t) = &title {
            out.push(format!("  {t}"));
        }

        let heading = Look::heading();
        for line in self.cells(l, &l.header, &heading, "   ") {
            out.push(wrap("  ", line, None));
        }
        out.push(rule());
        // once any row wraps, a blank line between rows shows where each one ends
        let divided = l.rows.iter().any(|(r, _)| height(r) > 1);
        for (n, (cells, marked)) in l.rows.iter().enumerate() {
            if divided && n > 0 {
                out.push(blank());
            }
            let look = Look::body(*marked);
            let band = self.band(n, *marked);
            for (i, line) in self.cells(l, cells, &look, "   ").into_iter().enumerate() {
                let lead = if *marked && i == 0 {
                    format!("{} ", paint(ROSE, "✦"))
                } else {
                    "  ".into()
                };
                out.push(wrap(&lead, line, band));
            }
        }
        if let Some(footer) = &l.footer {
            out.push(rule());
            for line in self.cells(l, footer, &Look::footer(), "   ") {
                out.push(wrap("  ", line, None));
            }
        }
        if boxed {
            out.push(format!("  {}", frame(&format!("╰{}╯", "─".repeat(inner + 5)))));
        }
        out
    }

    /// The grid look: every column edged, square corners.
    fn grid(&self, l: &Layout) -> Vec<String> {
        let frame = |s: &str| paint(LINE, s);
        let inner = |s: &str| paint(mix(LINE, TRACK, 0.55), s);
        let faint = |s: &str| paint(mix(LINE, TRACK, 0.8), s);
        let sep = format!(" {} ", inner("│"));
        let row = |line: String, band: Option<Rgb>| {
            let inside = format!(" {line} ");
            let inside = band.map_or_else(|| inside.clone(), |b| paint_bg(b, &inside));
            format!("  {}{inside}{}", frame("│"), frame("│"))
        };
        let rule = |left: &str, mid: &str, right: &str, line: &str, paint_it: &dyn Fn(&str) -> String| {
            let segs: Vec<String> = l.widths.iter().map(|w| line.repeat(w + 2)).collect();
            format!("  {}{}{}", frame(left), paint_it(&segs.join(mid)), frame(right))
        };
        let mut out = Vec::new();
        if let Some(t) = &self.title {
            out.push(format!("  {}", bold(&paint(ROSE, &format!("✦ {t}")))));
        }
        out.push(rule("┌", "┬", "┐", "─", &frame));
        for line in self.cells(l, &l.header, &Look::heading(), &sep) {
            out.push(row(line, None));
        }
        out.push(rule("├", "┼", "┤", "─", &frame));
        let divided = l.rows.iter().any(|(r, _)| height(r) > 1);
        for (n, (cells, marked)) in l.rows.iter().enumerate() {
            if divided && n > 0 {
                out.push(rule("├", &faint("┼"), "┤", "┄", &faint));
            }
            let band = self.band(n, *marked);
            for line in self.cells(l, cells, &Look::body(*marked), &sep) {
                out.push(row(line, band));
            }
        }
        if let Some(footer) = &l.footer {
            out.push(rule("├", "┼", "┤", "─", &inner));
            for line in self.cells(l, footer, &Look::footer(), &sep) {
                out.push(row(line, None));
            }
        }
        out.push(rule("└", "┴", "┘", "─", &frame));
        out
    }

    /// One table row as lines (several if a column wraps), cells padded and joined by `sep`.
    fn cells(&self, l: &Layout, cells: &[Lines], look: &Look, sep: &str) -> Vec<String> {
        (0..height(cells))
            .map(|i| {
                let mut line = String::new();
                for c in 0..l.cols {
                    if c > 0 {
                        line.push_str(sep);
                    }
                    let raw = cells[c].get(i).unwrap_or("");
                    // plain cells get the row's colour and styled ones keep their own. An empty body
                    // cell gets a dim dot so it reads as empty rather than missing, unless the table
                    // asked for blanks
                    let dot = look.body && !self.blank && i == 0 && cells[c].iter().all(str::is_empty);
                    let shown = if dot { "·" } else { raw };
                    let gap = l.widths[c].saturating_sub(text::width(shown));
                    if l.aligns[c] == Align::Right {
                        line.extend(std::iter::repeat_n(' ', gap));
                    }
                    if raw.contains('\x1b') {
                        line.push_str(raw);
                    } else if dot {
                        push_painted(&mut line, MUTED, "·");
                    } else if look.bold {
                        push_bold(&mut line, |line| push_painted(line, look.color, raw));
                    } else {
                        push_painted(&mut line, look.color, raw);
                    }
                    if l.aligns[c] == Align::Left {
                        line.extend(std::iter::repeat_n(' ', gap));
                    }
                }
                line
            })
            .collect()
    }

    /// Print the table.
    pub fn print(&self) {
        self.lines().print();
    }
}

/// The faint tint behind striped rows (redrawn light on light terminals).
const STRIPE: Rgb = Rgb(38, 32, 36);

struct Layout<'a> {
    cols: usize,
    header: Vec<Lines<'a>>,
    rows: Vec<(Vec<Lines<'a>>, bool)>,
    footer: Option<Vec<Lines<'a>>>,
    widths: Vec<usize>,
    aligns: Vec<Align>,
}

/// How a row's plain cells are drawn.
struct Look {
    color: Rgb,
    bold: bool,
    /// Body rows show `·` in empty cells; headers and footers leave them blank.
    body: bool,
}

impl Look {
    fn heading() -> Look {
        Look {
            color: BLUSH,
            bold: true,
            body: false,
        }
    }

    fn body(marked: bool) -> Look {
        Look {
            color: if marked { ROSE } else { TEXT },
            bold: false,
            body: true,
        }
    }

    fn footer() -> Look {
        Look {
            color: TEXT,
            bold: true,
            body: false,
        }
    }
}

/// A cell's lines once fitted to its column: nearly always one, kept as it came.
enum Lines<'a> {
    One(Cow<'a, str>),
    Many(Vec<String>),
}

impl Lines<'_> {
    fn len(&self) -> usize {
        match self {
            Lines::One(_) => 1,
            Lines::Many(lines) => lines.len(),
        }
    }

    fn get(&self, i: usize) -> Option<&str> {
        match self {
            Lines::One(line) => (i == 0).then_some(line),
            Lines::Many(lines) => lines.get(i).map(String::as_str),
        }
    }

    fn iter(&self) -> impl Iterator<Item = &str> {
        (0..self.len()).filter_map(|i| self.get(i))
    }
}

impl From<Vec<String>> for Lines<'_> {
    fn from(lines: Vec<String>) -> Self {
        Lines::Many(lines)
    }
}

/// How many lines a row takes.
fn height(cells: &[Lines]) -> usize {
    cells.iter().map(Lines::len).max().unwrap_or(1).max(1)
}

fn set<T: Clone + Default>(v: &mut Vec<T>, i: usize, value: T) {
    if i >= v.len() {
        v.resize(i + 1, T::default());
    }
    v[i] = value;
}

/// A cell as a number, scaled by its unit if it has one: `$1,200` → 1200, `1.5 MB` →
/// 1 500 000, `2m` → 120, `1m05s` → 65, `84ms` → 0.084. A bare `B` is bytes when `bytes`
/// says the column has other byte units, and billions otherwise, as [`format::count`]
/// writes them.
///
/// [`format::count`]: crate::format::count
fn parse_number(cell: &str, bytes: bool) -> Option<f64> {
    let s = without_marks(cell);
    let (value, rest) = leading_number(&s)?;
    let (unit, more) = split_unit(rest);
    if !more.is_empty() {
        if let Some(secs) = duration_parts(&s) {
            return Some(secs);
        }
    }
    let scale = match unit {
        "B" if !bytes => 1e9,
        "" | "%" | "B" | "s" | "x" | "×" => 1.0,
        "k" | "K" | "KB" | "kB" => 1e3,
        "M" | "MB" => 1e6,
        "G" | "GB" => 1e9,
        "T" | "TB" => 1e12,
        "KiB" => 1024.0,
        "MiB" => 1024f64.powi(2),
        "GiB" => 1024f64.powi(3),
        "TiB" => 1024f64.powi(4),
        _ => seconds(unit).unwrap_or(1.0),
    };
    Some(value * scale)
}

/// Whether a cell's unit is a size in bytes bigger than one, so a bare `B` beside it is bytes.
fn has_byte_unit(cell: &str) -> bool {
    let s = without_marks(cell);
    leading_number(&s).is_some_and(|(_, rest)| {
        matches!(
            split_unit(rest).0,
            "KB" | "kB" | "MB" | "GB" | "TB" | "KiB" | "MiB" | "GiB" | "TiB"
        )
    })
}

/// The cell trimmed, without a leading `$` or thousands commas.
fn without_marks(cell: &str) -> String {
    cell.trim()
        .trim_start_matches('$')
        .chars()
        .filter(|&c| c != ',')
        .collect()
}

/// The number at the start of `s`, sign and all, and what follows it.
fn leading_number(s: &str) -> Option<(f64, &str)> {
    let end = s
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || (i == 0 && (c == '-' || c == '+'))))
        .map_or(s.len(), |(i, _)| i);
    Some((s[..end].parse().ok()?, &s[end..]))
}

/// The unit at the start of `rest`, trimmed, and whatever comes after it from the next digit.
fn split_unit(rest: &str) -> (&str, &str) {
    let end = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
    (rest[..end].trim(), &rest[end..])
}

/// How many seconds one of a time unit is.
fn seconds(unit: &str) -> Option<f64> {
    Some(match unit {
        "ns" => 1e-9,
        "µs" | "us" => 1e-6,
        "ms" => 1e-3,
        "s" => 1.0,
        "m" | "min" => 60.0,
        "h" => 3600.0,
        "d" => 86400.0,
        _ => return None,
    })
}

/// A duration written in parts, as [`format::duration`](crate::format::duration) writes the
/// long ones: `1m05s`, `2h01m`. `None` unless every part has a time unit.
fn duration_parts(s: &str) -> Option<f64> {
    let (sign, mut rest) = match s.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, s.strip_prefix('+').unwrap_or(s)),
    };
    let mut total = 0.0;
    while !rest.is_empty() {
        let (value, after) = leading_number(rest)?;
        let (unit, more) = split_unit(after);
        total += value * seconds(unit)?;
        rest = more;
    }
    Some(sign * total)
}

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lines().fmt(f)
    }
}

/// In debug builds, stop at a row with more cells than the table has headers: the extras
/// would be drawn under no header, which is never what was meant. Release builds draw them.
pub(crate) fn check_row(kind: &str, headers: &[String], cells: usize, row: usize) {
    debug_assert!(
        headers.is_empty() || cells <= headers.len(),
        "{kind} row {row} has {cells} cells, but the {kind} has {} headers ({}): add a header for each \
         extra cell, or leave the cell out",
        headers.len(),
        headers.join(", ")
    );
}

#[cfg(test)]
mod tests {
    use super::{Border, Table, parse_number};
    use crate::style::{ColorMode, set_color_mode};

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "Table row 1 has 3 cells, but the Table has 2 headers (app, size)")]
    fn a_row_wider_than_the_headers_is_stopped_in_debug_builds() {
        let _ = Table::new(["app", "size"])
            .row(["core", "34 MB"])
            .row(["web", "12 MB", "extra"]);
    }

    #[test]
    fn short_rows_and_headerless_tables_are_fine() {
        set_color_mode(ColorMode::None);
        let short = Table::new(["a", "b"]).row(["1"]).lines().plain();
        assert!(short.ends_with("1   ·"), "{short}");
        let none: [&str; 0] = [];
        let _ = Table::new(none).row(["any", "number", "of", "cells"]);
    }

    #[test]
    fn empty_cells_get_a_dot_unless_blank() {
        set_color_mode(ColorMode::None);
        let table = || {
            Table::new(["name", "owner", "n"])
                .row(["api", "", "1"])
                .row(["web", "ops", ""])
        };
        assert_eq!(
            table().lines().plain(),
            "  name   owner   n\n  ┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈\n  api    ·       1\n  web    ops     ·"
        );
        assert_eq!(
            table().blank_cells().lines().plain(),
            "  name   owner   n\n  ┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈\n  api            1\n  web    ops"
        );
        let grid = table().blank_cells().border(Border::Square).lines().plain();
        assert!(!grid.contains('·'), "{grid}");
    }

    #[test]
    fn numbers_understand_units() {
        let parse_number = |cell| parse_number(cell, true);
        assert_eq!(parse_number("$1,200"), Some(1200.0));
        assert_eq!(parse_number("1.5 MB"), Some(1.5e6));
        assert!(parse_number("900 KB") < parse_number("1.2 MB"));
        assert!(parse_number("45s") < parse_number("2m"));
        assert_eq!(parse_number("84ms"), Some(0.084));
        assert_eq!(parse_number("-3"), Some(-3.0));
        assert_eq!(parse_number("n/a"), None);
    }

    #[test]
    fn numbers_read_as_tinsel_formats_them() {
        use crate::format;
        use std::time::Duration;
        let secs = |s| parse_number(&format::duration(Duration::from_secs(s)), false);
        assert_eq!(secs(65), Some(65.0));
        assert_eq!(secs(7260), Some(7260.0));
        assert!(secs(59) < secs(65) && secs(65) < secs(7260));
        assert_eq!(parse_number("-1m30s", false), Some(-90.0));
        assert_eq!(parse_number("3 apples 2", false), Some(3.0));
        // B next to counts means billions, next to sizes it means bytes
        assert!(parse_number(&format::count(999_000_000), false) < parse_number(&format::count(1_200_000_000), false));
        assert_eq!(parse_number("999 B", true), Some(999.0));
        let sorted = |cells: [&str; 3]| {
            let mut table = Table::new(["n"]);
            for c in cells {
                table = table.row([c]);
            }
            table
                .sort_by(0)
                .rows
                .iter()
                .map(|r| r.cells[0].clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(sorted(["1.2B", "999M", "5k"]), ["5k", "999M", "1.2B"]);
        assert_eq!(sorted(["1.2 KB", "999 B", "2 MB"]), ["999 B", "1.2 KB", "2 MB"]);
        assert_eq!(sorted(["1m05s", "2h01m", "59.0s"]), ["59.0s", "1m05s", "2h01m"]);
    }

    #[test]
    fn sorts_numbers_by_value_with_non_numbers_last() {
        set_color_mode(ColorMode::None);
        let names = |t: Table| -> Vec<String> {
            t.lines()
                .plain()
                .lines()
                .skip(2)
                .map(|l| l.split_whitespace().next().unwrap().to_string())
                .collect()
        };
        let table = || {
            Table::new(["name", "size"])
                .row(["a", "2 MB"])
                .row(["b", "n/a"])
                .row(["c", "900 KB"])
                .row(["d", "-"])
                .row(["e", "1 GiB"])
        };
        let table = || table().align(1, super::Align::Right);
        assert_eq!(names(table().sort_by(1)), ["c", "a", "e", "b", "d"]);
        assert_eq!(names(table().sort_by_desc(1)), ["e", "a", "c", "b", "d"]);
        assert_eq!(names(table().sort_by_desc(0)), ["e", "d", "c", "b", "a"]);
    }

    #[test]
    fn understands_every_unit() {
        let cases = [
            ("1 G", 1e9),
            ("1TB", 1e12),
            ("1 KiB", 1024.0),
            ("1MiB", 1024.0 * 1024.0),
            ("1 GiB", 1024f64.powi(3)),
            ("1 TiB", 1024f64.powi(4)),
            ("1ns", 1e-9),
            ("1µs", 1e-6),
            ("1 us", 1e-6),
            ("2h", 7200.0),
            ("1d", 86400.0),
            ("3 apples", 3.0),
        ];
        for (cell, want) in cases {
            assert_eq!(parse_number(cell, true), Some(want), "{cell}");
        }
    }

    #[test]
    fn titles_stripes_highlights_and_wrapped_grids() {
        set_color_mode(ColorMode::None);
        let table = Table::new(["name", "notes"])
            .row(["api", "short"])
            .row(["web", "a note long enough that it has to wrap onto another line"])
            .row(["db", "x"])
            .wrap(1, 20)
            .title("services")
            .striped()
            .highlight_row(0)
            .highlight_row(99);
        let plain = table.lines().plain();
        assert!(
            plain.starts_with("  ✦ services\n") && plain.contains("✦ api"),
            "{plain}"
        );
        let grid = table.clone().border(Border::Square).lines().plain();
        assert!(grid.starts_with("  ✦ services\n  ┌") && grid.contains("├┄"), "{grid}");
        let striped = crate::style::with_color_mode(ColorMode::TrueColor, || table.lines());
        assert!(striped.lines().iter().filter(|l| l.contains("\x1b[48;")).count() >= 2);
        assert_eq!(table.to_string(), table.lines().to_string());
        assert!(crate::output::capture(|| table.print()).contains("services"));
    }

    #[test]
    fn newlines_and_tabs_in_cells_keep_the_columns_straight() {
        set_color_mode(ColorMode::None);
        let plain = Table::new(["name", "notes"])
            .row(["a\tb", "first\r\nsecond"])
            .row(["c", "x"])
            .border(Border::Square)
            .lines()
            .plain();
        let widths: Vec<usize> = plain.lines().map(crate::text::width).collect();
        assert!(widths.iter().all(|w| *w == widths[0]), "{plain}");
        assert!(plain.contains("a       b") && plain.contains("second"), "{plain}");
        assert!(!plain.contains('\t') && !plain.contains('\r'), "{plain}");
    }

    #[test]
    fn rounded_tables_box_plain_rows() {
        set_color_mode(ColorMode::None);
        let boxed = Table::new(["a"]).row(["1"]).border(Border::Rounded).lines().plain();
        assert!(boxed.contains("│") && boxed.contains("1"), "{boxed}");
    }

    #[test]
    fn boxed_and_square_tables_with_titles_stripes_and_footers() {
        set_color_mode(ColorMode::None);
        let table = || {
            Table::new(["name", "n"])
                .row(["a", "1"])
                .row(["b", "2"])
                .footer(["total", "3"])
                .title("counts")
                .striped()
        };
        let rounded = table().border(Border::Rounded).lines().plain();
        assert!(
            rounded.contains("╭─ ✦ counts") && rounded.contains("total"),
            "{rounded}"
        );
        let square = table().border(Border::Square).lines().plain();
        assert!(square.contains("total"), "{square}");
        let soft = table().lines().plain();
        assert!(soft.contains("total"), "{soft}");
        let painted = crate::style::with_color_mode(ColorMode::TrueColor, || table().border(Border::Rounded).lines());
        assert!(painted.lines().iter().any(|l| l.contains("\x1b[48;")));
    }
}
