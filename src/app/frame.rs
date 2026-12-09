//! The screen as a grid of cells. Everything in tinsel draws styled strings; a frame reads
//! their escape codes back into cells, so pieces can be placed anywhere, clipped, and drawn
//! over each other, and only the rows that changed are sent to the terminal.

use std::fmt::Write;

use super::Rect;
use super::schedule::Wants;
use super::widgets::Widget;
use crate::block::Block;
use crate::style::{Rgb, push_number};
use crate::text::char_width;

const BOLD: u8 = 1;
const DIM: u8 = 2;
const ITALIC: u8 = 4;
const UNDERLINE: u8 = 8;
const BLINK: u8 = 16;
const REVERSE: u8 = 32;

/// Which ways a piece of line reaches from the middle of its cell.
const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

/// Which ways a box-drawing character reaches, or none for anything else.
fn arms_of(c: char) -> u8 {
    match c {
        '─' => LEFT | RIGHT,
        '│' => UP | DOWN,
        '┌' | '╭' => DOWN | RIGHT,
        '┐' | '╮' => DOWN | LEFT,
        '└' | '╰' => UP | RIGHT,
        '┘' | '╯' => UP | LEFT,
        '├' => UP | DOWN | RIGHT,
        '┤' => UP | DOWN | LEFT,
        '┬' => DOWN | LEFT | RIGHT,
        '┴' => UP | LEFT | RIGHT,
        '┼' => UP | DOWN | LEFT | RIGHT,
        _ => 0,
    }
}

/// The box-drawing character that reaches the ways `arms` says. A line reaching one way
/// alone is drawn whole.
fn joint(arms: u8) -> char {
    const ALL: [char; 16] = [
        ' ', '│', '│', '│', '─', '┘', '┐', '┤', '─', '└', '┌', '├', '─', '┴', '┬', '┼',
    ];
    ALL[usize::from(arms & 15)]
}

/// A colour as it arrived in an escape code, kept as-is so the theme and colour mode that
/// chose it aren't decided twice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Ink {
    #[default]
    Default,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

impl Ink {
    /// The ink [`paint`](crate::paint) would give `rgb` in the colour mode in use.
    fn of(rgb: Rgb) -> Ink {
        use crate::style::{ColorMode, ansi16, ansi256, color_mode, shown};
        match color_mode() {
            ColorMode::None => Ink::Default,
            ColorMode::TrueColor => {
                let Rgb(r, g, b) = shown(rgb);
                Ink::Rgb(r, g, b)
            }
            ColorMode::Ansi16 => Ink::Indexed(ansi16(shown(rgb))),
            _ => Ink::Indexed(ansi256(shown(rgb))),
        }
    }

    /// The SGR parameters that set this ink, `layer` 38 for the text and 48 behind it.
    fn push_sgr(self, layer: u8, out: &mut String) {
        match self {
            Ink::Default => push_number(out, layer + 1),
            Ink::Indexed(n) if n < 8 => push_number(out, layer - 8 + n),
            Ink::Indexed(n) if n < 16 => push_number(out, layer + 52 + n - 8),
            Ink::Indexed(n) => {
                push_number(out, layer);
                out.push_str(";5;");
                push_number(out, n);
            }
            Ink::Rgb(r, g, b) => {
                push_number(out, layer);
                out.push_str(";2;");
                push_number(out, r);
                out.push(';');
                push_number(out, g);
                out.push(';');
                push_number(out, b);
            }
        }
    }

    /// The colour a terminal shows for this ink, or `None` for its own default.
    fn rgb(self) -> Option<Rgb> {
        // the 16 named colours as most terminals' default palettes draw them
        const NAMED: [(u8, u8, u8); 16] = [
            (0, 0, 0),
            (205, 0, 0),
            (0, 205, 0),
            (205, 205, 0),
            (0, 0, 238),
            (205, 0, 205),
            (0, 205, 205),
            (229, 229, 229),
            (127, 127, 127),
            (255, 0, 0),
            (0, 255, 0),
            (255, 255, 0),
            (92, 92, 255),
            (255, 0, 255),
            (0, 255, 255),
            (255, 255, 255),
        ];
        match self {
            Ink::Default => None,
            Ink::Rgb(r, g, b) => Some(Rgb(r, g, b)),
            Ink::Indexed(n @ 0..16) => {
                let (r, g, b) = NAMED[n as usize];
                Some(Rgb(r, g, b))
            }
            // a 6×6×6 cube, then 24 greys
            Ink::Indexed(n @ 16..232) => {
                let level = |i: u8| if i == 0 { 0 } else { 55 + 40 * i };
                let i = n - 16;
                Some(Rgb(level(i / 36), level(i / 6 % 6), level(i % 6)))
            }
            Ink::Indexed(n) => {
                let grey = 8 + 10 * (n - 232);
                Some(Rgb(grey, grey, grey))
            }
        }
    }
}

/// The page's own text and background colours, for the theme in use.
fn html_defaults() -> (Rgb, Rgb) {
    let back = if crate::style::theme() == crate::style::Theme::Light {
        Rgb(253, 250, 252)
    } else {
        Rgb(24, 20, 23)
    };
    (crate::style::shown(crate::palette::TEXT), back)
}

/// What a cell looks like on a page: its colours where they aren't the page's own, and the
/// attributes CSS can draw.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Look {
    ink: Option<Rgb>,
    paper: Option<Rgb>,
    attrs: u8,
}

impl Look {
    /// The inline CSS for it, empty when it looks like the page's own text.
    fn css(&self) -> String {
        let mut rules = Vec::new();
        if let Some(ink) = self.ink {
            rules.push(format!("color:{}", css(ink)));
        }
        if let Some(paper) = self.paper {
            rules.push(format!("background:{}", css(paper)));
        }
        for (bit, rule) in [
            (BOLD, "font-weight:bold"),
            (ITALIC, "font-style:italic"),
            (UNDERLINE, "text-decoration:underline"),
        ] {
            if self.attrs & bit != 0 {
                rules.push(rule.to_string());
            }
        }
        // an inline background stops at the font's height, leaving a sliver of page between
        // rows; a block the height of the row fills it, as a terminal cell does
        if self.paper.is_some() {
            rules.push("display:inline-block;height:1.25em;vertical-align:top".to_string());
        }
        rules.join(";")
    }
}

/// A colour in CSS.
fn css(Rgb(r, g, b): Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Add a character to HTML text.
fn escape(c: char, out: &mut String) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        c => out.push(c),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Style {
    fg: Ink,
    bg: Ink,
    attrs: u8,
}

impl Style {
    /// Apply the parameters of one `ESC [ … m`.
    fn apply(&mut self, params: &str) {
        self.apply_bytes(params.as_bytes());
    }

    /// [`apply`](Style::apply) on the bytes between `ESC [` and `m`, as [`Frame::write`]
    /// finds them. A parameter that isn't a number counts as 0, as `str::parse` would have it.
    fn apply_bytes(&mut self, params: &[u8]) {
        fn number(p: &[u8]) -> u16 {
            let digits = p.strip_prefix(b"+").unwrap_or(p);
            if digits.is_empty() {
                return 0;
            }
            let mut n: u32 = 0;
            for &d in digits {
                if !d.is_ascii_digit() {
                    return 0;
                }
                n = n * 10 + u32::from(d - b'0');
                if n > u32::from(u16::MAX) {
                    return 0;
                }
            }
            n as u16
        }
        let mut it = params.split(|&b| b == b';').map(number);
        while let Some(p) = it.next() {
            match p {
                0 => *self = Style::default(),
                1 => self.attrs |= BOLD,
                2 => self.attrs |= DIM,
                3 => self.attrs |= ITALIC,
                4 => self.attrs |= UNDERLINE,
                5 => self.attrs |= BLINK,
                7 => self.attrs |= REVERSE,
                22 => self.attrs &= !(BOLD | DIM),
                23 => self.attrs &= !ITALIC,
                24 => self.attrs &= !UNDERLINE,
                25 => self.attrs &= !BLINK,
                27 => self.attrs &= !REVERSE,
                30..=37 => self.fg = Ink::Indexed((p - 30) as u8),
                90..=97 => self.fg = Ink::Indexed((p - 90 + 8) as u8),
                40..=47 => self.bg = Ink::Indexed((p - 40) as u8),
                100..=107 => self.bg = Ink::Indexed((p - 100 + 8) as u8),
                39 => self.fg = Ink::Default,
                49 => self.bg = Ink::Default,
                38 | 48 => {
                    let ink = match it.next() {
                        Some(5) => Ink::Indexed(it.next().unwrap_or(0) as u8),
                        Some(2) => Ink::Rgb(
                            it.next().unwrap_or(0) as u8,
                            it.next().unwrap_or(0) as u8,
                            it.next().unwrap_or(0) as u8,
                        ),
                        _ => Ink::Default,
                    };
                    if p == 38 { self.fg = ink } else { self.bg = ink }
                }
                _ => {}
            }
        }
    }

    /// The escape code that sets exactly this style from scratch.
    fn sgr(&self, out: &mut String) {
        out.push_str("\x1b[0");
        for (bit, code) in ATTR_CODES {
            if self.attrs & bit != 0 {
                out.push(';');
                push_number(out, code);
            }
        }
        // write straight into `out`: this runs on every style change of every row we send
        for (ink, layer) in [(self.fg, 38), (self.bg, 48)] {
            if ink != Ink::Default {
                out.push(';');
                ink.push_sgr(layer, out);
            }
        }
        out.push('m');
    }

    /// How this style looks on a page whose own colours are `fg` and `bg`.
    fn look(&self, fg: Rgb, bg: Rgb) -> Look {
        let (mut ink, mut paper) = (self.fg.rgb().unwrap_or(fg), self.bg.rgb().unwrap_or(bg));
        if self.attrs & REVERSE != 0 {
            (ink, paper) = (paper, ink);
        }
        if self.attrs & DIM != 0 {
            ink = crate::style::mix(ink, paper, 0.5);
        }
        Look {
            ink: (ink != fg).then_some(ink),
            paper: (paper != bg).then_some(paper),
            attrs: self.attrs & (BOLD | ITALIC | UNDERLINE),
        }
    }

    /// Whether a space in this style looks the same as an empty cell.
    fn blank(&self) -> bool {
        self.bg == Ink::Default && self.attrs & (UNDERLINE | REVERSE) == 0
    }
}

/// One cell. A wide character fills its own cell and puts `'\0'` in the one after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    ch: char,
    /// Characters that take no room of their own (combining accents) drawn on `ch`, `'\0'`
    /// where there are none.
    marks: [char; 2],
    style: Style,
}

impl Cell {
    fn new(ch: char, style: Style) -> Cell {
        Cell {
            ch,
            marks: ['\0'; 2],
            style,
        }
    }

    /// The character, with any marks on it.
    fn push_to(&self, out: &mut String) {
        self.push_ascii(out, crate::glyphs::ascii());
    }

    /// [`push_to`](Cell::push_to), told whether symbols are being drawn in ASCII.
    fn push_ascii(&self, out: &mut String, ascii: bool) {
        out.push(if ascii {
            crate::glyphs::ascii_for(self.ch).unwrap_or(self.ch)
        } else {
            self.ch
        });
        if self.marks[0] != '\0' {
            out.extend(self.marks.iter().filter(|&&m| m != '\0'));
        }
    }

    /// Draw `mark` on this cell's character, if there's room for it.
    fn mark(&mut self, mark: char) {
        if let Some(slot) = self.marks.iter_mut().find(|m| **m == '\0') {
            *slot = mark;
        }
    }
}

const EMPTY: Cell = Cell {
    ch: ' ',
    marks: ['\0'; 2],
    style: Style {
        fg: Ink::Default,
        bg: Ink::Default,
        attrs: 0,
    },
};

