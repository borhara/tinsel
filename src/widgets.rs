use std::fmt;

use crate::block::Block;
use crate::style::palette::{BERRY, BLUSH, LINE, MUTED, PETAL, RED, ROSE, SHINE, SOFT, TEXT, TRACK};
use crate::style::{Line, RAMP, Rgb, mix, paint, sample};
use crate::term::content_width;

const ARC: [&str; 6] = ["◜", "◠", "◝", "◞", "◡", "◟"];
const ORBIT: [&str; 8] = ["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"];
const STARS: [&str; 4] = ["·", "⋆", "✧", "✦"];
/// Eighths of a cell, lowest to full, for bars that rise.
pub(crate) const LEVELS: [&str; 8] = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

/// The angle `t` seconds into a turning `speed` radians a second, as an f32 kept within one
/// turn, so a sine of it stays smooth however long the clock has run.
pub(crate) fn turn(t: f64, speed: f64) -> f32 {
    (t * speed).rem_euclid(std::f64::consts::TAU) as f32
}

/// How many times something stepping `rate` times a second has stepped by `t`, for picking a
/// frame from a list.
pub(crate) fn tick(t: f64, rate: f64) -> usize {
    (t.max(0.0) * rate) as u64 as usize
}

/// Random-looking but repeatable 0..1 noise for a cell at a moment, so glitter flickers
/// without needing a random number generator.
pub(crate) fn noise(cell: u32, tick: u32) -> f32 {
    let mut x = cell.wrapping_mul(0x9E37_79B1) ^ tick.wrapping_mul(0x85EB_CA77);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// How a step looks while it's running. Every style keeps to the pink palette and
/// eases its brightness rather than snapping, so none of them feel mechanical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Spinner {
    /// Three little stars twinkling out of step - the tinsel one.
    #[default]
    Sparkle,
    /// Three dots with a brightness wave rolling through them, like a typing indicator.
    Dots,
    /// A star gliding back and forth along a short track, leaving a fading trail.
    Comet,
    /// Five bars rising and falling like a live audio waveform, brighter as they peak.
    Wave,
    /// A single arc turning smoothly.
    Arc,
    /// A gap travelling around a braille ring, its colour drifting berry → blush.
    Orbit,
    /// One dot slowly breathing in size and colour, flashing a star at its brightest.
    Pulse,
    /// Five cells of glitter, each catching the light now and then.
    Glitter,
    /// A heart beating twice, then resting.
    Heartbeat,
    /// A dot running round a braille cell.
    Braille,
    /// `- \ | /`, a line turning.
    Line,
    /// A dot dropping down a braille cell and climbing back up.
    Bounce,
    /// A box-drawing joint turning: `┤ ┘ ┴ └ ├ ┌ ┬ ┐`.
    Pipe,
    /// A filled quarter going round a square.
    Corners,
    /// A circle half dark, the dark half turning.
    Halves,
    /// A triangle turning in its cell.
    Triangle,
    /// An arrow turning round the compass.
    Arrows,
    /// A bar growing to full height and shrinking again.
    Grow,
    /// A cell filling from the left and emptying again.
    Fill,
    /// A cell fading through shades of grey and back.
    Shade,
    /// A quarter of a cell going round its corners.
    Quadrants,
    /// A star with its points growing and shrinking.
    Star,
    /// `[=   ]`: a block bouncing between brackets.
    Bar,
    /// Dots appearing one by one: `.`, `..`, `...`.
    Ellipsis,
    /// A dot travelling along three.
    Point,
    /// A row of blocks filling up and starting over.
    Blocks,
    /// A line flipping over: `_ - ' ´ - _`.
    Flip,
    /// A balloon blowing up and popping: `. o O @ *`.
    Balloon,
    /// `d q p b`, a letter turning over and over.
    Letters,
    /// A spinner of your own frames: see [`Spinner::custom`].
    Custom(SpinnerFrames),
}

/// The frames of a spinner of your own, from [`Spinner::custom`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpinnerFrames {
    frames: &'static [&'static str],
    fps: u16,
}

/// One of the classic spinners: its frames, how many a second, and frames of the same width
/// in ASCII, for terminals where the others won't do.
struct Classic {
    frames: &'static [&'static str],
    fps: f64,
    ascii: &'static [&'static str],
}

const TURN: &[&str] = &["|", "/", "-", "\\"];

impl Spinner {
    /// tinsel's own spinners, in the order the showcase lists them. The classics are in
    /// [`CLASSIC`](Spinner::CLASSIC), and [`named`](Spinner::named) gives both.
    pub const ALL: [Spinner; 7] = [
        Spinner::Sparkle,
        Spinner::Dots,
        Spinner::Comet,
        Spinner::Wave,
        Spinner::Arc,
        Spinner::Orbit,
        Spinner::Pulse,
    ];

