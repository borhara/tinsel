//! Drawing in braille: lines, points, circles and boxes at two dots across and four down a cell.

use super::{Frame, Rect, Widget};
use crate::style::palette::ROSE;
use crate::style::{Rgb, paint};

/// What's been drawn on a [`Canvas`], in its own units.
#[derive(Clone, Debug)]
enum Shape {
    Line((f64, f64), (f64, f64)),
    Points(Vec<(f64, f64)>),
    Circle((f64, f64), f64),
    Rect((f64, f64), (f64, f64)),
    Label((f64, f64), String),
}

/// A surface to draw on in braille, each cell two dots across and four down, so a line can
/// slope smoothly where whole cells would step. Shapes are placed in the canvas's own units,
/// from [`x_bounds`](Canvas::x_bounds) on the left to the right edge and from
/// [`y_bounds`](Canvas::y_bounds) at the bottom to the top, so the same drawing fits any
/// area. A cell takes the colour of whatever was drawn in it last.
///
/// ```
/// use tinsel::app::{Canvas, Frame};
/// use tinsel::Rgb;
///
/// tinsel::set_color_mode(tinsel::ColorMode::None);
/// let canvas = Canvas::new()
///     .x_bounds(0.0, 3.0)
///     .y_bounds(0.0, 3.0)
///     .line((0.0, 0.0), (3.0, 3.0), Rgb(255, 120, 180));
/// let mut frame = Frame::new(2, 1);
/// frame.render(frame.area(), canvas);
/// assert_eq!(frame.snapshot().plain(), "⡠⠊");
/// ```
#[derive(Clone, Debug)]
pub struct Canvas {
    x: (f64, f64),
    y: (f64, f64),
    shapes: Vec<(Shape, Rgb)>,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas::new()
    }
}

impl Canvas {
    /// An empty canvas running from 0 to 1 across and up.
    pub fn new() -> Self {
        Canvas {
            x: (0.0, 1.0),
            y: (0.0, 1.0),
            shapes: Vec::new(),
        }
    }

    /// The units at the left and right edges.
    #[must_use]
    pub fn x_bounds(mut self, left: f64, right: f64) -> Self {
        self.x = (left, right);
        self
    }

    /// The units at the bottom and top edges: up is up, as on a chart.
    #[must_use]
    pub fn y_bounds(mut self, bottom: f64, top: f64) -> Self {
        self.y = (bottom, top);
        self
    }

    /// A straight line from `from` to `to`.
    #[must_use]
    pub fn line(mut self, from: (f64, f64), to: (f64, f64), color: Rgb) -> Self {
        self.shapes.push((Shape::Line(from, to), color));
        self
    }

    /// Lines joining each point to the next, as a chart's series.
    #[must_use]
    pub fn path(mut self, points: impl IntoIterator<Item = (f64, f64)>, color: Rgb) -> Self {
        let points: Vec<_> = points.into_iter().collect();
        for pair in points.windows(2) {
            self.shapes.push((Shape::Line(pair[0], pair[1]), color));
        }
        if let [only] = points[..] {
            self.shapes.push((Shape::Points(vec![only]), color));
        }
        self
    }

    /// A dot at each point.
    #[must_use]
    pub fn points(mut self, points: impl IntoIterator<Item = (f64, f64)>, color: Rgb) -> Self {
        self.shapes.push((Shape::Points(points.into_iter().collect()), color));
        self
    }

    /// The outline of a circle around `center`, `radius` units across in x. A cell is about
    /// twice as tall as it is wide, so it's round on screen when the bounds keep that shape.
    #[must_use]
    pub fn circle(mut self, center: (f64, f64), radius: f64, color: Rgb) -> Self {
        self.shapes.push((Shape::Circle(center, radius), color));
        self
    }

    /// The outline of a box from one corner to the other.
    #[must_use]
    pub fn rect(mut self, from: (f64, f64), to: (f64, f64), color: Rgb) -> Self {
        self.shapes.push((Shape::Rect(from, to), color));
        self
    }

    /// Text with its first letter in the cell at `at`, drawn over the dots. Styled text is
    /// fine, and `color` is for what isn't styled.
    #[must_use]
    pub fn label(mut self, at: (f64, f64), text: impl Into<String>, color: Rgb) -> Self {
        self.shapes.push((Shape::Label(at, text.into()), color));
        self
    }
}

/// Which bit of a braille character each dot is, by its row then column in the cell.
const DOTS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

/// The dots of an area, and the colour of each cell.
struct Dots {
    width: usize,
    height: usize,
    cells: Vec<(u8, Option<Rgb>)>,
}