/// What one frame of an [`App`](super::App) looks like. [`App::view`](super::App::view)
/// is handed an empty one and fills it with [`render`](Frame::render).
///
/// ```
/// use tinsel::app::{Frame, Panel};
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut frame = Frame::new(20, 3);
/// frame.render(frame.area(), Panel::new("hi").body("hello"));
/// assert_eq!(frame.snapshot().plain(), "╭─ hi ─────────────╮\n│ hello            │\n╰──────────────────╯");
/// ```
#[derive(Clone, Debug)]
pub struct Frame {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    time: f64,
    ambient: f64,
    wants: Wants,
    cursor: Option<TerminalCursor>,
    cursor_color: Option<Rgb>,
    window_color: Option<Rgb>,
    background: Ink,
    #[cfg(feature = "image")]
    images: Vec<(Rect, crate::image::Image)>,
    /// Drawn below the prompt by [`run_inline`](super::run_inline) rather than on a screen of
    /// its own: rows are counted from where the app's rows begin, saved with `ESC 7`.
    pub(super) inline: bool,
}

/// Move the terminal's cursor to column `x` of row `y` of the app: on the screen, or below the
/// prompt counted from the spot saved as an inline app started.
fn goto(out: &mut String, y: usize, x: usize, inline: bool) {
    if !inline {
        match (y, x) {
            (0, 0) => out.push_str("\x1b[H"),
            _ => _ = write!(out, "\x1b[{};{}H", y + 1, x + 1),
        }
        return;
    }
    out.push_str("\x1b8");
    // CSI 0 B moves down one row, not zero
    if y > 0 {
        let _ = write!(out, "\x1b[{y}B");
    }
    let _ = write!(out, "\x1b[{}G", x + 1);
}

/// Where a frame shows the terminal's cursor, and how: from [`Frame::cursor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct TerminalCursor {
    /// The column, from 0 at the left.
    pub x: usize,
    /// The row, from 0 at the top.
    pub y: usize,
    /// Its shape.
    pub shape: CursorShape,
}

/// How the terminal's own cursor looks, when a frame shows it with
/// [`set_cursor`](Frame::set_cursor).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CursorShape {
    /// A solid block over the cell, for moving around.
    #[default]
    Block,
    /// A thin bar before the cell, for typing.
    Bar,
    /// A line under the cell, for replacing what's there.
    Underline,
}

impl CursorShape {
    /// The DECSCUSR code for this shape, steady rather than blinking.
    pub(crate) fn code(self) -> u8 {
        match self {
            CursorShape::Block => 2,
            CursorShape::Underline => 4,
            CursorShape::Bar => 6,
        }
    }
}

/// A style to draw with straight into a frame's cells, for widgets of your own: what
/// [`paint`](crate::paint), [`paint_on`](crate::paint_on) and [`bold`](crate::bold) would
/// make, without escape codes for the frame to read back. tinsel's own widgets draw with
/// these, and it's the quickest way to draw: give one to [`Frame::print_in`] or
/// [`Frame::put`], or build a line from several with [`Spans`].
///
/// A pen is worked out for the colour mode in use when it's made, so make them as you draw
/// rather than keeping them from one run to the next.
///
/// ```
/// use tinsel::app::{Frame, Pen};
/// use tinsel::palette;
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let mut frame = Frame::new(12, 1);
/// let title = Pen::fg(palette::ROSE).bold();
/// frame.print_in(frame.area(), 0, "deploys", title);
/// frame.put(10, 0, '✓', Pen::fg(palette::SAGE));
/// assert_eq!(frame.snapshot().plain(), "deploys   ✓");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pen(Style);

impl Pen {
    /// No style: text as given, keeping any escape codes it contains.
    pub const PLAIN: Pen = Pen(Style {
        fg: Ink::Default,
        bg: Ink::Default,
        attrs: 0,
    });

    /// Text in `rgb`.
    pub fn fg(rgb: Rgb) -> Pen {
        Pen(Style {
            fg: Ink::of(rgb),
            ..Style::default()
        })
    }

    /// This, on a background of `rgb`.
    #[must_use]
    pub fn on(self, rgb: Rgb) -> Pen {
        Pen(Style {
            bg: Ink::of(rgb),
            ..self.0
        })
    }

    /// `style` with this pen's colours and bold put on, as the escape opening a painted
    /// string does.
    fn open(self, mut style: Style) -> Style {
        if self.0.fg != Ink::Default {
            style.fg = self.0.fg;
        }
        if self.0.bg != Ink::Default {
            style.bg = self.0.bg;
        }
        style.attrs |= self.0.attrs;
        style
    }

    /// `style` with what this pen put on taken off, as the escape closing a painted string
    /// does: the colours back to the terminal's, and bold off with dim.
    fn close(self, mut style: Style) -> Style {
        if self.0.fg != Ink::Default {
            style.fg = Ink::Default;
        }
        if self.0.bg != Ink::Default {
            style.bg = Ink::Default;
        }
        if self.0.attrs & BOLD != 0 {
            style.attrs &= !(BOLD | DIM);
        }
        style
    }

    /// This, bold.
    #[must_use]
    pub fn bold(self) -> Pen {
        self.with(BOLD)
    }

    /// This, dimmed.
    #[must_use]
    pub fn dim(self) -> Pen {
        self.with(DIM)
    }

    /// This, in italics.
    #[must_use]
    pub fn italic(self) -> Pen {
        self.with(ITALIC)
    }

    /// This, underlined.
    #[must_use]
    pub fn underline(self) -> Pen {
        self.with(UNDERLINE)
    }

    /// This, with its colours swapped.
    #[must_use]
    pub fn reverse(self) -> Pen {
        self.with(REVERSE)
    }

    /// This with an attribute on, unless there's no styling at all, as with `NO_COLOR`.
    fn with(self, attr: u8) -> Pen {
        if crate::style::color_mode() == crate::style::ColorMode::None {
            return self;
        }
        Pen(Style {
            attrs: self.0.attrs | attr,
            ..self.0
        })
    }
}

/// What [`Frame::write_in`] did: how many columns it took, whether all the text fit, and the
/// style its escapes left it in.
struct Written {
    cols: usize,
    whole: bool,
    style: Style,
}

/// Pieces of a line, each in a [`Pen`] of its own, built up as a [`Line`](crate::Line) is
/// and drawn with [`Frame::print_spans`]. Text can be borrowed or owned.
///
/// ```
/// use tinsel::app::{Frame, Pen, Spans};
/// use tinsel::palette;
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let line = Spans::new()
///     .paint(palette::SAGE, "● ")
///     .push(Pen::fg(palette::TEXT).bold(), "api")
///     .paint(palette::MUTED, format!("  {} ms", 42));
/// let mut frame = Frame::new(14, 1);
/// frame.print_spans(frame.area(), 0, &line);
/// assert_eq!(frame.snapshot().plain(), "● api  42 ms");
/// assert_eq!(line.width(), 12);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Spans<'a> {
    pieces: Vec<(Pen, std::borrow::Cow<'a, str>)>,
    width: usize,
}

impl<'a> Spans<'a> {
    /// Nothing yet.
    pub fn new() -> Self {
        Spans::default()
    }

    /// Add text in a pen.
    #[must_use]
    pub fn push(mut self, pen: Pen, text: impl Into<std::borrow::Cow<'a, str>>) -> Self {
        let text = text.into();
        self.width += crate::text::width(&text);
        match self.pieces.last_mut() {
            // don't merge pieces containing escapes: joined, they could parse differently
            Some((last, piece)) if *last == pen && !piece.contains('\x1b') && !text.contains('\x1b') => {
                piece.to_mut().push_str(&text)
            }
            _ => self.pieces.push((pen, text)),
        }
        self
    }

    /// Without the whitespace it ends in, as `str::trim_end` would take it off the string of
    /// painted pieces: up to the first piece that ends in an escape, which is any in a pen.
    pub(crate) fn trim_end(mut self) -> Self {
        while let Some((pen, piece)) = self.pieces.last_mut() {
            if *pen != Pen::PLAIN {
                break;
            }
            let kept = piece.trim_end().len();
            self.width -= crate::text::width(&piece[kept..]);
            if kept > 0 {
                piece.to_mut().truncate(kept);
                break;
            }
            self.pieces.pop();
        }
        self
    }

    /// Add text in `rgb`, as [`Line::push`](crate::Line::push) does.
    #[must_use]
    pub fn paint(self, rgb: Rgb, text: impl Into<std::borrow::Cow<'a, str>>) -> Self {
        self.push(Pen::fg(rgb), text)
    }

    /// Add text that brings its own style, if any: something already painted, say.
    #[must_use]
    pub fn raw(self, text: impl Into<std::borrow::Cow<'a, str>>) -> Self {
        self.push(Pen::PLAIN, text)
    }

    /// Add another's pieces to the end of this.
    #[must_use]
    pub fn append(mut self, other: Spans<'a>) -> Self {
        for (pen, text) in other.pieces {
            self = self.push(pen, text);
        }
        self
    }

    /// How many columns it takes.
    pub fn width(&self) -> usize {
        self.width
    }
}

/// Writes cells for a terminal, keeping track of the style it's been left in, so a change of
/// style sends only what differs, and a run of blanks is erased rather than sent a space at a
/// time.
struct Sender {
    buf: String,
    /// `None` until the first style is sent, as nothing is known of the terminal's before.
    style: Option<Style>,
    ascii: bool,
    /// The row the cursor was last moved to, if it has been.
    row: Option<usize>,
    /// The screen has just been cleared, so blanks are already there to be stepped over.
    cleared: bool,
}

impl Sender {
    fn new(buf: String) -> Sender {
        Sender {
            buf,
            style: None,
            ascii: crate::glyphs::ascii(),
            row: None,
            cleared: false,
        }
    }

    /// Clear the screen, unstyled, so blanks needn't be sent.
    fn clear(&mut self) {
        self.buf.push_str("\x1b[0m\x1b[2J");
        self.style = Some(Style::default());
        self.cleared = true;
    }

    /// Move the cursor to column `x` of row `y`. The start of the row below the last one
    /// moved to is a `\r\n` away, as with wrapping off nothing written leaves its row.
    fn goto(&mut self, y: usize, x: usize, inline: bool) {
        if x == 0 && y > 0 && self.row == Some(y - 1) {
            self.buf.push_str("\r\n");
        } else {
            goto(&mut self.buf, y, x, inline);
        }
        self.row = Some(y);
    }

    /// Change the terminal's style to `to`.
    fn restyle(&mut self, to: Style) {
        let Some(from) = self.style else {
            to.sgr(&mut self.buf);
            self.style = Some(to);
            return;
        };
        if from == to {
            return;
        }
        // send only what changed, or reset and send everything if that's shorter
        let start = self.buf.len();
        self.buf.push_str("\x1b[");
        let mut first = true;
        let mut param = |buf: &mut String, n: u8| {
            if !first {
                buf.push(';');
            }
            first = false;
            push_number(buf, n);
        };
        let mut add = to.attrs & !from.attrs;
        let gone = from.attrs & !to.attrs;
        if gone & (BOLD | DIM) != 0 {
            param(&mut self.buf, 22);
            add |= to.attrs & (BOLD | DIM);
        }
        for (bit, code) in [(ITALIC, 23), (UNDERLINE, 24), (BLINK, 25), (REVERSE, 27)] {
            if gone & bit != 0 {
                param(&mut self.buf, code);
            }
        }
        for (bit, code) in ATTR_CODES {
            if add & bit != 0 {
                param(&mut self.buf, code);
            }
        }
        if from.fg != to.fg {
            if !first {
                self.buf.push(';');
            }
            first = false;
            to.fg.push_sgr(38, &mut self.buf);
        }
        if from.bg != to.bg {
            if !first {
                self.buf.push(';');
            }
            to.bg.push_sgr(48, &mut self.buf);
        }
        self.buf.push('m');
        // resetting can only win when something has to be turned off
        if gone != 0 || (to.fg == Ink::Default && from.fg != to.fg) || (to.bg == Ink::Default && from.bg != to.bg) {
            let changes = self.buf.len();
            to.sgr(&mut self.buf);
            if self.buf.len() - changes < changes - start {
                self.buf.replace_range(start..changes, "");
            } else {
                self.buf.truncate(changes);
            }
        }
        self.style = Some(to);
    }