    /// The classic spinners ([`Braille`](Spinner::Braille), [`Line`](Spinner::Line),
    /// [`Bar`](Spinner::Bar) and the rest), drawn in tinsel's colours, after tinsel's own in
    /// [`ALL`](Spinner::ALL) and [`Glitter`](Spinner::Glitter) and [`Heartbeat`](Spinner::Heartbeat).
    pub const CLASSIC: &'static [Spinner] = &[
        Spinner::Glitter,
        Spinner::Heartbeat,
        Spinner::Braille,
        Spinner::Line,
        Spinner::Bounce,
        Spinner::Pipe,
        Spinner::Corners,
        Spinner::Halves,
        Spinner::Triangle,
        Spinner::Arrows,
        Spinner::Grow,
        Spinner::Fill,
        Spinner::Shade,
        Spinner::Quadrants,
        Spinner::Star,
        Spinner::Bar,
        Spinner::Ellipsis,
        Spinner::Point,
        Spinner::Blocks,
        Spinner::Flip,
        Spinner::Balloon,
        Spinner::Letters,
    ];

    /// A spinner showing `frames` in turn, `fps` of them a second, in tinsel's colours. Frames
    /// narrower than the widest are padded, so what follows the spinner never shifts.
    ///
    /// ```
    /// use tinsel::Spinner;
    ///
    /// tinsel::set_color_mode(tinsel::ColorMode::None);
    /// let moon = Spinner::custom(&["(", "|", ")", "|"], 4);
    /// assert_eq!(moon.frame(0.3).to_string(), "|");
    /// ```
    ///
    /// # Panics
    ///
    /// If `frames` is empty.
    pub const fn custom(frames: &'static [&'static str], fps: u16) -> Spinner {
        assert!(!frames.is_empty(), "a spinner needs at least one frame");
        Spinner::Custom(SpinnerFrames {
            frames,
            fps: if fps == 0 { 1 } else { fps },
        })
    }

    /// Every spinner with a name: [`ALL`](Spinner::ALL), then [`CLASSIC`](Spinner::CLASSIC).
    pub fn named() -> impl Iterator<Item = Spinner> {
        Spinner::ALL.into_iter().chain(Spinner::CLASSIC.iter().copied())
    }

    /// The frames of one of the classic spinners.
    fn classic(self) -> Option<Classic> {
        let (frames, fps, ascii): (&'static [&'static str], f64, &'static [&'static str]) = match self {
            Spinner::Braille => (&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"], 12.0, TURN),
            Spinner::Line => (TURN, 8.0, TURN),
            Spinner::Bounce => (&["⠁", "⠂", "⠄", "⡀", "⠄", "⠂"], 10.0, &[".", "o", "O", "o"]),
            Spinner::Pipe => (&["┤", "┘", "┴", "└", "├", "┌", "┬", "┐"], 10.0, TURN),
            Spinner::Corners => (&["◰", "◳", "◲", "◱"], 6.0, TURN),
            Spinner::Halves => (&["◐", "◓", "◑", "◒"], 6.0, TURN),
            Spinner::Triangle => (&["◢", "◣", "◤", "◥"], 6.0, TURN),
            Spinner::Arrows => (
                &["←", "↖", "↑", "↗", "→", "↘", "↓", "↙"],
                8.0,
                &["<", "\\", "^", "/", ">", "\\", "v", "/"],
            ),
            Spinner::Grow => (
                &["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█", "▇", "▆", "▅", "▄", "▃", "▂"],
                14.0,
                &[".", ":", "=", "#", "=", ":"],
            ),
            Spinner::Fill => (
                &["▏", "▎", "▍", "▌", "▋", "▊", "▉", "█", "▉", "▊", "▋", "▌", "▍", "▎"],
                14.0,
                &[".", ":", "=", "#", "=", ":"],
            ),
            Spinner::Shade => (&["░", "▒", "▓", "█", "▓", "▒"], 8.0, &[".", ":", "#", ":"]),
            Spinner::Quadrants => (&["▖", "▘", "▝", "▗"], 8.0, &[".", "'", "'", "."]),
            Spinner::Star => (&["✶", "✸", "✹", "✺", "✹", "✷"], 8.0, &["+", "x", "*", "x"]),
            Spinner::Bar => (
                &[
                    "[    ]", "[=   ]", "[==  ]", "[=== ]", "[ ===]", "[  ==]", "[   =]", "[    ]", "[   =]", "[  ==]",
                    "[ ===]", "[====]", "[=== ]", "[==  ]", "[=   ]",
                ],
                12.0,
                &[],
            ),
            Spinner::Ellipsis => (&["   ", ".  ", ".. ", "..."], 3.0, &[]),
            Spinner::Point => (
                &["∙∙∙", "●∙∙", "∙●∙", "∙∙●", "∙∙∙"],
                6.0,
                &["...", "o..", ".o.", "..o", "..."],
            ),
            Spinner::Blocks => (
                &["▱▱▱▱▱", "▰▱▱▱▱", "▰▰▱▱▱", "▰▰▰▱▱", "▰▰▰▰▱", "▰▰▰▰▰"],
                6.0,
                &["-----", "#----", "##---", "###--", "####-", "#####"],
            ),
            Spinner::Flip => (
                &["_", "_", "_", "-", "`", "`", "'", "´", "-", "_", "_", "_"],
                10.0,
                &["_", "_", "_", "-", "`", "`", "'", "'", "-", "_", "_", "_"],
            ),
            Spinner::Balloon => (&[" ", ".", "o", "O", "@", "*", " "], 7.0, &[]),
            Spinner::Letters => (&["d", "q", "p", "b"], 6.0, &[]),
            _ => return None,
        };
        // frames that are already ASCII serve as their own fallback
        let ascii = if ascii.is_empty() { frames } else { ascii };
        Some(Classic { frames, fps, ascii })
    }

    /// The frames this spinner shows now: the ASCII ones where tinsel's symbols go out as ASCII.
    fn frames(self) -> Option<(&'static [&'static str], f64)> {
        if let Spinner::Custom(c) = self {
            return Some((c.frames, c.fps as f64));
        }
        let c = self.classic()?;
        Some((if crate::glyphs::ascii() { c.ascii } else { c.frames }, c.fps))
    }

    /// The spinner's lowercase name, as used by `--spinner` flags.
    pub fn name(self) -> &'static str {
        match self {
            Spinner::Sparkle => "sparkle",
            Spinner::Dots => "dots",
            Spinner::Comet => "comet",
            Spinner::Wave => "wave",
            Spinner::Arc => "arc",
            Spinner::Orbit => "orbit",
            Spinner::Pulse => "pulse",
            Spinner::Glitter => "glitter",
            Spinner::Heartbeat => "heartbeat",
            Spinner::Braille => "braille",
            Spinner::Line => "line",
            Spinner::Bounce => "bounce",
            Spinner::Pipe => "pipe",
            Spinner::Corners => "corners",
            Spinner::Halves => "halves",
            Spinner::Triangle => "triangle",
            Spinner::Arrows => "arrows",
            Spinner::Grow => "grow",
            Spinner::Fill => "fill",
            Spinner::Shade => "shade",
            Spinner::Quadrants => "quadrants",
            Spinner::Star => "star",
            Spinner::Bar => "bar",
            Spinner::Ellipsis => "ellipsis",
            Spinner::Point => "point",
            Spinner::Blocks => "blocks",
            Spinner::Flip => "flip",
            Spinner::Balloon => "balloon",
            Spinner::Letters => "letters",
            Spinner::Custom(_) => "custom",
        }
    }

    /// The spinner with this name, if there is one: handy for a `--spinner` flag.
    pub fn from_name(name: &str) -> Option<Spinner> {
        Spinner::named().find(|s| s.name().eq_ignore_ascii_case(name.trim()))
    }

    /// Columns the spinner occupies; step marks are centred in the same space so labels never shift.
    pub fn width(self) -> usize {
        if let Some((frames, _)) = self.frames() {
            return frames.iter().map(|f| crate::text::width(f)).max().unwrap_or(0);
        }
        match self {
            Spinner::Sparkle | Spinner::Dots => 3,
            Spinner::Comet | Spinner::Wave | Spinner::Glitter => 5,
            _ => 1,
        }
    }

    /// What the spinner looks like `t` seconds in. Call it every frame with the time so far.
    pub fn frame(self, t: f64) -> Line {
        let rest = mix(TRACK, BERRY, 0.45);
        if let Some((frames, fps)) = self.frames() {
            // drift slowly along the accent, like Orbit
            let drift = (turn(t, 0.8).sin() + 1.0) / 2.0;
            let frame = frames[tick(t, fps) % frames.len()];
            let pad = self.width().saturating_sub(crate::text::width(frame));
            return Line::new().push(sample(RAMP, drift), frame).space(pad);
        }
        match self {
            Spinner::Sparkle => {
                const PHASE: [f32; 3] = [0.0, 2.1, 4.2];
                const SPEED: [f64; 3] = [4.6, 6.1, 3.9];
                (0..3).fold(Line::new(), |line, i| {
                    let b = ((turn(t, SPEED[i]) + PHASE[i]).sin() + 1.0) / 2.0;
                    // squared so each star is mostly dim and only briefly flares
                    let b = b * b;
                    line.push(sample(&[rest, ROSE, SHINE], b), STARS[((b * 4.0) as usize).min(3)])
                })
            }
            Spinner::Dots => (0..3).fold(Line::new(), |line, i| {
                let v = (turn(t, 5.0) - i as f32 * 0.9).sin().max(0.0).powi(2);
                line.push(sample(&[rest, ROSE, PETAL], v), "•")
            }),
            Spinner::Wave => (0..5).fold(Line::new(), |line, i| {
                let x = i as f32;
                // two waves at unrelated speeds, so the shape keeps changing like real audio
                let h = 0.5 + 0.3 * (turn(t, 6.0) - x * 0.9).sin() + 0.2 * (turn(t, 9.7) + x * 1.7).sin();
                let h = h.clamp(0.0, 1.0);
                line.push(
                    sample(&[rest, ROSE, SHINE], h * h),
                    LEVELS[((h * 7.0).round() as usize).min(7)],
                )
            }),
            Spinner::Comet => {
                // triangle wave across the track, eased at the ends so the turn feels soft
                let phase = (t * 0.9).rem_euclid(2.0) as f32;
                let x = if phase > 1.0 { 2.0 - phase } else { phase };
                let eased = x * x * (3.0 - 2.0 * x);
                let head = eased * 4.0;
                let dir = if phase > 1.0 { -1.0 } else { 1.0 };
                (0..5).fold(Line::new(), |line, i| {
                    let d = i as f32 - head;
                    let v = if d * dir <= 0.0 {
                        (-d.abs() / 1.1).exp()
                    } else {
                        (-d.abs() * 3.0).exp()
                    };
                    let glyph = if v > 0.9 {
                        "✦"
                    } else if v > 0.6 {
                        "●"
                    } else if v > 0.25 {
                        "•"
                    } else {
                        "·"
                    };
                    line.push(sample(&[rest, ROSE, SHINE], v), glyph)
                })
            }
            Spinner::Arc => Line::new().push(ROSE, ARC[tick(t, 12.0) % ARC.len()]),
            Spinner::Orbit => {
                let drift = (turn(t, 0.8).sin() + 1.0) / 2.0;
                Line::new().push(sample(RAMP, drift), ORBIT[tick(t, 12.0) % ORBIT.len()])
            }
            Spinner::Pulse => {
                let v = (turn(t, 3.2).sin() + 1.0) / 2.0;
                let glyph = if v > 0.92 {
                    "✦"
                } else if v > 0.66 {
                    "●"
                } else if v > 0.33 {
                    "•"
                } else {
                    "∙"
                };
                Line::new().push(sample(&[BERRY, ROSE, SHINE], v), glyph)
            }
            Spinner::Glitter => {
                let tick = tick(t, 9.0) as u32;
                (0..5).fold(Line::new(), |line, i| {
                    let v = noise(i, tick);
                    let (glyph, color) = match v {
                        v if v > 0.86 => ("✦", SHINE),
                        v if v > 0.7 => ("✧", PETAL),
                        v if v > 0.45 => ("⋆", ROSE),
                        _ => ("·", rest),
                    };
                    line.push(color, glyph)
                })
            }
            Spinner::Heartbeat => {
                // two quick beats in every 1.2s, then a rest
                let p = (t.max(0.0) % 1.2) as f32;
                let beat = |at: f32| (-((p - at) / 0.06).powi(2)).exp();
                let v = beat(0.1).max(beat(0.32) * 0.8);
                Line::new().push(sample(&[BERRY, ROSE, SHINE], v), "❤")
            }
            // handled above via their frames
            _ => unreachable!("{self:?} has frames"),
        }
    }
}