impl Dots {
    fn set(&mut self, x: i64, y: i64, color: Rgb) {
        let (w, h) = (self.width as i64 * 2, self.height as i64 * 4);
        if !(0..w).contains(&x) || !(0..h).contains(&y) {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        let cell = &mut self.cells[y / 4 * self.width + x / 2];
        cell.0 |= DOTS[y % 4][x % 2];
        cell.1 = Some(color);
    }

    /// Every dot on the way from one to the other, ends included, of the part of the line
    /// that crosses the area.
    fn line(&mut self, from: (f64, f64), to: (f64, f64), color: Rgb) {
        if ![from.0, from.1, to.0, to.1].iter().all(|v| v.is_finite()) {
            return;
        }
        let Some((from, to)) = clip(
            from,
            to,
            ((self.width * 2) as f64 - 1.0, (self.height * 4) as f64 - 1.0),
        ) else {
            return;
        };
        let ((x0, y0), (x1, y1)) = (round(from), round(to));
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }
}

fn round((x, y): (f64, f64)) -> (i64, i64) {
    (x.round() as i64, y.round() as i64)
}

/// The part of the line from `a` to `b` between 0 and `max` both ways, if any of it is
/// (Liang and Barsky's way).
fn clip(a: (f64, f64), b: (f64, f64), max: (f64, f64)) -> Option<((f64, f64), (f64, f64))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a.0), (dx, max.0 - a.0), (-dy, a.1), (dy, max.1 - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }
        if t0 > t1 {
            return None;
        }
    }
    Some(((a.0 + t0 * dx, a.1 + t0 * dy), (a.0 + t1 * dx, a.1 + t1 * dy)))
}

impl Canvas {
    /// Where a point in the canvas's units lands, in dots from the top left.
    fn dot(&self, area: Rect, (x, y): (f64, f64)) -> (f64, f64) {
        let (w, h) = ((area.width * 2) as f64, (area.height * 4) as f64);
        let fx = (x - self.x.0) / (self.x.1 - self.x.0);
        let fy = (y - self.y.0) / (self.y.1 - self.y.0);
        (fx * (w - 1.0), (1.0 - fy) * (h - 1.0))
    }
}