    /// Leave the terminal with no background, for erasing.
    fn unshaded(&mut self) {
        match self.style {
            Some(s) if s.bg == Ink::Default && s.attrs & REVERSE == 0 => {}
            Some(s) => self.restyle(Style {
                bg: Ink::Default,
                attrs: s.attrs & !REVERSE,
                ..s
            }),
            None => self.restyle(Style::default()),
        }
    }

    /// Send `cells` from where the cursor is. `last` says nothing follows them on the row, so
    /// the cursor needn't be moved past blanks at their end.
    fn cells(&mut self, cells: &[Cell], last: bool) {
        let mut i = 0;
        while i < cells.len() {
            let cell = &cells[i];
            if cell.ch == '\0' {
                i += 1;
                continue;
            }
            let plain = |c: &Cell| c.ch == ' ' && c.marks[0] == '\0' && c.style.blank();
            if plain(cell) {
                let run = cells[i..].iter().take_while(|c| plain(c)).count();
                let to_end = last && i + run == cells.len();
                if self.cleared {
                    if to_end {
                        break;
                    }
                    if run > 3 + digits(run) {
                        self.buf.push_str("\x1b[");
                        push_number(&mut self.buf, run);
                        self.buf.push('C');
                        i += run;
                        continue;
                    }
                }
                let cost = 3 + digits(run) + if to_end { 0 } else { 3 + digits(run) };
                if run > cost {
                    self.unshaded();
                    self.buf.push_str("\x1b[");
                    push_number(&mut self.buf, run);
                    self.buf.push('X');
                    if !to_end {
                        self.buf.push_str("\x1b[");
                        push_number(&mut self.buf, run);
                        self.buf.push('C');
                    }
                    i += run;
                    continue;
                }
            }
            // on a space only the background, underline and reverse are visible
            let unseen = cell.ch == ' '
                && cell.marks[0] == '\0'
                && self.style.is_some_and(|s| {
                    s.bg == cell.style.bg && (s.attrs | cell.style.attrs) & (UNDERLINE | REVERSE) == 0
                });
            if !unseen {
                self.restyle(cell.style);
            }
            cell.push_ascii(&mut self.buf, self.ascii);
            i += 1;
        }
    }
}

fn digits(n: usize) -> usize {
    n.checked_ilog10().map_or(1, |d| d as usize + 1)
}

/// Each attribute's bit and the SGR parameter that turns it on.
const ATTR_CODES: [(u8, u8); 6] = [
    (BOLD, 1),
    (DIM, 2),
    (ITALIC, 3),
    (UNDERLINE, 4),
    (BLINK, 5),
    (REVERSE, 7),
];

impl Frame {
    /// An empty frame `width` columns by `height` rows. Apps are given theirs; this is for
    /// tests and for drawing widgets on their own.
    pub fn new(width: usize, height: usize) -> Self {
        Frame {
            width,
            height,
            cells: vec![EMPTY; width * height],
            time: 0.0,
            ambient: 0.0,
            wants: Wants::default(),
            cursor: None,
            cursor_color: None,
            window_color: None,
            background: Ink::Default,
            #[cfg(feature = "image")]
            images: Vec::new(),
            inline: false,
        }
    }

    /// This frame emptied out as [`new`](Frame::new) would make it, keeping its cells'
    /// memory when the size is the same, so a running app needn't allocate every frame.
    pub(super) fn renew(self, width: usize, height: usize) -> Frame {
        if (self.width, self.height) != (width, height) {
            return Frame::new(width, height);
        }
        let mut cells = self.cells;
        cells.fill(EMPTY);
        Frame {
            width,
            height,
            cells,
            ..Frame::new(0, 0)
        }
    }

    /// Shows `image` in `area`, as big as fits without stretching it or making it bigger than
    /// it is, in the middle, if the terminal can show it at full resolution; see
    /// [`image::support`](crate::image::support). It sits above the text, so nothing should
    /// be drawn under it that's meant to be seen.
    #[cfg(feature = "image")]
    pub fn image(&mut self, area: Rect, image: &crate::image::Image) {
        self.images.push((area, image.clone()));
    }

    /// The images this frame shows, and the areas they were given.
    #[cfg(feature = "image")]
    pub fn images(&self) -> &[(Rect, crate::image::Image)] {
        &self.images
    }

    /// The frame as it is `seconds` after the app started, for testing anything animated.
    ///
    /// ```
    /// use tinsel::app::{Frame, Panel};
    ///
    /// let draw = |t| {
    ///     let mut frame = Frame::new(12, 3).at(t);
    ///     frame.render(frame.area(), Panel::new("hi").focused(true));
    ///     frame.snapshot()
    /// };
    /// assert_eq!(draw(0.0).plain(), draw(1.0).plain());   // the same text…
    /// ```
    #[must_use]
    pub fn at(mut self, seconds: f64) -> Self {
        self.time = seconds;
        self.ambient = seconds;
        self
    }

    /// The frame with its [ambient clock](Frame::ambient_time) reading `seconds`, whatever
    /// [`at`](Frame::at) set: for testing how ambient animation looks after time in the
    /// background, or holding it still while checking something else move.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let frame = Frame::new(4, 1).at(9.0).ambient_at(0.0);
    /// assert_eq!((frame.time(), frame.ambient_time()), (9.0, 0.0));
    /// ```
    #[must_use]
    pub fn ambient_at(mut self, seconds: f64) -> Self {
        self.ambient = seconds;
        self
    }