/// A soft light passing slowly across the label, with a little glitter: letters near the
/// light now and then catch it and flash.
pub fn shimmer(label: &str, t: f64) -> Line {
    let n = label.chars().count() as f32;
    let pos = (t * 14.0).rem_euclid(n as f64 + 24.0) as f32 - 12.0;
    let tick = tick(t, 7.0) as u32;
    label.chars().enumerate().fold(Line::new(), |line, (j, c)| {
        let k = (-(j as f32 - pos).powi(2) / 12.0).exp();
        let glitter = noise(j as u32, tick) < 0.015 + 0.2 * k;
        let color = if glitter { SHINE } else { mix(SOFT, PETAL, k) };
        line.push(color, c.encode_utf8(&mut [0; 4]))
    })
}

/// The mark a step shows in the moment after it finishes: a quick twinkle that settles into
/// `●`. `None` once settled.
pub fn pop(age: f64) -> Option<Line> {
    let (glyph, color) = match age {
        a if a < 0.1 => ("✧", SHINE),
        a if a < 0.22 => ("✦", SHINE),
        a if a < 0.34 => ("✦", PETAL),
        a if a < 0.46 => ("✧", BLUSH),
        _ => return None,
    };
    Some(Line::new().push(color, glyph))
}

/// A thin line that fills berry → blush, its leading cell fading in as it fills so the line
/// grows smoothly and never breaks.
pub fn bar(fraction: f32, width: usize) -> Line {
    shiny_bar(fraction, width, None)
}