impl Widget for Canvas {
    fn render(&self, area: Rect, frame: &mut Frame) {
        if area.is_empty() {
            return;
        }
        let mut dots = Dots {
            width: area.width,
            height: area.height,
            cells: vec![(0, None); area.width * area.height],
        };
        let mut labels = Vec::new();
        for (shape, color) in &self.shapes {
            let color = *color;
            match shape {
                Shape::Line(a, b) => dots.line(self.dot(area, *a), self.dot(area, *b), color),
                Shape::Points(ps) => {
                    for p in ps {
                        let (x, y) = self.dot(area, *p);
                        if x.is_finite() && y.is_finite() {
                            let (x, y) = round((x.clamp(-1.0, 1e6), y.clamp(-1.0, 1e6)));
                            dots.set(x, y, color);
                        }
                    }
                }
                Shape::Rect((x0, y0), (x1, y1)) => {
                    let corners = [(*x0, *y0), (*x1, *y0), (*x1, *y1), (*x0, *y1)].map(|p| self.dot(area, p));
                    for i in 0..4 {
                        dots.line(corners[i], corners[(i + 1) % 4], color);
                    }
                }
                Shape::Circle(c, r) => {
                    let (cx, cy) = self.dot(area, *c);
                    let rx = (self.dot(area, (c.0 + r, c.1)).0 - cx).abs();
                    // a cell is about twice as tall as it is wide and has twice as many dots down, so equal
                    // dot counts in each direction come out round on screen
                    let steps = ((rx * 8.0) as usize).clamp(8, 4096);
                    let at = |i: usize| {
                        let a = i as f64 / steps as f64 * std::f64::consts::TAU;
                        (cx + rx * a.cos(), cy + rx * a.sin())
                    };
                    for i in 0..steps {
                        dots.line(at(i), at(i + 1), color);
                    }
                }
                Shape::Label(at, text) => {
                    let (x, y) = self.dot(area, *at);
                    if x.is_finite() && y.is_finite() {
                        labels.push((round((x.clamp(-1.0, 1e6), y.clamp(-1.0, 1e6))), text, color));
                    }
                }
            }
        }
        let ascii = crate::glyphs::ascii();
        for y in 0..area.height {
            let mut line = String::new();
            let mut gap = 0;
            for x in 0..area.width {
                let (bits, color) = dots.cells[y * area.width + x];
                if bits == 0 {
                    gap += 1;
                    continue;
                }
                line.extend(std::iter::repeat_n(' ', gap));
                gap = 0;
                let glyph = if ascii {
                    match bits.count_ones() {
                        1..=2 => '.',
                        3..=5 => ':',
                        _ => '#',
                    }
                } else {
                    char::from_u32(0x2800 + bits as u32).unwrap_or(' ')
                };
                line.push_str(&paint(color.unwrap_or(ROSE), glyph.encode_utf8(&mut [0; 4])));
            }
            if !line.is_empty() {
                frame.print(area.row(y), 0, &line);
            }
        }
        for ((x, y), text, color) in labels {
            let (col, row) = (x.div_euclid(2), y.div_euclid(4));
            if col < 0 || row < 0 || col as usize >= area.width || row as usize >= area.height {
                continue;
            }
            let at = area.row(row as usize);
            let at = Rect::new(at.x + col as usize, at.y, at.width - col as usize, 1);
            frame.print(at, 0, &paint(color, text));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PINK: Rgb = Rgb(255, 120, 180);

    fn draw(canvas: Canvas, w: usize, h: usize) -> String {
        crate::set_color_mode(crate::ColorMode::None);
        let mut frame = Frame::new(w, h);
        frame.render(frame.area(), canvas);
        frame.snapshot().plain()
    }

    #[test]
    fn a_flat_line_fills_the_bottom_dots_and_a_tall_one_the_left() {
        let flat = Canvas::new().line((0.0, 0.0), (1.0, 0.0), PINK);
        assert_eq!(draw(flat, 3, 1), "⣀⣀⣀");
        let tall = Canvas::new().line((0.0, 0.0), (0.0, 1.0), PINK);
        assert_eq!(draw(tall, 2, 2), "⡇\n⡇");
    }

    #[test]
    fn a_box_is_closed_and_up_is_up() {
        let boxed = Canvas::new().rect((0.0, 0.0), (1.0, 1.0), PINK);
        assert_eq!(draw(boxed, 2, 1), "⣏⣹");
        let high = Canvas::new().points([(0.0, 1.0)], PINK);
        assert_eq!(draw(high, 1, 1), "⠁");
    }

    #[test]
    fn a_path_joins_its_points_and_a_lone_point_is_a_dot() {
        let path = Canvas::new().path([(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)], PINK);
        assert_eq!(draw(path, 3, 1), "⡠⠊⢆");
        let lone = Canvas::new().path([(1.0, 0.0)], PINK);
        assert_eq!(draw(lone, 1, 1), "⢀");
    }

    #[test]
    fn a_circle_goes_all_the_way_round() {
        let drawn = draw(
            Canvas::new()
                .x_bounds(-1.0, 1.0)
                .y_bounds(-1.0, 1.0)
                .circle((0.0, 0.0), 0.9, PINK),
            8,
            4,
        );
        let rows: Vec<&str> = drawn.lines().collect();
        assert_eq!(rows.len(), 4, "{drawn}");
        assert!(rows.iter().all(|r| !r.trim().is_empty()), "{drawn}");
        assert!(
            rows[1].trim().chars().count() < rows[1].len(),
            "hollow in the middle: {drawn}"
        );
    }

    #[test]
    fn what_falls_outside_is_left_off_and_far_lines_still_end() {
        let far = Canvas::new()
            .line((0.0, 0.5), (1e12, 0.5), PINK)
            .points([(5.0, 5.0)], PINK);
        assert_eq!(draw(far, 2, 1), "⠤⠤");
    }

    #[test]
    fn bounds_with_no_width_and_points_that_are_nan_draw_nothing() {
        let flat = Canvas::new().x_bounds(1.0, 1.0).line((0.0, 0.0), (1.0, 1.0), PINK);
        assert_eq!(draw(flat, 2, 1), "");
        let nan = Canvas::new()
            .line((f64::NAN, 0.0), (1.0, 1.0), PINK)
            .points([(f64::NAN, 0.0)], PINK);
        assert_eq!(draw(nan, 2, 1), "");
    }

    #[test]
    fn labels_sit_over_the_dots() {
        let labelled = Canvas::new()
            .line((0.0, 0.0), (1.0, 0.0), PINK)
            .label((0.0, 0.0), "lo", PINK);
        assert_eq!(draw(labelled, 4, 1), "lo⣀⣀");
    }

    #[test]
    fn ascii_counts_the_dots() {
        let flat = Canvas::new().rect((0.0, 0.0), (1.0, 1.0), PINK);
        let drawn = crate::with_glyphs(crate::Glyphs::Ascii, || draw(flat, 2, 1));
        assert_eq!(drawn, "##");
    }
}