    /// The whole screen.
    pub fn area(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    /// Seconds since the app started, for anything animated: pass it to
    /// [`Spinner::frame`](crate::Spinner::frame), [`anim::shimmer`](crate::anim::shimmer) and friends.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Seconds on the ambient clock, for animation that only decorates (twinkling stars, a
    /// light running round a border): the app's clock, standing still while the terminal is
    /// in the background. Ambient animation pauses then, as [`animate_fps`](Frame::animate_fps)
    /// says, and this clock lets it carry on from where it was when focus comes back rather
    /// than jumping ahead. The same as [`time`](Frame::time) until focus first goes.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// assert_eq!(Frame::new(4, 1).at(2.5).ambient_time(), 2.5);
    /// ```
    pub fn ambient_time(&self) -> f64 {
        self.ambient
    }

    /// Ask for the next frame as soon as the app's [`fps`](super::App::fps) allows, because
    /// something is moving: a glide, a scroll, a dialog rising into place. Ask in every frame
    /// for as long as it moves; once a frame stops asking, the app waits for the next key.
    /// Motion carries on while the terminal is in the background, so whatever is moving can
    /// finish.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(4, 1);
    /// assert!(!frame.wants_redraw());
    /// frame.animate();
    /// assert!(frame.wants_redraw());
    /// ```
    pub fn animate(&mut self) {
        self.wants.animate();
    }

    /// Ask for another frame `fps` times a second, for ambient animation: something that
    /// drifts or twinkles while nothing else happens, which needn't be as smooth as motion.
    /// It pauses while the terminal reports it's in the background
    /// ([`Event::Focus`](super::Event::Focus)) and carries on when focus comes back; time it
    /// with [`ambient_time`](Frame::ambient_time) so it doesn't jump then. The fastest rate
    /// asked for in a frame wins, and it's never faster than the app's
    /// [`fps`](super::App::fps).
    pub fn animate_fps(&mut self, fps: u32) {
        self.wants.animate_fps(fps);
    }

    /// The old name for [`animate_fps`](Frame::animate_fps).
    #[deprecated(since = "1.4.0", note = "renamed to animate_fps")]
    pub fn animate_at(&mut self, fps: u32) {
        self.animate_fps(fps)
    }

    /// Ask to be drawn again `seconds` from this frame's [`time`](Frame::time), whether
    /// anything happens or not: for something that changes on its own, like a countdown.
    /// Unlike [`animate_fps`](Frame::animate_fps), it comes even while the terminal is in the
    /// background. The earliest moment asked for in a frame wins.
    pub fn redraw_in(&mut self, seconds: f64) {
        self.wants.redraw_at(self.time + seconds.max(0.0));
    }

    /// Ask to be drawn again at `seconds` on the app's clock (the clock of
    /// [`time`](Frame::time)), whether anything happens or not: a clock on the screen asks
    /// for the start of the next minute. Like [`redraw_in`](Frame::redraw_in), it comes even
    /// while the terminal is in the background.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(5, 1).at(61.5);
    /// // the next whole minute
    /// frame.redraw_at((frame.time() / 60.0).floor() * 60.0 + 60.0);
    /// assert!(frame.wants_redraw());
    /// ```
    pub fn redraw_at(&mut self, seconds: f64) {
        self.wants.redraw_at(seconds);
    }

    /// Whether anything drawn in this frame asked for another one, with
    /// [`animate`](Frame::animate), [`animate_fps`](Frame::animate_fps),
    /// [`redraw_in`](Frame::redraw_in) or [`redraw_at`](Frame::redraw_at): for tests that
    /// check an app rests when nothing changes.
    pub fn wants_redraw(&self) -> bool {
        self.wants.any()
    }

    /// What this frame asked of the frames after it.
    pub(crate) fn wants(&self) -> Wants {
        self.wants
    }

    /// Draw a widget into part of the screen. Anything that doesn't fit is cut off.
    pub fn render(&mut self, area: Rect, widget: impl Widget) {
        widget.render(area.intersect(self.area()), self);
    }

    /// Write one line of styled text into row `row` of `area`, cut off at its right edge.
    /// Returns how many columns it took.
    pub fn print(&mut self, area: Rect, row: usize, text: &str) -> usize {
        let area = area.intersect(self.area());
        if row >= area.height {
            return 0;
        }
        self.write(area.x, area.y + row, area.x + area.width, text, 0)
    }

    /// Like [`print`](Frame::print), with the text's first `skip` columns left off: for
    /// anything scrolled sideways. Half of a wide character left showing is a space.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(6, 1);
    /// frame.print_from(frame.area(), 0, "a long line", 2);
    /// assert_eq!(frame.snapshot().plain(), "long l");
    /// ```
    pub fn print_from(&mut self, area: Rect, row: usize, text: &str, skip: usize) -> usize {
        let area = area.intersect(self.area());
        if row >= area.height {
            return 0;
        }
        self.write(area.x, area.y + row, area.x + area.width, text, skip)
    }

    /// Like [`print`](Frame::print), against the right edge of `area` instead of the left.
    /// Text too wide for it loses its start, so its end still meets the edge. Returns how
    /// many columns it took.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(10, 1);
    /// frame.print_right(frame.area(), 0, "12:04");
    /// assert_eq!(frame.snapshot().plain(), "     12:04");
    /// ```
    pub fn print_right(&mut self, area: Rect, row: usize, text: &str) -> usize {
        let area = area.intersect(self.area());
        let w = crate::text::width(text);
        let fits = w.min(area.width);
        let at = Rect::new(area.x + area.width - fits, area.y, fits, area.height);
        self.print_from(at, row, text, w - fits)
    }

    /// Like [`print`](Frame::print), in the middle of `area`'s row, a column nearer the left
    /// when it can't be exactly. Text too wide for it is cut off at the right. Returns how
    /// many columns it took.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(9, 1);
    /// frame.print_center(frame.area(), 0, "tvim");
    /// assert_eq!(frame.snapshot().plain(), "  tvim");
    /// ```
    pub fn print_center(&mut self, area: Rect, row: usize, text: &str) -> usize {
        let area = area.intersect(self.area());
        let w = crate::text::width(text).min(area.width);
        let at = Rect::new(area.x + (area.width - w) / 2, area.y, w, area.height);
        self.print(at, row, text)
    }

    /// [`print`](Frame::print) for [`Spans`]: each piece in its own pen, without escape codes
    /// to write and read back. Returns how many columns it took.
    pub fn print_spans(&mut self, area: Rect, row: usize, spans: &Spans<'_>) -> usize {
        self.print_spans_from(area, row, spans, 0)
    }

    /// [`print_from`](Frame::print_from) for [`Spans`]: the first `skip` columns left out,
    /// for scrolling sideways.
    pub fn print_spans_from(&mut self, area: Rect, row: usize, spans: &Spans<'_>, mut skip: usize) -> usize {
        let area = area.intersect(self.area());
        if row >= area.height {
            return 0;
        }
        let (y, end) = (area.y + row, area.x + area.width);
        let mut x = area.x;
        // behave like one concatenated string: a style left open by one piece carries on
        let mut style = Style::default();
        for (pen, text) in &spans.pieces {
            let written = self.write_in(x, y, end, text, &mut skip, pen.open(style));
            x += written.cols;
            // stop at the first character that doesn't fit
            if !written.whole {
                break;
            }
            style = pen.close(written.style);
        }
        x - area.x
    }

    /// [`print`](Frame::print) of `text` in `pen`: quicker than printing it painted, as
    /// there are no escape codes to read back. Returns how many columns it took.
    pub fn print_in(&mut self, area: Rect, row: usize, text: &str, pen: Pen) -> usize {
        let area = area.intersect(self.area());
        if row >= area.height {
            return 0;
        }
        self.write_in(area.x, area.y + row, area.x + area.width, text, &mut 0, pen.0)
            .cols
    }

    /// One character in `pen` at column `x` of row `y`, for widgets drawn a cell at a time.
    /// A wide character takes the cell after it too; off the frame, nothing's drawn.
    pub fn put(&mut self, x: usize, y: usize, ch: char, pen: Pen) {
        let width = crate::text::char_width(ch).max(1);
        self.print_in(Rect::new(x, y, width, 1), 0, ch.encode_utf8(&mut [0; 4]), pen);
    }

    /// Write each line of a block into `area`, one per row, from the top.
    pub fn lines(&mut self, area: Rect, block: &Block) {
        for (row, line) in block.lines().iter().take(area.height).enumerate() {
            self.print(area, row, line);
        }
    }

    /// Show the terminal's cursor at column `x` of row `y`, counted from 0 at the top left, in
    /// the given shape. Frames hide it unless this is called, or if the place is off the screen.
    ///
    /// ```
    /// use tinsel::app::{CursorShape, Frame};
    ///
    /// let mut frame = Frame::new(10, 2);
    /// frame.set_cursor(3, 1, CursorShape::Bar);
    /// let at = frame.cursor().unwrap();
    /// assert_eq!((at.x, at.y, at.shape), (3, 1, CursorShape::Bar));
    /// frame.set_cursor(10, 1, CursorShape::Bar);
    /// assert_eq!(frame.cursor(), None);
    /// ```
    pub fn set_cursor(&mut self, x: usize, y: usize, shape: CursorShape) {
        self.cursor = (x < self.width && y < self.height).then_some(TerminalCursor { x, y, shape });
    }

    /// Where the terminal's cursor shows, and how, if [`set_cursor`](Frame::set_cursor) put
    /// it on the screen.
    pub fn cursor(&self) -> Option<TerminalCursor> {
        self.cursor
    }

    /// Blank out part of the screen, so whatever's drawn there next sits on nothing (or on
    /// the frame's [`background`](Frame::set_background), if it has one).
    pub fn clear(&mut self, area: Rect) {
        let mut cell = EMPTY;
        cell.style.bg = self.background;
        self.fill(area, cell);
    }

    /// Paint the whole frame in this colour instead of the terminal's. Tinted cells keep their
    /// tint, [`clear`](Frame::clear) goes back to it and [`fade`](Frame::fade) fades towards it.
    /// The terminal's window padding around the frame takes it too, as
    /// [`set_window_color`](Frame::set_window_color) would, unless that says otherwise.
    /// Call it first in [`App::view`](super::App::view). Without colour it does nothing.
    ///
    /// ```
    /// use tinsel::Rgb;
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(4, 1);
    /// frame.set_background(Rgb(30, 20, 30));
    /// assert_eq!(frame.background().is_some(), tinsel::color_mode() != tinsel::ColorMode::None);
    /// ```
    pub fn set_background(&mut self, rgb: Rgb) {
        if crate::style::color_mode() == crate::style::ColorMode::None {
            return;
        }
        let mut style = Style::default();
        style.apply(&crate::style::sgr(rgb, 48));
        self.background = style.bg;
        self.window_color.get_or_insert(crate::style::shown(rgb));
        for cell in &mut self.cells {
            if cell.style.bg == Ink::Default {
                cell.style.bg = style.bg;
            }
        }
    }

    /// The colour [`set_background`](Frame::set_background) painted the frame, as drawn.
    pub fn background(&self) -> Option<Rgb> {
        self.background.rgb()
    }

    /// Colour the terminal's cursor, where the terminal allows it. It goes back to the
    /// terminal's own when the app ends.
    ///
    /// ```
    /// use tinsel::Rgb;
    /// use tinsel::app::{CursorShape, Frame};
    ///
    /// let mut frame = Frame::new(4, 1);
    /// frame.set_cursor(0, 0, CursorShape::Bar);
    /// frame.set_cursor_color(Rgb(140, 200, 160));
    /// ```
    pub fn set_cursor_color(&mut self, rgb: Rgb) {
        self.cursor_color = Some(crate::style::shown(rgb));
    }

    /// Colour the terminal's own background, where the terminal allows it: what shows in its
    /// window padding around the frame, so bars at the edges can run into it. It's sent again
    /// shortly after the app starts and whenever the terminal regains focus, for terminals
    /// that lose it, and goes back to the terminal's own when the app ends.
    ///
    /// ```
    /// use tinsel::Rgb;
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(4, 1);
    /// frame.set_window_color(Rgb(30, 20, 30));
    /// ```
    pub fn set_window_color(&mut self, rgb: Rgb) {
        if crate::style::color_mode() != crate::style::ColorMode::None {
            self.window_color = Some(crate::style::shown(rgb));
        }
    }

    /// Let the terminal's own background show behind part of the screen, keeping whatever's
    /// written there: for an edge that should meet the terminal's window padding, which is
    /// drawn in that colour and not the frame's [`background`](Frame::set_background).
    ///
    /// ```
    /// use tinsel::Rgb;
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(4, 1);
    /// frame.set_background(Rgb(30, 20, 30));
    /// frame.transparent(frame.area());
    /// frame.print(frame.area(), 0, "edge");
    /// assert_eq!(frame.snapshot().plain(), "edge");
    /// ```
    pub fn transparent(&mut self, area: Rect) {
        let area = area.intersect(self.area());
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                self.cells[y * self.width + x].style.bg = Ink::Default;
            }
        }
    }

    /// Paint the cells behind part of the screen, keeping whatever's written there.
    pub fn tint(&mut self, area: Rect, bg: Rgb) {
        if crate::style::color_mode() == crate::style::ColorMode::None {
            return;
        }
        let mut style = Style::default();
        style.apply(&crate::style::sgr(bg, 48));
        let area = area.intersect(self.area());
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                self.cells[y * self.width + x].style.bg = style.bg;
            }
        }
    }

    /// Fade part of the screen into the background, so whatever's drawn on top of it (a
    /// [`Modal`](super::Modal), say) stands out, by mixing every colour towards the
    /// background; [`dim`](crate::dim) is the terminal's own faint text instead. Without
    /// colour it's left as it is.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(10, 1);
    /// frame.print(frame.area(), 0, "behind");
    /// frame.fade(frame.area());
    /// assert_eq!(frame.snapshot().plain(), "behind");
    /// ```
    pub fn fade(&mut self, area: Rect) {
        self.fade_by(area, 1.0);
    }

    /// Like [`fade`](Frame::fade), as far as `amount` says: 0 leaves it alone and 1 is the
    /// same as `fade`. For something that's only a little out of the way, or a fade.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(10, 1);
    /// frame.print(frame.area(), 0, "aside");
    /// frame.fade_by(frame.area(), 0.3);
    /// assert_eq!(frame.snapshot().plain(), "aside");
    /// ```
    pub fn fade_by(&mut self, area: Rect, amount: f32) {
        let amount = amount.clamp(0.0, 1.0);
        if crate::style::color_mode() == crate::style::ColorMode::None || amount == 0.0 {
            return;
        }
        let back = match (self.background.rgb(), crate::style::theme()) {
            (Some(Rgb(r, g, b)), _) => [r as f32, g as f32, b as f32],
            (None, crate::style::Theme::Light) => [255.0; 3],
            (None, crate::style::Theme::Dark) => [0.0; 3],
        };
        let fade = |ink: Ink, keep: f32| match ink {
            Ink::Rgb(r, g, b) => {
                let f = |c: u8, to: f32| (c as f32 * keep + to * (1.0 - keep)).round() as u8;
                Ink::Rgb(f(r, back[0]), f(g, back[1]), f(b, back[2]))
            }
            other => other,
        };
        let area = area.intersect(self.area());
        for y in area.y..area.y + area.height {
            for cell in &mut self.cells[y * self.width + area.x..y * self.width + area.x + area.width] {
                let s = &mut cell.style;
                // fade the default colour by blending tinsel's text colour. Palette colours fade with
                // SGR 2 (dim), which bold cancels, so faded text drops bold
                match s.fg {
                    Ink::Default => {
                        let Rgb(r, g, b) = crate::style::shown(crate::style::palette::TEXT);
                        s.fg = Ink::Rgb(r, g, b);
                    }
                    Ink::Indexed(_) => s.attrs |= DIM,
                    Ink::Rgb(..) => {}
                }
                s.attrs &= !BOLD;
                s.fg = fade(s.fg, 1.0 - 0.6 * amount);
                s.bg = fade(s.bg, 1.0 - 0.5 * amount);
            }
        }
    }

    /// The soft shadow a box at `of` casts, below it and to its right, as a
    /// [`Modal`](super::Modal) has: what's there stays, faded, rather than being blanked out.
    /// On a dark background that's all (a block of near-black over the terminal's own
    /// background reads as a hole, not a shadow); on a light one the cells also turn a pale
    /// grey, which is what a shadow on paper looks like.
    ///
    /// ```
    /// use tinsel::app::{Frame, Rect};
    ///
    /// tinsel::set_color_mode(tinsel::ColorMode::None);
    /// let mut frame = Frame::new(10, 4);
    /// frame.print(frame.area(), 3, "under");
    /// frame.shadow(Rect::new(0, 0, 6, 3));
    /// assert_eq!(frame.snapshot().plain().lines().last(), Some("under"));
    /// ```
    pub fn shadow(&mut self, of: Rect) {
        self.shadow_by(of, 1.0);
    }

    /// [`shadow`](Frame::shadow), only as dark as `amount` says, for one fading in.
    pub(super) fn shadow_by(&mut self, of: Rect, amount: f32) {
        for under in [
            Rect::new(of.x + 2, of.y + of.height, of.width, 1),
            Rect::new(of.x + of.width, of.y + 1, 2, of.height),
        ] {
            let under = under.intersect(self.area());
            self.fade_by(under, amount);
            if amount >= 0.5 && crate::style::theme() == crate::style::Theme::Light {
                // on a light background, near-black turns into a pale grey
                self.tint(under, Rgb(8, 6, 7));
            }
        }
    }

    /// Draw a [`Modal`](super::Modal) over the whole screen and give back where what's
    /// inside it goes, so it can be drawn there: inside the border of a
    /// [`Panel`](super::Panel) it holds, say.
    ///
    /// ```
    /// use tinsel::app::{Frame, Modal, Panel, Rect};
    ///
    /// let mut frame = Frame::new(30, 10);
    /// let inner = frame.modal(&Modal::new(Panel::new("pick")).at(Rect::new(5, 2, 20, 6)));
    /// assert_eq!(inner, Rect::new(7, 3, 16, 4));
    /// frame.print(inner, 0, "› first");
    /// ```
    pub fn modal(&mut self, modal: &super::Modal<'_>) -> Rect {
        let screen = self.area();
        self.render(screen, modal);
        modal.inner_at(screen, self.time)
    }

    /// A line `width` columns long from column `x` of row `y`, in `color`. Where it meets
    /// or crosses a line already drawn (a panel's border, another rule) the two join up,
    /// `├` or `┼`, rather than one cutting the other.
    ///
    /// ```
    /// use tinsel::app::{Frame, Panel};
    ///
    /// tinsel::set_color_mode(tinsel::ColorMode::None);
    /// let mut frame = Frame::new(8, 4);
    /// frame.render(frame.area(), Panel::new(""));
    /// frame.hline(0, 2, 8, tinsel::palette::LINE);
    /// assert_eq!(frame.snapshot().plain().lines().nth(2), Some("├──────┤"));
    /// ```
    pub fn hline(&mut self, x: usize, y: usize, width: usize, color: Rgb) {
        for i in 0..width {
            let arms = match (i == 0, i + 1 == width) {
                (true, true) => LEFT | RIGHT,
                (true, false) => RIGHT,
                (false, true) => LEFT,
                (false, false) => LEFT | RIGHT,
            };
            self.join(x + i, y, arms, color);
        }
    }

    /// A line `height` rows tall from row `y` of column `x`, in `color`, joining up with
    /// lines already drawn as [`hline`](Frame::hline) does: a column rule drawn from one
    /// row rule to another meets them with `┬` and `┴`.
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// tinsel::set_color_mode(tinsel::ColorMode::None);
    /// let mut frame = Frame::new(5, 3);
    /// frame.hline(0, 0, 5, tinsel::palette::LINE);
    /// frame.hline(0, 2, 5, tinsel::palette::LINE);
    /// frame.vline(2, 0, 3, tinsel::palette::LINE);
    /// assert_eq!(frame.snapshot().plain(), "──┬──\n  │\n──┴──");
    /// ```
    pub fn vline(&mut self, x: usize, y: usize, height: usize, color: Rgb) {
        for i in 0..height {
            let arms = match (i == 0, i + 1 == height) {
                (true, true) => UP | DOWN,
                (true, false) => DOWN,
                (false, true) => UP,
                (false, false) => UP | DOWN,
            };
            self.join(x, y + i, arms, color);
        }
    }

    /// Draw a piece of line with these arms at a cell, joined to whatever line is there.
    fn join(&mut self, x: usize, y: usize, arms: u8, color: Rgb) {
        if x >= self.width || y >= self.height {
            return;
        }
        let there = arms_of(self.cells[y * self.width + x].ch);
        let glyph = joint(there | arms);
        self.print(
            Rect::new(x, y, 1, 1),
            0,
            &crate::style::paint(color, glyph.encode_utf8(&mut [0; 4])),
        );
    }

    /// [`fade`](Frame::fade) everything but `keep`, so it's what the eye goes to: a
    /// column of text while the rest of the screen falls away.
    ///
    /// ```
    /// use tinsel::app::{Frame, Rect};
    ///
    /// let mut frame = Frame::new(10, 3);
    /// frame.fade_outside(Rect::new(2, 1, 4, 1));
    /// ```
    pub fn fade_outside(&mut self, keep: Rect) {
        let all = self.area();
        let keep = keep.intersect(all);
        let below = keep.y + keep.height;
        let right = keep.x + keep.width;
        for r in [
            Rect::new(all.x, all.y, all.width, keep.y - all.y),
            Rect::new(all.x, below, all.width, all.height.saturating_sub(below)),
            Rect::new(all.x, keep.y, keep.x - all.x, keep.height),
            Rect::new(right, keep.y, all.width.saturating_sub(right), keep.height),
        ] {
            self.fade(r);
        }
    }

    fn fill(&mut self, area: Rect, cell: Cell) {
        let area = area.intersect(self.area());
        if area.is_empty() {
            return;
        }
        for y in area.y..area.y + area.height {
            self.cells[y * self.width + area.x..y * self.width + area.x + area.width].fill(cell);
        }
    }

    /// Write `text` from column `x` of row `y`, stopping before column `end`, leaving off
    /// its first `skip` columns.
    fn write(&mut self, x: usize, y: usize, end: usize, text: &str, skip: usize) -> usize {
        self.write_in(x, y, end, text, &mut { skip }, Style::default()).cols
    }

    /// [`write`](Frame::write), starting in `style` rather than none, as if the text had been
    /// painted with it, and taking what it skips off `skip`.
    fn write_in(&mut self, x: usize, y: usize, end: usize, text: &str, skip: &mut usize, style: Style) -> Written {
        let row = y * self.width;
        let mut col = x;
        let mut style = style;
        let mut whole = true;
        let bytes = text.as_bytes();
        let mut i = 0;
        // the cell of the last character, so combining marks after it can attach to it
        let mut last: Option<usize> = None;
        while i < bytes.len() {
            let b = bytes[i];
            if b == 0x1b {
                i += 1;
                match bytes.get(i) {
                    Some(b'[') => {
                        i += 1;
                        let start = i;
                        while i < bytes.len() && !(b'@'..=b'~').contains(&bytes[i]) {
                            i += 1;
                        }
                        if bytes.get(i) == Some(&b'm') {
                            style.apply_bytes(&bytes[start..i]);
                        }
                        i += 1;
                    }
                    // OSC (hyperlinks): cells can't hold them, so drop them
                    Some(b']') => {
                        i += 1;
                        while i < bytes.len() {
                            let b = bytes[i];
                            i += 1;
                            if b == 0x07 {
                                break;
                            }
                            if b == 0x1b && bytes.get(i) == Some(&b'\\') {
                                i += 1;
                                break;
                            }
                        }
                    }
                    // any other escape: drop it along with the next whole character
                    Some(_) => i += text[i..].chars().next().map_or(1, char::len_utf8),
                    None => {}
                }
                continue;
            }
            // fast path: ASCII needs no UTF-8 decoding or width lookup
            let (c, w) = if b < 0x80 {
                i += 1;
                match b {
                    b'\t' => (' ', 1),
                    0x20..0x7f => (b as char, 1),
                    _ => continue,
                }
            } else {
                let c = text[i..].chars().next().unwrap_or('\0');
                i += c.len_utf8();
                if c.is_control() {
                    continue;
                }
                (c, char_width(c))
            };
            if w == 0 {
                // ZWJ and the emoji variation selector make terminals draw wider than the cells we
                // reserved, so leave them out
                if !matches!(c, '\u{200D}' | '\u{FE0F}') {
                    if let Some(at) = last {
                        self.cells[at].mark(c);
                    }
                }
                continue;
            }
            last = None;
            if *skip > 0 {
                // a wide character half scrolled off: show a space for the visible half
                if w > *skip && col < end {
                    let style = self.over(row + col, style);
                    self.put_cell(row, col, Cell::new(' ', style));
                    col += 1;
                }
                *skip = skip.saturating_sub(w);
                continue;
            }
            if col + w > end {
                whole = false;
                break;
            }
            let style = self.over(row + col, style);
            self.put_cell(row, col, Cell::new(c, style));
            if w == 2 {
                self.put_cell(row, col + 1, Cell::new('\0', style));
            }
            last = Some(row + col);
            col += w;
        }
        Written {
            cols: col - x,
            whole,
            style,
        }
    }

    /// Text with no background of its own shows whatever's behind it, such as a tint.
    fn over(&self, at: usize, mut style: Style) -> Style {
        if style.bg == Ink::Default {
            style.bg = self.cells[at].style.bg;
        }
        style
    }

    /// Set one cell, tidying up any wide character it cuts in half.
    fn put_cell(&mut self, row: usize, col: usize, cell: Cell) {
        let old = self.cells[row + col];
        if old.ch == '\0' && col > 0 {
            let left = &mut self.cells[row + col - 1];
            *left = Cell::new(' ', left.style);
        }
        // this applies even if the new cell is a wide character's tail: the old character's
        // tail is one cell further on and would be orphaned
        if char_width(old.ch) == 2 && col + 1 < self.width {
            self.cells[row + col + 1].ch = ' ';
        }
        self.cells[row + col] = cell;
    }

    /// Row `y` as a styled string, without trailing blanks.
    fn row_text(&self, y: usize) -> String {
        let mut out = String::new();
        self.push_row(y, &mut out);
        out
    }

    /// [`row_text`](Frame::row_text), added to `out`.
    fn push_row(&self, y: usize, out: &mut String) {
        let row = &self.cells[y * self.width..(y + 1) * self.width];
        let end = row
            .iter()
            .rposition(|c| !(c.ch == ' ' && c.style.blank()))
            .map_or(0, |i| i + 1);
        let mut style = Style::default();
        for cell in &row[..end] {
            if cell.ch == '\0' {
                continue;
            }
            if cell.style != style {
                cell.style.sgr(out);
                style = cell.style;
            }
            cell.push_to(out);
        }
        if style != Style::default() {
            out.push_str("\x1b[0m");
        }
    }

    /// The frame as text, a line per row, trailing blanks trimmed. `.plain()` it in tests.
    pub fn snapshot(&self) -> Block {
        (0..self.height).map(|y| self.row_text(y)).collect()
    }

    /// The frame as a web page that looks just like the terminal: a `<pre>` on the frame's
    /// [`background`](Frame::background), or tinsel's for the [`theme`](crate::theme) in use
    /// when it has none, and each run of cells in the same
    /// style a `<span>` with its colours and its bold, dim, italic, underline or reverse. For
    /// screenshots in a README, or to see how something looks without a terminal. The colours
    /// are the ones the frame was drawn with, so draw it in colour (see
    /// [`set_color_mode`](crate::set_color_mode)) to see them. [`html_pre`](Frame::html_pre)
    /// is just the `<pre>`, to put in a page of your own.
    ///
    /// It keeps to the grid a terminal does, in any monospace font: lines and blocks
    /// (`─│╭╮├┼━▁▄█░`) are drawn rather than left to the font, so they join across cells and
    /// rows, and other symbols a font may lack, like a spinner's `✧`, are each held to their
    /// cell, so one borrowed from another font can't push the rest of its row along. The
    /// characters stay in the page, so copying it gives the text back.
    ///
    /// ```
    /// use tinsel::app::{Frame, Panel};
    ///
    /// let mut frame = Frame::new(20, 3);
    /// frame.render(frame.area(), Panel::new("hi").body("1 < 2"));
    /// let page = frame.html();
    /// assert!(page.starts_with("<!DOCTYPE html>") && page.contains("1 &lt; 2"));
    /// // std::fs::write("screenshot.html", page)?;
    /// ```
    pub fn html(&self) -> String {
        let (_, bg) = self.html_colors();
        format!(
            "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>tinsel</title>\n</head>\n\
             <body style=\"margin:0;padding:16px;background:{}\">\n{}\n</body>\n</html>\n",
            css(bg),
            self.html_pre()
        )
    }

    /// The frame as a `<pre>` element, styled inline so it can go anywhere in a page. See
    /// [`html`](Frame::html).
    ///
    /// ```
    /// use tinsel::app::Frame;
    ///
    /// let mut frame = Frame::new(4, 1);
    /// frame.print(frame.area(), 0, "a&b");
    /// let pre = frame.html_pre();
    /// assert!(pre.starts_with("<pre style=") && pre.ends_with("a&amp;b </pre>"));
    /// ```
    pub fn html_pre(&self) -> String {
        let (fg, bg) = self.html_colors();
        let mut out = format!(
            "<pre style=\"margin:0;padding:8px 12px;display:inline-block;color:{};background:{};\
             font-family:ui-monospace,monospace;font-size:14px;line-height:1.25\">",
            css(fg),
            css(bg)
        );
        for y in 0..self.height {
            if y > 0 {
                out.push('\n');
            }
            let row = &self.cells[y * self.width..(y + 1) * self.width];
            // runs of cells that look the same
            let mut runs: Vec<(Look, String)> = Vec::new();
            let cells: Vec<&Cell> = row.iter().filter(|c| c.ch != '\0').collect();
            let mut i = 0;
            while i < cells.len() {
                let cell = cells[i];
                let look = cell.style.look(fg, bg);
                let mut text = String::new();
                let mut taken = 1;
                // browsers lay text out as a line, not a grid, so a fallback glyph from a font with
                // different widths would shift the rest of the row. Draw box and block characters as
                // shapes instead, and pin anything beyond Latin to its cell
                if let Some(shape) = super::glyphs::shape(cell.ch) {
                    // a horizontal line or block spanning several cells is drawn as one shape
                    let same = cells[i..]
                        .iter()
                        .take_while(|c| c.ch == cell.ch && c.style.look(fg, bg) == look)
                        .count();
                    taken = super::glyphs::run(cell.ch, same);
                    text = super::glyphs::drawn(cell.ch, &shape, taken);
                } else {
                    escape(cell.ch, &mut text);
                    for &mark in cell.marks.iter().filter(|&&m| m != '\0') {
                        escape(mark, &mut text);
                    }
                    let cols = char_width(cell.ch);
                    if cols == 2 || super::glyphs::boxed(cell.ch) {
                        text = super::glyphs::boxed_cell(&text, cols);
                    }
                }
                i += taken;
                // a space without underline only shows its background, so it can join any run with
                // the same background
                let space = cell.ch == ' ' && look.attrs & UNDERLINE == 0;
                match runs.last_mut() {
                    Some((last, run))
                        if *last == look || (space && last.paper == look.paper && last.attrs & UNDERLINE == 0) =>
                    {
                        run.push_str(&text)
                    }
                    _ if space => runs.push((
                        Look {
                            paper: look.paper,
                            ..Look::default()
                        },
                        text,
                    )),
                    _ => runs.push((look, text)),
                }
            }
            for (look, text) in runs {
                match look.css() {
                    css if css.is_empty() => out.push_str(&text),
                    css => out.push_str(&format!("<span style=\"{css}\">{text}</span>")),
                }
            }
        }
        out.push_str("</pre>");
        out
    }

    /// The page's text and background: the frame's own background when it has one, so the
    /// page around and between its cells matches it.
    fn html_colors(&self) -> (Rgb, Rgb) {
        let (fg, bg) = html_defaults();
        (fg, self.background().unwrap_or(bg))
    }

    /// What to send the terminal to turn `prev` (if it's the same size) into this frame.
    pub(crate) fn diff(&self, prev: Option<&Frame>) -> String {
        let prev = prev.filter(|p| p.width == self.width && p.height == self.height);
        let mut out = Sender::new(String::new());
        if self.width == 0 {
            return out.buf;
        }
        // a fresh screen is cleared first (except an inline app's rows), then sent one style
        // at a time when that's shorter than row by row
        if prev.is_none() && !self.inline {
            out.clear();
            let mut by_style = Sender::new(String::new());
            by_style.style = out.style;
            by_style.cleared = true;
            self.send_by_style(&mut by_style);
            let start = out.buf.len();
            for y in 0..self.height {
                self.send_whole_row(y, &mut out);
            }
            if by_style.buf.len() < out.buf.len() - start {
                out.buf.truncate(start);
                out.buf.push_str(&by_style.buf);
                out.style = by_style.style;
            }
            if out.style.is_some_and(|s| s != Style::default()) {
                out.buf.push_str("\x1b[0m");
            }
            return out.buf;
        }
        let mut whole = Sender::new(String::new());
        for y in 0..self.height {
            let span = y * self.width..(y + 1) * self.width;
            let Some(prev) = prev else {
                self.send_whole_row(y, &mut out);
                continue;
            };
            if prev.cells[span.clone()] == self.cells[span.clone()] {
                continue;
            }
            // send just the changed cells, unless rewriting the whole row is shorter
            let start = out.buf.len();
            whole.buf.clear();
            whole.style = out.style;
            whole.row = out.row;
            self.send_changes(y, &prev.cells[span], &mut out);
            self.send_whole_row(y, &mut whole);
            if whole.buf.len() <= out.buf.len() - start {
                out.buf.truncate(start);
                out.buf.push_str(&whole.buf);
                out.style = whole.style;
                out.row = whole.row;
            }
        }
        // reset so whatever comes next (like the prompt under an inline app) starts unstyled
        if out.style.is_some_and(|s| s != Style::default()) {
            out.buf.push_str("\x1b[0m");
        }
        out.buf
    }

    /// [`diff`](Frame::diff), for bench/ to time against other crates without a terminal.
    #[cfg(tinsel_bench)]
    #[doc(hidden)]
    pub fn bench_diff(&self, prev: Option<&Frame>) -> String {
        self.diff(prev)
    }

    /// [`renew`](Frame::renew), for bench/ to reuse frames as an app's loop does.
    #[cfg(tinsel_bench)]
    #[doc(hidden)]
    pub fn bench_renew(self, width: usize, height: usize) -> Frame {
        self.renew(width, height)
    }

    /// Row `y` from its first column, the blanks it ends in erased.
    fn send_whole_row(&self, y: usize, out: &mut Sender) {
        let row = &self.cells[y * self.width..(y + 1) * self.width];
        let end = row
            .iter()
            .rposition(|c| !(c.ch == ' ' && c.style.blank()))
            .map_or(0, |i| i + 1);
        if out.cleared && end == 0 {
            return;
        }
        out.goto(y, 0, self.inline);
        out.cells(&row[..end], end == row.len());
        // with autowrap off, a full row leaves the cursor on its last cell, and erasing to
        // end of line would wipe that cell
        if end < row.len() && !out.cleared {
            out.unshaded();
            out.buf.push_str("\x1b[K");
        }
    }

    /// Every cell that isn't blank onto a cleared screen, a style at a time rather than a row
    /// at a time: all of one style, moving the cursor over whatever isn't, then the next. A
    /// screen whose borders, text and highlights take turns along every row changes style a
    /// few times a row that way, and each change costs more than a move.
    fn send_by_style(&self, out: &mut Sender) {
        // gaps of up to this many spaces within one style are written rather than skipped
        const GAP: usize = 3;
        let plain = |c: &Cell| c.ch == ' ' && c.marks[0] == '\0' && c.style.blank();
        let mut styles: Vec<Style> = Vec::new();
        // (index into `styles`, row, start column, end column)
        let mut runs: Vec<(usize, usize, usize, usize)> = Vec::new();
        for y in 0..self.height {
            let row = &self.cells[y * self.width..(y + 1) * self.width];
            let mut x = 0;
            while x < row.len() {
                if plain(&row[x]) || row[x].ch == '\0' {
                    x += 1;
                    continue;
                }
                let style = row[x].style;
                let start = x;
                let mut end = x + 1;
                loop {
                    while end < row.len() && (row[end].ch == '\0' || row[end].style == style && !plain(&row[end])) {
                        end += 1;
                    }
                    // a space only counts as this style's when the style has no background
                    if !style.blank() {
                        break;
                    }
                    let gap = row[end..].iter().take(GAP + 1).take_while(|c| plain(c)).count();
                    if gap > GAP || end + gap >= row.len() || row[end + gap].style != style {
                        break;
                    }
                    end += gap;
                }
                let which = match styles.iter().rposition(|&s| s == style) {
                    Some(i) => i,
                    None => {
                        styles.push(style);
                        styles.len() - 1
                    }
                };
                runs.push((which, y, start, end));
                x = end;
            }
        }
        // in order of each style's first appearance, then top to bottom
        runs.sort_by_key(|r| r.0);
        // where the cursor is. After writing the last column it stays put, so its column is unknown
        let (mut at_row, mut at_x): (Option<usize>, Option<usize>) = (None, None);
        for (which, y, start, end) in runs {
            let jump = 4 + digits(y + 1) + digits(start + 1);
            let step = |n: usize| if n == 0 { 0 } else { 3 + digits(n) };
            match (at_row, at_x) {
                (Some(r), Some(x)) if r == y && start >= x && step(start - x) < jump => {
                    if start > x {
                        out.buf.push_str("\x1b[");
                        push_number(&mut out.buf, start - x);
                        out.buf.push('C');
                    }
                }
                (Some(r), _) if r < y && 2 * (y - r) + step(start) < jump => {
                    for _ in r..y {
                        out.buf.push_str("\r\n");
                    }
                    if start > 0 {
                        out.buf.push_str("\x1b[");
                        push_number(&mut out.buf, start);
                        out.buf.push('C');
                    }
                }
                _ => goto(&mut out.buf, y, start, false),
            }
            out.restyle(styles[which]);
            out.cells(&self.cells[y * self.width + start..y * self.width + end], false);
            at_row = Some(y);
            at_x = (end < self.width).then_some(end);
        }
        out.row = None;
    }

    /// Send just the runs of row `y` that differ from `before`. Runs a few cells apart are
    /// joined, as rewriting a short gap costs less than moving the cursor over it, and a run
    /// never starts or ends halfway through a wide character.
    fn send_changes(&self, y: usize, before: &[Cell], out: &mut Sender) {
        const GAP: usize = 6;
        let row = &self.cells[y * self.width..(y + 1) * self.width];
        let mut x = 0;
        while x < row.len() {
            if row[x] == before[x] {
                x += 1;
                continue;
            }
            let mut start = x;
            while start > 0 && row[start].ch == '\0' {
                start -= 1;
            }
            let mut end = x + 1;
            let mut same = 0;
            while end < row.len() && same <= GAP {
                if row[end] == before[end] {
                    same += 1;
                } else {
                    same = 0;
                }
                end += 1;
            }
            end -= same;
            while end < row.len() && row[end].ch == '\0' {
                end += 1;
            }
            out.goto(y, start, self.inline);
            out.cells(&row[start..end], true);
            x = end;
        }
    }

    /// The escape that colours the cursor, if this frame wants a colour other than `shown`.
    pub(crate) fn cursor_color_escape(&self, shown: Option<Rgb>) -> String {
        match self.cursor_color {
            Some(c) if Some(c) != shown => format!("\x1b]12;#{:02x}{:02x}{:02x}\x07", c.0, c.1, c.2),
            _ => String::new(),
        }
    }

    pub(crate) fn cursor_color(&self) -> Option<Rgb> {
        self.cursor_color
    }

    /// The escape that colours the terminal's background, if this frame wants a colour other
    /// than `shown`.
    pub(crate) fn window_color_escape(&self, shown: Option<Rgb>) -> String {
        // the window colour belongs to the whole terminal, not an inline app's few rows
        if self.inline {
            return String::new();
        }
        match self.window_color {
            Some(c) if Some(c) != shown => format!("\x1b]11;#{:02x}{:02x}{:02x}\x07", c.0, c.1, c.2),
            _ => String::new(),
        }
    }

    pub(crate) fn window_color(&self) -> Option<Rgb> {
        self.window_color
    }

    /// Escapes to send before and after drawing, given where the last frame left the cursor.
    /// Drawing moves the cursor, so it's hidden while drawing and put back after.
    pub(crate) fn cursor_escape(&self, shown: Option<TerminalCursor>, drew: bool) -> (&'static str, String) {
        let hide = if shown.is_some() && (drew || self.cursor.is_none()) {
            "\x1b[?25l"
        } else {
            ""
        };
        let Some(TerminalCursor { x, y, shape }) = self.cursor.filter(|now| drew || shown != Some(*now)) else {
            return (hide, String::new());
        };
        let shape = if shown.map(|s| s.shape) == Some(shape) {
            String::new()
        } else {
            format!("\x1b[{} q", shape.code())
        };
        let mut at = String::new();
        goto(&mut at, y, x, self.inline);
        (hide, format!("{at}{shape}\x1b[?25h"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs_send_only_what_changes_of_a_style_and_erase_runs_of_blanks() {
        let mut f = Frame::new(40, 1);
        f.print(
            f.area(),
            0,
            "\x1b[38;5;1ma\x1b[1mb\x1b[22;38;5;2mc d                    \x1b[38;5;3me",
        );
        let mut before = Frame::new(40, 1);
        before.print(before.area(), 0, &"x".repeat(40));
        let sent = f.diff(Some(&before));
        // only bold is added; turning it off along with the colour is shorter as a reset; the
        // space between c and d keeps c's colour, since a foreground on a space is invisible
        assert!(sent.contains("a\x1b[1mb\x1b[0;32mc d"), "{sent:?}");
        // the twenty blanks are erased (ECH) and skipped over, not sent as spaces
        assert!(sent.contains("d\x1b[20X\x1b[20C\x1b[33me"), "{sent:?}");
        // and it ends with a reset
        assert!(sent.ends_with("\x1b[0m"), "{sent:?}");
        // from scratch, the screen is cleared first and blanks are just skipped
        let sent = f.diff(None);
        assert!(sent.starts_with("\x1b[0m\x1b[2J\x1b[H"), "{sent:?}");
        assert!(sent.contains("d\x1b[20C\x1b[33me"), "{sent:?}");
    }

    #[test]
    fn accents_written_after_their_letter_stay_on_it() {
        let mut f = Frame::new(8, 1);
        // "café" and "ñ" with combining accents, a combining mark with nothing before it, and
        // an emoji with a variation selector and a ZWJ
        let n = f.print(f.area(), 0, "cafe\u{301} n\u{303}\u{301}\u{302}");
        assert_eq!(n, 6);
        assert_eq!(f.snapshot().plain(), "cafe\u{301} n\u{303}\u{301}");
        assert!(f.diff(None).contains("e\u{301} n\u{303}\u{301}"));
        assert!(f.html_pre().contains("e\u{301} n\u{303}\u{301}"));

        let mut f = Frame::new(8, 1);
        f.print(f.area(), 0, "\u{301}a\u{2764}\u{FE0F}\u{200D}b");
        assert_eq!(f.snapshot().plain(), "a\u{2764}b");
        // the mark scrolls off with its letter, and goes when the cell is overwritten
        f.print_from(f.area(), 0, "e\u{301}x", 1);
        assert_eq!(f.snapshot().plain(), "x\u{2764}b");
        let mut f = Frame::new(4, 1);
        f.print(f.area(), 0, "e\u{301}");
        f.print(f.area(), 0, "e");
        assert_eq!(f.snapshot().plain(), "e");
    }

    #[test]
    fn a_renewed_frame_is_as_good_as_new() {
        let mut f = Frame::new(6, 2).at(3.0);
        f.print(f.area(), 1, "\x1b[1mhello");
        f.set_background(Rgb(1, 2, 3));
        f.set_cursor(1, 1, CursorShape::Bar);
        f.set_cursor_color(Rgb(4, 5, 6));
        f.set_window_color(Rgb(7, 8, 9));
        let renewed = f.clone().renew(6, 2);
        let new = Frame::new(6, 2);
        assert_eq!(renewed.cells, new.cells);
        assert_eq!(renewed.diff(None), new.diff(None));
        assert_eq!(
            (renewed.time, renewed.cursor, renewed.cursor_color, renewed.window_color),
            (0.0, None, None, None)
        );
        assert_eq!(renewed.background, Ink::Default);
        assert_eq!(f.renew(3, 4).area(), Rect::new(0, 0, 3, 4));
    }

    #[test]
    fn the_cursor_is_put_back_after_drawing_and_left_alone_otherwise() {
        let mut f = Frame::new(4, 2);
        assert_eq!(f.cursor_escape(None, true), ("", String::new()));
        f.set_cursor(1, 1, CursorShape::Underline);
        assert_eq!(f.cursor_escape(None, false), ("", "\x1b[2;2H\x1b[4 q\x1b[?25h".into()));
        let here = f.cursor();
        assert_eq!(f.cursor_escape(here, false), ("", String::new()));
        assert_eq!(f.cursor_escape(here, true), ("\x1b[?25l", "\x1b[2;2H\x1b[?25h".into()));
        f.set_cursor(9, 9, CursorShape::Block);
        assert_eq!(f.cursor_escape(here, false), ("\x1b[?25l", String::new()));
    }

    #[test]
    fn a_background_of_its_own_survives_clearing_and_dimming() {
        crate::with_color_mode(crate::ColorMode::TrueColor, || {
            let mut f = Frame::new(4, 2);
            f.tint(Rect::new(0, 0, 1, 1), Rgb(200, 0, 0));
            f.set_background(Rgb(30, 20, 30));
            let bg = f.background().unwrap();
            assert_ne!(f.cells[0].style.bg, f.background, "a tint keeps its colour");
            assert_eq!(f.cells[1].style.bg, f.background);
            f.clear(f.area());
            assert!(
                f.cells.iter().all(|c| c.style.bg == f.background),
                "cleared cells take it"
            );
            f.print(f.area(), 0, &crate::paint(Rgb(255, 255, 255), "x"));
            f.fade(f.area());
            let Ink::Rgb(r, _, _) = f.cells[0].style.fg else {
                panic!()
            };
            assert!(r < 255 && r > bg.0, "text fades towards the background, not black");
            assert!(f.diff(None).contains("48;2;"), "every cell is sent with it");
        });
        crate::with_color_mode(crate::ColorMode::None, || {
            let mut f = Frame::new(2, 1);
            f.set_background(Rgb(30, 20, 30));
            assert_eq!(f.background(), None);
        });
    }

    #[test]
    fn transparent_cells_show_the_terminal_through_a_background() {
        crate::with_color_mode(crate::ColorMode::TrueColor, || {
            let mut f = Frame::new(2, 1);
            f.set_background(Rgb(30, 20, 30));
            f.transparent(Rect::new(1, 0, 1, 1));
            f.print(f.area(), 0, &crate::paint(Rgb(200, 0, 0), "ab"));
            assert_eq!(f.cells[0].style.bg, f.background);
            assert_eq!(f.cells[1].style.bg, Ink::Default);
        });
    }

    #[test]
    fn dimming_by_less_fades_less() {
        crate::with_color_mode(crate::ColorMode::TrueColor, || {
            let fg = |amount: f32| {
                let mut f = Frame::new(1, 1);
                f.print(f.area(), 0, &crate::paint(Rgb(200, 200, 200), "x"));
                f.fade_by(f.area(), amount);
                f.cells[0].style.fg
            };
            let mut full = Frame::new(1, 1);
            full.print(full.area(), 0, &crate::paint(Rgb(200, 200, 200), "x"));
            full.fade(full.area());
            assert_eq!(fg(1.0), full.cells[0].style.fg);
            assert_eq!(fg(0.0), Ink::Rgb(200, 200, 200));
            let (Ink::Rgb(some, ..), Ink::Rgb(all, ..)) = (fg(0.3), fg(1.0)) else {
                panic!()
            };
            assert!(some < 200 && some > all, "{some} {all}");
        });
    }

    #[test]
    fn the_window_colour_is_sent_when_it_changes() {
        crate::with_color_mode(crate::ColorMode::TrueColor, || {
            let mut f = Frame::new(2, 1);
            assert_eq!(f.window_color_escape(None), "");
            f.set_window_color(Rgb(1, 2, 3));
            let shown = f.window_color();
            assert!(f.window_color_escape(None).starts_with("\x1b]11;#"));
            assert_eq!(f.window_color_escape(shown), "");
        });
    }

    #[test]
    fn the_cursor_colour_is_sent_when_it_changes() {
        let mut f = Frame::new(2, 1);
        assert_eq!(f.cursor_color_escape(None), "");
        f.set_cursor_color(Rgb(1, 2, 3));
        let shown = f.cursor_color();
        assert!(f.cursor_color_escape(None).starts_with("\x1b]12;#"));
        assert_eq!(f.cursor_color_escape(shown), "");
    }

    #[test]
    fn reads_styles_back_from_escape_codes() {
        let mut s = Style::default();
        s.apply("1;38;2;236;122;164");
        assert_eq!(s.fg, Ink::Rgb(236, 122, 164));
        assert_eq!(s.attrs, BOLD);
        s.apply("39;22;48;5;200");
        assert_eq!((s.fg, s.bg, s.attrs), (Ink::Default, Ink::Indexed(200), 0));
        let mut out = String::new();
        s.sgr(&mut out);
        assert_eq!(out, "\x1b[0;48;5;200m");
    }

    #[test]
    fn styles_round_trip_through_escape_codes() {
        let mut s = Style::default();
        s.apply("1;2;3;4;5;7;31;92;43;104");
        assert_eq!((s.fg, s.bg), (Ink::Indexed(10), Ink::Indexed(12)));
        let mut out = String::new();
        s.sgr(&mut out);
        assert_eq!(out, "\x1b[0;1;2;3;4;5;7;92;104m");
        let mut back = Style::default();
        back.apply(out.trim_start_matches("\x1b[").trim_end_matches('m'));
        assert_eq!(back, s);
        assert!(!s.blank());

        s.apply("22;23;24;25;27;39;49;38;5;3;48;9");
        assert_eq!((s.fg, s.bg, s.attrs), (Ink::Indexed(3), Ink::Default, 0));
        out.clear();
        s.sgr(&mut out);
        assert_eq!(out, "\x1b[0;33m");
        s.apply("0");
        assert_eq!(s, Style::default());
        s.apply("41;48;2;1;2;3");
        assert_eq!(s.bg, Ink::Rgb(1, 2, 3));
        s.apply("4");
        assert!(!s.blank());
    }

    #[test]
    fn writes_text_and_blocks_and_drops_what_it_cant_keep() {
        let mut f = Frame::new(8, 3).at(1.5);
        assert_eq!(f.time(), 1.5);
        // hyperlinks keep their text, tabs become spaces, other control characters are
        // dropped, and combining marks stay on their letter
        let n = f.print(f.area(), 0, "\x1b]8;;https://x.y\x1b\\li\x1b]8;;\x07nk\ta\u{7}e\u{301}");
        assert_eq!((f.row_text(0).as_str(), n), ("link ae\u{301}", 7));
        assert_eq!(f.print(f.area(), 5, "past the bottom"), 0);
        f.lines(
            Rect::new(2, 1, 6, 1),
            &Block::from(vec!["one".to_string(), "two".to_string()]),
        );
        assert_eq!(f.row_text(1), "  one");
        f.tint(f.area(), crate::palette::ROSE);
        f.clear(Rect::new(0, 0, 4, 1));
        assert_eq!(f.row_text(0), "     ae\u{301}");
        assert_eq!(Frame::new(0, 2).diff(None), "");
    }

    #[test]
    fn clips_and_keeps_wide_characters_whole() {
        let mut f = Frame::new(6, 2);
        f.print(f.area(), 0, "\x1b[38;2;1;2;3mab日本\x1b[39m");
        assert_eq!(crate::text::strip_ansi(&f.row_text(0)), "ab日本");
        // a wide character that would straddle the edge is dropped
        f.print(Rect::new(0, 1, 2, 1), 0, "a日");
        assert_eq!(f.row_text(1), "a");
        // overwriting half of a wide character blanks the other half
        f.print(Rect::new(3, 0, 3, 1), 0, "x");
        assert_eq!(crate::text::strip_ansi(&f.row_text(0)), "ab x本");
    }

    #[test]
    fn text_scrolled_sideways_loses_its_first_columns() {
        let mut f = Frame::new(6, 3);
        f.print_from(f.area(), 0, "\x1b[1mabcdef\x1b[0m", 2);
        assert_eq!(f.row_text(0), "\x1b[0;1mcdef\x1b[0m");
        // a wide character half scrolled off leaves a space for the visible half
        f.print_from(f.area(), 1, "a日本", 2);
        assert_eq!(f.row_text(1), " 本");
        assert_eq!(f.print_from(f.area(), 3, "gone", 0), 0);
    }

    #[test]
    fn wide_characters_drawn_over_each_other_stay_aligned() {
        let mut f = Frame::new(6, 1);
        f.print(f.area(), 0, "a日|");
        f.print(f.area(), 0, "本");
        assert_eq!(f.row_text(0), "本 |");
    }

    #[test]
    fn inline_frames_count_rows_from_where_the_app_began() {
        crate::set_color_mode(crate::ColorMode::None);
        let mut f = Frame::new(6, 3);
        f.inline = true;
        f.print(f.area(), 0, "top");
        f.print(f.area(), 2, "end");
        let sent = f.diff(None);
        assert!(!sent.contains(";1H"), "no place on the screen: {sent:?}");
        assert!(
            sent.starts_with("\x1b8\x1b[1G"),
            "the first row from the saved spot: {sent:?}"
        );
        assert!(
            sent.ends_with("\r\nend\x1b[K"),
            "the rows after, a line apart: {sent:?}"
        );
        let mut next = f.clone();
        next.print(Rect::new(4, 2, 2, 1), 0, "!");
        assert!(
            next.diff(Some(&f)).starts_with("\x1b8\x1b[2B\x1b[5G"),
            "{:?}",
            next.diff(Some(&f))
        );
    }

    #[test]
    fn an_inline_cursor_is_placed_from_the_saved_spot_and_the_window_left_alone() {
        let mut f = Frame::new(6, 3);
        f.inline = true;
        f.set_cursor(2, 1, CursorShape::Bar);
        let (_, place) = f.cursor_escape(None, true);
        assert!(place.starts_with("\x1b8\x1b[1B\x1b[3G"), "{place:?}");
        f.set_window_color(Rgb(1, 2, 3));
        assert_eq!(f.window_color_escape(None), "");
    }

    #[test]
    fn only_sends_rows_that_changed() {
        let mut a = Frame::new(4, 3);
        a.print(a.area(), 0, "one");
        let mut b = a.clone();
        b.print(b.area(), 2, "two");
        let diff = b.diff(Some(&a));
        assert!(diff.contains("\x1b[3;1H") && !diff.contains("\x1b[1;1H"));
        assert_eq!(b.diff(Some(&b)), "");
    }

    /// Plays escapes onto a screen of text: cursor moves, erasing to the end of the line and
    /// characters, with colours skipped and a wide character filling two cells.
    fn play(screen: &mut [Vec<char>], escapes: &str) {
        let (mut x, mut y) = (0, 0);
        let mut chars = escapes.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                chars.next();
                let mut args = String::new();
                let end = loop {
                    let c = chars.next().unwrap();
                    if c.is_ascii_alphabetic() {
                        break c;
                    }
                    args.push(c);
                };
                match end {
                    'H' => {
                        let mut it = args.split(';').map(|n| n.parse::<usize>().unwrap());
                        y = it.next().unwrap() - 1;
                        x = it.next().unwrap() - 1;
                    }
                    'K' => screen[y][x..].fill(' '),
                    _ => {}
                }
            } else if char_width(c) > 0 {
                screen[y][x] = c;
                if char_width(c) == 2 {
                    screen[y][x + 1] = '\0';
                }
                x += char_width(c);
            }
        }
    }

    fn screen_of(f: &Frame) -> Vec<Vec<char>> {
        f.cells
            .chunks(f.width)
            .map(|row| row.iter().map(|c| c.ch).collect())
            .collect()
    }

    #[test]
    fn sends_only_the_cells_that_changed_in_a_row() {
        let mut a = Frame::new(40, 1);
        a.print(a.area(), 0, "the quick brown fox jumps over the dog");
        let mut b = a.clone();
        b.print(Rect::new(4, 0, 5, 1), 0, "slow ");
        let diff = b.diff(Some(&a));
        assert!(diff.starts_with("\x1b[1;5H") && !diff.contains("fox"), "{diff:?}");
        let mut screen = screen_of(&a);
        play(&mut screen, &diff);
        assert_eq!(screen, screen_of(&b));
    }

    #[test]
    fn changes_far_apart_are_sent_apart_and_close_ones_together() {
        let mut a = Frame::new(40, 1);
        a.print(a.area(), 0, &"·".repeat(40));
        let mut b = a.clone();
        b.print(Rect::new(1, 0, 1, 1), 0, "a");
        b.print(Rect::new(4, 0, 1, 1), 0, "b");
        b.print(Rect::new(30, 0, 1, 1), 0, "c");
        let diff = b.diff(Some(&a));
        assert_eq!(diff.matches('H').count(), 2, "{diff:?}");
        let mut screen = screen_of(&a);
        play(&mut screen, &diff);
        assert_eq!(screen, screen_of(&b));
    }

    #[test]
    fn a_change_inside_a_wide_character_redraws_all_of_it() {
        let mut a = Frame::new(30, 2);
        a.print(a.area(), 0, "日本語 and some text after it");
        a.print(a.area(), 1, "plain text to be made wide");
        let mut b = a.clone();
        b.print(Rect::new(2, 0, 2, 1), 0, "x");
        b.print(Rect::new(5, 1, 4, 1), 0, "語日");
        let diff = b.diff(Some(&a));
        let mut screen = screen_of(&a);
        play(&mut screen, &diff);
        assert_eq!(screen, screen_of(&b), "{diff:?}");
    }

    #[test]
    fn clearing_off_screen_does_nothing() {
        let mut f = Frame::new(10, 3);
        f.clear(Rect::new(15, 2, 5, 1));
        f.render(Rect::new(12, 0, 5, 5), super::super::Panel::new("gone"));
        assert_eq!(f.snapshot().plain(), "\n\n");
    }

    #[test]
    fn a_screen_drawn_from_nothing_is_sent_a_style_at_a_time_when_thats_shorter() {
        let mut f = Frame::new(30, 6);
        for y in 0..6 {
            f.print(
                f.area(),
                y,
                "\x1b[38;2;1;2;3m│\x1b[38;2;4;5;6m text  here \x1b[38;2;1;2;3m│",
            );
        }
        let sent = f.diff(None);
        // each colour is sent once and its cells reached by cursor moves, not three changes per row
        assert_eq!(sent.matches("38;2;1;2;3").count(), 1, "{sent:?}");
        assert_eq!(sent.matches("38;2;4;5;6").count(), 1, "{sent:?}");
        // spaces inside a run of text are written; the ones around it are skipped
        assert!(sent.contains("text  here"), "{sent:?}");
        // one row with one colour change: row by row is just as short, so it's used
        let mut f = Frame::new(30, 1);
        f.print(f.area(), 0, "\x1b[31mab\x1b[32mcd");
        assert!(
            f.diff(None).ends_with("\x1b[H\x1b[31mab\x1b[32mcd\x1b[0m"),
            "{:?}",
            f.diff(None)
        );
    }

    #[test]
    fn full_rows_keep_their_last_cell() {
        let mut f = Frame::new(3, 2);
        f.print(f.area(), 0, "abc");
        f.print(f.area(), 1, "ab");
        let diff = f.diff(None);
        // after a full row, the next one is reached with \r\n, not a cursor position
        assert!(diff.contains("abc\r\nab"), "{diff:?}");
        // nothing to erase after the text on a cleared screen; an inline app's rows aren't cleared
        assert!(diff.ends_with("ab"), "{diff:?}");
        f.inline = true;
        let diff = f.diff(None);
        assert!(diff.ends_with("abc\r\nab\x1b[K"), "{diff:?}");
    }

    #[test]
    fn ignores_codes_it_doesnt_keep() {
        let mut s = Style::default();
        s.apply("38;9;58;1");
        assert_eq!((s.fg, s.attrs), (Ink::Default, BOLD));
        let mut f = Frame::new(6, 1);
        f.print(f.area(), 0, "a\x1b[2Jb\x1bcd\x1b]8;;x\x1b\\e");
        assert_eq!(f.row_text(0), "abde");
    }

    #[test]
    fn dimming_palette_colours_uses_dim() {
        crate::style::with_color_mode(crate::ColorMode::TrueColor, || {
            let mut f = Frame::new(4, 1);
            f.print(f.area(), 0, "\x1b[1;31mab\x1b[38;2;10;20;30mcd");
            f.fade(f.area());
            assert_eq!(f.cells[0].style.attrs, DIM);
            assert_eq!(f.cells[0].style.fg, Ink::Indexed(1));
            assert_ne!(f.cells[2].style.fg, Ink::Rgb(10, 20, 30));
        });
    }

    #[test]
    fn dimming_fades_towards_the_background_in_either_theme() {
        use crate::style::{Theme, with_theme};
        let dimmed = |theme| {
            crate::style::with_color_mode(crate::ColorMode::TrueColor, || {
                with_theme(theme, || {
                    let mut f = Frame::new(2, 1);
                    f.print(f.area(), 0, "ab");
                    f.fade(f.area());
                    f.cells[0].style.fg
                })
            })
        };
        // plain text fades via tinsel's text colour, which is lighter on a light background
        let faded = (dimmed(Theme::Dark), dimmed(Theme::Light));
        assert!(
            matches!(faded, (Ink::Rgb(dark, ..), Ink::Rgb(light, ..)) if light > dark),
            "{faded:?}"
        );
    }

    #[test]
    fn text_sits_against_the_right_or_in_the_middle() {
        let mut f = Frame::new(8, 3);
        assert_eq!(f.print_right(f.area(), 0, "abc"), 3);
        f.print_right(f.area(), 1, "a long line");
        f.print_center(Rect::new(2, 2, 5, 1), 0, "xy");
        assert_eq!(f.snapshot().plain(), "     abc\nong line\n   xy");
        // nothing to fit into
        assert_eq!(f.print_right(Rect::new(0, 0, 0, 1), 0, "x"), 0);
        assert_eq!(f.print_center(Rect::new(0, 0, 3, 1), 4, "x"), 0);
    }

    #[test]
    fn a_pen_draws_a_cell_at_a_time() {
        let mut f = Frame::new(4, 1);
        f.put(0, 0, '世', Pen::PLAIN);
        f.put(2, 0, 'x', Pen::PLAIN);
        // a wide character with no room for its second half, and one off the frame
        f.put(3, 0, '界', Pen::PLAIN);
        f.put(9, 0, 'y', Pen::PLAIN);
        f.put(0, 5, 'y', Pen::PLAIN);
        assert_eq!(f.snapshot().plain(), "世x");
        crate::with_color_mode(crate::ColorMode::TrueColor, || {
            let mut f = Frame::new(2, 1);
            f.put(0, 0, 'a', Pen::fg(Rgb(1, 2, 3)).bold().underline());
            assert_eq!(f.snapshot().lines()[0], "\x1b[0;1;4;38;2;1;2;3ma\x1b[0m");
        });
    }

    #[test]
    fn fading_outside_leaves_the_middle_alone() {
        crate::with_color_mode(crate::ColorMode::TrueColor, || {
            let draw = |keep: Option<Rect>| {
                let mut f = Frame::new(6, 3);
                for row in 0..3 {
                    f.print(f.area(), row, &crate::paint(Rgb(200, 100, 150), "xxxxxx"));
                }
                if let Some(keep) = keep {
                    f.fade_outside(keep);
                }
                f
            };
            let (plain, faded) = (draw(None), draw(Some(Rect::new(1, 1, 2, 1))));
            assert_eq!(plain.cells[7], faded.cells[7], "kept");
            assert_eq!(plain.cells[8], faded.cells[8], "kept");
            for i in [0, 5, 6, 9, 17] {
                assert_ne!(plain.cells[i], faded.cells[i], "cell {i}");
            }
        });
    }

    #[test]
    fn lines_join_up_where_they_meet() {
        crate::set_color_mode(crate::ColorMode::None);
        let line = crate::style::palette::LINE;
        let mut f = Frame::new(5, 5);
        f.render(f.area(), super::super::Panel::new(""));
        f.hline(0, 2, 5, line);
        f.vline(2, 0, 5, line);
        assert_eq!(f.snapshot().plain(), "╭─┬─╮\n│ │ │\n├─┼─┤\n│ │ │\n╰─┴─╯");
        // alone, and past the edge
        let mut f = Frame::new(3, 2);
        f.hline(0, 0, 1, line);
        f.vline(2, 0, 1, line);
        f.hline(2, 1, 4, line);
        assert_eq!(f.snapshot().plain(), "─ │\n  ─");
        for arms in 0..16u8 {
            if arms.count_ones() >= 2 {
                assert_eq!(arms_of(joint(arms)), arms, "{arms}");
            }
        }
    }
}