/// [`tinsel::bar`](crate::bar) with a soft glint running along the filled part, for bars
/// that are still moving.
pub fn live_bar(fraction: f32, width: usize, t: f64) -> Line {
    shiny_bar(fraction, width, Some(t))
}

/// `f` kept between 0 and 1, with NaN (a 0/0 somewhere upstream) as 0, so it never shows
/// as `NaN%`.
pub(crate) fn fraction(f: f32) -> f32 {
    if f.is_nan() { 0.0 } else { f.clamp(0.0, 1.0) }
}

fn shiny_bar(fraction: f32, width: usize, t: Option<f64>) -> Line {
    let cells = self::fraction(fraction) * width as f32;
    let filled = cells.ceil();
    let glint = t.map(|t| (t * 16.0).rem_euclid(filled as f64 + 10.0) as f32 - 5.0);
    (0..width).fold(Line::new(), |line, i| {
        let base = sample(RAMP, i as f32 / width.saturating_sub(1).max(1) as f32);
        let c = glint.map_or(base, |g| mix(base, SHINE, (-(i as f32 - g).powi(2) / 3.0).exp() * 0.75));
        // a partly filled cell is drawn as a full line in a colour partway to the track's,
        // since a half-length line would leave a gap before the track
        let full = (cells - i as f32).clamp(0.0, 1.0);
        line.push(mix(TRACK, c, full), "━")
    })
}

/// How a progress bar is drawn, for [`Live::bar`](crate::Live::bar) and
/// [`Progress::bar`](crate::Progress::bar).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BarStyle {
    /// A thin line with a glint running along it: [`bar`] and [`anim::bar`](crate::anim::bar). The default.
    #[default]
    Line,
    /// A row of bars like an audio track, lit up as it plays through: [`waveform`] and
    /// [`live_waveform`].
    Waveform,
}

impl BarStyle {
    /// The bar at `fraction`, `t` seconds into its animation.
    pub(crate) fn draw(self, fraction: f32, width: usize, t: f64) -> Line {
        match self {
            BarStyle::Line => live_bar(fraction, width, t),
            BarStyle::Waveform => live_waveform(fraction, width, t),
        }
    }
}

/// How tall the waveform is at column `i`, 0..1: a few slow waves at unrelated speeds plus a
/// little grain, so it looks like a recording but is the same shape every time it's drawn.
fn wave_height(i: usize) -> f32 {
    let x = i as f32;
    let h = 0.45 + 0.3 * (x * 0.55).sin() + 0.18 * (x * 1.7 + 1.3).sin() + 0.1 * (x * 0.13).sin();
    // squared, so most columns sit low and a few peak, like speech or music
    let h = (h + 0.3 * (noise(i as u32, 7) - 0.5)).clamp(0.0, 1.0);
    (h * h * 1.3).clamp(0.08, 1.0)
}

/// Progress as an audio waveform: played columns in berry → blush, the rest dim.
///
/// ```
/// println!("{}", tinsel::waveform(0.4, 30));
/// ```
pub fn waveform(fraction: f32, width: usize) -> Line {
    wave(fraction, width, None)
}

/// [`tinsel::waveform`](crate::waveform) still playing: the bars just behind the playhead bounce, and the playhead
/// itself glows.
pub fn live_waveform(fraction: f32, width: usize, t: f64) -> Line {
    wave(fraction, width, Some(t))
}

fn wave(fraction: f32, width: usize, t: Option<f64>) -> Line {
    let head = self::fraction(fraction) * width as f32;
    (0..width).fold(Line::new(), |line, i| {
        let x = i as f32;
        let mut h = wave_height(i);
        // how much of this column has played, so the edge moves smoothly between cells
        let played = (head - x).clamp(0.0, 1.0);
        if let Some(t) = t.filter(|_| played > 0.0 && head < width as f32) {
            // the last few played columns dance, fading with distance from the head
            let near = (-(head - x - 0.5).max(0.0) / 2.5).exp();
            h = (h + 0.3 * near * (turn(t, 11.0) + x * 1.9).sin()).clamp(0.12, 1.0);
        }
        let glyph = LEVELS[((h * 7.0).round() as usize).min(7)];
        if played <= 0.0 {
            return line.push(TRACK, glyph);
        }
        let base = sample(RAMP, x / width.saturating_sub(1).max(1) as f32);
        let lit = mix(TRACK, base, played);
        let glow = t.map_or(0.0, |_| (-(head - x - 0.5).abs() / 0.8).exp() * 0.7);
        line.push(mix(lit, SHINE, glow), glyph)
    })
}

/// A rounded box with a thin border, for summing up a run: a headline, then details.
///
/// Printed, a card is as wide as what's inside it (never wider than the terminal), so a
/// one-line result gets a snug box; [`fill`](Card::fill) stretches it across the content
/// width instead, and [`width`](Card::width) sets one. Drawn as a widget in an app, it fills
/// the area it's given unless it was given a width of its own or [`fit`](Card::fit).
///
/// ```
/// use tinsel::Card;
///
/// Card::success("deployed")
///     .aside("in 10.0s")
///     .kv("url", "https://my-app.example.com")
///     .kv("commands", "14 registered")
///     .print();
/// ```
#[derive(Clone, Debug, Default)]
pub struct Card {
    headline: Option<Line>,
    rows: Vec<Line>,
    width: Option<usize>,
    title: Option<Line>,
    footer: Option<Line>,
    border: Option<Rgb>,
    sizing: Option<Sizing>,
}

/// How wide a card is when no width is set: chosen with [`Card::fit`] or [`Card::fill`], or
/// left to where it's drawn (fitted when printed, filling its area in an app).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sizing {
    Fit,
    Fill,
}

impl Card {
    /// An empty card. Most cards start from [`Card::success`] or [`Card::failure`] instead.
    pub fn new() -> Self {
        Self::default()
    }

    /// A card headed `● headline` in rose.
    pub fn success(headline: &str) -> Self {
        Card::new().headline(Line::new().push(ROSE, "● ").push(TEXT, headline))
    }

    /// A card headed `✕ headline` in red.
    pub fn failure(headline: &str) -> Self {
        Card::new().headline(Line::new().push(RED, "✕ ").push(TEXT, headline))
    }

    /// Use any line as the headline. A blank line separates it from the rows below.
    #[must_use]
    pub fn headline(mut self, line: Line) -> Self {
        self.headline = Some(line);
        self
    }

    /// Quieter text after the headline, like how long something took.
    #[must_use]
    pub fn aside(mut self, text: &str) -> Self {
        let headline = self.headline.take().unwrap_or_default();
        self.headline = Some(headline.push(MUTED, &format!(" {text}")));
        self
    }

    /// A row of any styled line.
    #[must_use]
    pub fn line(mut self, line: Line) -> Self {
        self.rows.push(line);
        self
    }

    /// An empty row.
    #[must_use]
    pub fn blank(self) -> Self {
        self.line(Line::new())
    }

    /// A `key  value` row with the key muted.
    #[must_use]
    pub fn kv(self, key: &str, value: &str) -> Self {
        self.kv_with(TEXT, key, value)
    }

    /// A `key  value` row with the value in a colour of your choosing.
    #[must_use]
    pub fn kv_with(self, color: Rgb, key: &str, value: &str) -> Self {
        self.line(Line::kv(color, key, value))
    }

    /// Columns wide, border included (default: as wide as what's inside, when printed).
    #[must_use]
    pub fn width(mut self, cols: usize) -> Self {
        self.width = Some(cols);
        self
    }

    /// Text set into the top border, at the left: `╭─ title ───╮`. Bold unless styled otherwise.
    ///
    /// ```
    /// use tinsel::Card;
    ///
    /// Card::new()
    ///     .title("ready to ship")
    ///     .footer("12s")
    ///     .kv("target", "staging")
    ///     .fit()
    ///     .print();
    /// ```
    ///
    /// ```text
    ///   ╭─ ready to ship ─────╮
    ///   │  target    staging  │
    ///   ╰─────────────── 12s ─╯
    /// ```
    #[must_use]
    pub fn title(mut self, title: impl Into<Label>) -> Self {
        self.title = Some(title.into().styled(&|t| crate::style::bold(&paint(TEXT, t))));
        self
    }

    /// Text set into the bottom border, at the right: `╰─── 12s ─╯`. A time, a count down, a
    /// note. Muted unless styled otherwise.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<Label>) -> Self {
        self.footer = Some(footer.into().styled(&|t| paint(MUTED, t)));
        self
    }

    /// Draw the border in this colour, to say how things went at a glance.
    #[must_use]
    pub fn border(mut self, color: Rgb) -> Self {
        self.border = Some(color);
        self
    }

    /// Only as wide as what's inside. Printed cards are already; this is for a card drawn in
    /// an app, which otherwise fills the area it's given.
    #[must_use]
    pub fn fit(mut self) -> Self {
        self.sizing = Some(Sizing::Fit);
        self
    }

    /// As wide as the content width when printed, however little is inside: for a card that
    /// should line up with the full-width output around it.
    ///
    /// ```
    /// use tinsel::Card;
    ///
    /// Card::success("deployed").kv("url", "https://my-app.example.com").fill().print();
    /// ```
    #[must_use]
    pub fn fill(mut self) -> Self {
        self.sizing = Some(Sizing::Fill);
        self
    }

    /// The width that just holds the rows, title and footer, border included.
    fn natural_width(&self) -> usize {
        let rows = self.headline.iter().chain(&self.rows).map(|l| l.width() + 4);
        let labels = self.title.iter().chain(&self.footer).map(|l| l.width() + 6);
        rows.chain(labels).max().unwrap_or(0) + 2
    }

    /// The card as lines, with a blank line above so it sits apart from what came before.
    pub fn lines(&self) -> Block {
        let full = content_width().saturating_sub(2);
        let width = self.width.unwrap_or(match self.sizing {
            Some(Sizing::Fill) => full,
            _ => self.natural_width().min(full),
        });
        let mut out = Block::new();
        out.push("");
        out.extend(self.boxed(width).into_iter().map(|l| format!("  {l}")).collect());
        out
    }

    /// Just the box, `width` columns wide, with no margin or blank line around it.
    pub(crate) fn boxed(&self, width: usize) -> Block {
        let inner = width.saturating_sub(2);
        let border = self.border.unwrap_or(LINE);
        let side = paint(border, "│");
        let mut rows: Vec<&Line> = Vec::new();
        let blank = Line::new();
        if let Some(h) = &self.headline {
            rows.push(h);
            if !self.rows.is_empty() {
                rows.push(&blank);
            }
        }
        rows.extend(&self.rows);

        let mut out = Block::new();
        out.push(edge(border, inner, ('╭', '╮'), self.title.as_ref(), true));
        // a row wider than the box wraps inside it instead of pushing the right border out,
        // keeping two columns of padding on each side
        for row in rows.into_iter().flat_map(|row| row.wrap(inner.saturating_sub(4))) {
            let pad = inner.saturating_sub(2 + row.width());
            out.push(format!("{side}  {row}{}{side}", " ".repeat(pad)));
        }
        out.push(edge(border, inner, ('╰', '╯'), self.footer.as_ref(), false));
        out
    }

    /// The width set with [`width`](Card::width) or [`fit`](Card::fit), if any: what an app
    /// draws it at, where a card with neither fills its area.
    pub(crate) fn fixed_width(&self) -> Option<usize> {
        self.width
            .or((self.sizing == Some(Sizing::Fit)).then(|| self.natural_width()))
    }

    /// Print the card.
    pub fn print(&self) {
        self.lines().print();
    }
}

/// One border of a card, with `label` set into it at the start or the end when it fits.
fn edge(color: Rgb, inner: usize, (left, right): (char, char), label: Option<&Line>, start: bool) -> String {
    let rule = |n: usize| paint(color, &"─".repeat(n));
    let corner = |c: char| paint(color, &c.to_string());
    match label.filter(|l| l.width() + 4 <= inner) {
        None => format!("{}{}{}", corner(left), rule(inner), corner(right)),
        Some(label) if start => format!(
            "{}{} {label} {}{}",
            corner(left),
            rule(1),
            rule(inner - 3 - label.width()),
            corner(right)
        ),
        Some(label) => format!(
            "{}{} {label} {}{}",
            corner(left),
            rule(inner - 3 - label.width()),
            rule(1),
            corner(right)
        ),
    }
}

/// Text for a card's border, from a `&str`, a `String` or a [`Line`]. Plain text takes the
/// border's usual style; a `Line` keeps its own.
#[derive(Clone, Debug)]
pub struct Label(LabelText);

#[derive(Clone, Debug)]
enum LabelText {
    Plain(String),
    Styled(Line),
}

impl Label {
    fn styled(self, style: &dyn Fn(&str) -> String) -> Line {
        match self.0 {
            LabelText::Plain(text) => Line::new().raw(&style(&text)),
            LabelText::Styled(line) => line,
        }
    }
}

impl From<&str> for Label {
    fn from(text: &str) -> Label {
        Label(LabelText::Plain(text.to_string()))
    }
}

impl From<String> for Label {
    fn from(text: String) -> Label {
        Label(LabelText::Plain(text))
    }
}

impl From<Line> for Label {
    fn from(line: Line) -> Label {
        Label(LabelText::Styled(line))
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.lines().fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spinner_keeps_its_width_as_it_turns() {
        crate::set_color_mode(crate::ColorMode::None);
        let mine = Spinner::custom(&["a", "bcd", "ef"], 5);
        for glyphs in [crate::Glyphs::Unicode, crate::Glyphs::Ascii] {
            crate::with_glyphs(glyphs, || {
                for s in Spinner::named().chain([mine]) {
                    for i in 0..200 {
                        let t = i as f64 * 0.037;
                        let frame = s.frame(t).to_string();
                        assert_eq!(crate::text::width(&frame), s.width(), "{s:?} at {t}: {frame:?}");
                        if glyphs == crate::Glyphs::Ascii {
                            assert!(crate::glyphs::for_terminal(&frame).is_ascii(), "{s:?}: {frame:?}");
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn every_spinner_is_found_by_its_name_and_none_share_one() {
        let names: Vec<_> = Spinner::named().map(Spinner::name).collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(names.len(), unique.len(), "{names:?}");
        for s in Spinner::named() {
            assert_eq!(Spinner::from_name(&s.name().to_uppercase()), Some(s));
        }
        assert_eq!(Spinner::from_name("custom"), None);
    }

    #[test]
    fn a_spinner_of_your_own_turns_through_its_frames() {
        crate::set_color_mode(crate::ColorMode::None);
        let s = Spinner::custom(&["a", "bb"], 2);
        assert_eq!(s.width(), 2);
        assert_eq!(s.frame(0.1).to_string(), "a ");
        assert_eq!(s.frame(0.6).to_string(), "bb");
        assert_eq!(s.frame(1.1).to_string(), "a ");
        assert_eq!(
            Spinner::custom(&["x"], 0).frame(9.0).to_string(),
            "x",
            "no frames a second is taken as one"
        );
    }

    #[test]
    fn a_bar_is_one_unbroken_line_whatever_its_fill() {
        crate::set_color_mode(crate::ColorMode::None);
        for f in [0.0, 0.05, 0.1, 0.33, 0.5, 0.51, 0.99, 1.0] {
            assert_eq!(bar(f, 10).to_string(), "━".repeat(10), "{f}");
        }
        let draw = |f| crate::style::with_color_mode(crate::ColorMode::TrueColor, || bar(f, 10).to_string());
        assert_ne!(draw(0.52), draw(0.58), "the leading cell fades in between whole cells");
        assert_eq!(draw(f32::NAN), draw(0.0));
    }

    #[test]
    fn a_waveform_bar_bounces_behind_the_playhead() {
        crate::set_color_mode(crate::ColorMode::None);
        let early = BarStyle::Waveform.draw(0.5, 20, 0.0).to_string();
        let later = BarStyle::Waveform.draw(0.5, 20, 0.3).to_string();
        assert_eq!(crate::text::width(&early), 20);
        assert_ne!(early, later);
    }

    #[test]
    fn a_waveform_of_nan_has_played_nothing() {
        let draw = |f| crate::style::with_color_mode(crate::ColorMode::TrueColor, || waveform(f, 12).to_string());
        assert_eq!(draw(f32::NAN), draw(0.0));
    }

    #[test]
    fn cards_take_titles_of_any_kind_and_print_like_their_lines() {
        crate::set_color_mode(crate::ColorMode::None);
        let card = Card::new()
            .title(String::from("owned"))
            .footer(Line::new().push(ROSE, "styled"))
            .border(crate::palette::SAGE)
            .kv("a", "1")
            .blank()
            .kv("b", "2");
        let out = card.to_string();
        assert!(out.contains("owned") && out.contains("styled"), "{out}");
        assert_eq!(out, card.lines().to_string());
        assert!(crate::output::capture(|| card.print()).contains("owned"));
    }

    #[test]
    fn a_fitted_card_is_as_wide_as_it_needs() {
        let card = Card::new().kv("key", "value").fit();
        assert!(card.fixed_width().is_some_and(|w| w < 30));
    }

    #[test]
    fn a_printed_card_fits_what_is_inside_unless_told_to_fill() {
        crate::set_color_mode(crate::ColorMode::None);
        let snug = Card::success("lint passed").aside("in 4s");
        let top = |card: &Card| card.lines().plain().lines().nth(1).map(crate::text::width);
        // "● lint passed in 4s" plus two spaces of padding each side, inside the border
        assert_eq!(top(&snug), Some(2 + 25));
        let wide = snug.clone().fill();
        assert_eq!(top(&wide), Some(2 + crate::term::content_width() - 2));
        // in an app, a card with neither a width nor fit still fills its area
        assert_eq!(snug.fixed_width(), None);
        assert_eq!(wide.fixed_width(), None);
    }
}
