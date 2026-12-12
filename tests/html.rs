//! Frames and blocks as HTML. The colours only show with colour on, and colour mode is
//! process-wide, so these live in their own file.

use std::sync::{Mutex, MutexGuard};

use tinsel::app::{Frame, Grid, List, Panel, Rect, Size};
use tinsel::{Accent, Block, ColorMode, Theme, palette, set_accent, set_color_mode, set_theme};

/// Colour on and the dark theme, held until the test ends: one test here tries the light
/// theme, and the theme is process-wide too.
fn colour() -> MutexGuard<'static, ()> {
    static THEME: Mutex<()> = Mutex::new(());
    let guard = THEME.lock().unwrap_or_else(|e| e.into_inner());
    set_color_mode(ColorMode::TrueColor);
    set_theme(Theme::Dark);
    set_accent(Accent::Pink);
    guard
}

/// What a cell with a background of its own adds, so it fills its row.
const FILL: &str = ";display:inline-block;height:1.25em;vertical-align:top";

fn hex(c: tinsel::Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

#[test]
fn a_page_is_a_pre_with_a_line_per_row() {
    let _theme = colour();
    let mut f = Frame::new(12, 3);
    f.render(f.area(), Panel::new("hi").body("ok"));
    let page = f.html();
    assert!(page.starts_with("<!DOCTYPE html>\n<html>"), "{page}");
    assert!(page.contains("<meta charset=\"utf-8\">"));
    assert!(page.trim_end().ends_with("</html>"));
    let pre = f.html_pre();
    assert!(page.contains(&pre));
    assert!(pre.starts_with("<pre style=\"") && pre.ends_with("</pre>"));
    assert!(pre.contains("font-family:ui-monospace,monospace"));
    // three rows, so two line breaks, and every span is closed
    assert_eq!(pre.matches('\n').count(), 2);
    assert_eq!(pre.matches("<span").count(), pre.matches("</span>").count());
    // the text is all there, tags aside
    let text = strip_tags(&pre);
    assert_eq!(
        text,
        f.snapshot()
            .plain()
            .lines()
            .map(|l| format!("{l:12}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn text_is_escaped() {
    let _theme = colour();
    let mut f = Frame::new(20, 1);
    f.print(f.area(), 0, "<b>\"a\" & 'b'</b>");
    let pre = f.html_pre();
    assert!(pre.contains("&lt;b&gt;&quot;a&quot; &amp; 'b'&lt;/b&gt;"), "{pre}");
    assert!(!strip_tags(&pre).contains('<'));
}

#[test]
fn colours_and_attributes_become_css() {
    let _theme = colour();
    let mut f = Frame::new(30, 1);
    let text = format!(
        "{} {} {}",
        tinsel::paint(palette::ROSE, "rose"),
        tinsel::bold("loud"),
        tinsel::underline("under")
    );
    f.print(f.area(), 0, &text);
    let pre = f.html_pre();
    assert!(
        pre.contains(&format!("<span style=\"color:{}\">rose </span>", hex(palette::ROSE))),
        "{pre}"
    );
    assert!(pre.contains("<span style=\"font-weight:bold\">loud </span>"), "{pre}");
    assert!(
        pre.contains("<span style=\"text-decoration:underline\">under</span>"),
        "{pre}"
    );
    // the page's own colours are tinsel's text on a dark background
    assert!(pre.contains(&format!("color:{};", hex(palette::TEXT))));
}

#[test]
fn indexed_colours_reverse_and_dim_resolve_to_rgb() {
    let _theme = colour();
    let mut f = Frame::new(10, 1);
    // red, 256-colour 196 (pure red) on 21 (pure blue), and grey 244
    f.print(
        f.area(),
        0,
        "\x1b[31mr\x1b[0m\x1b[38;5;196;48;5;21mx\x1b[0m\x1b[38;5;244mg\x1b[0m",
    );
    let pre = f.html_pre();
    assert!(pre.contains("<span style=\"color:#cd0000\">r</span>"), "{pre}");
    assert!(
        pre.contains(&format!(
            "<span style=\"color:#ff0000;background:#0000ff{FILL}\">x</span>"
        )),
        "{pre}"
    );
    assert!(pre.contains("<span style=\"color:#808080\">g       </span>"), "{pre}");

    let mut f = Frame::new(4, 1);
    f.print(
        f.area(),
        0,
        "\x1b[7;38;2;10;20;30mR\x1b[0m\x1b[2;38;2;200;200;200;48;2;0;0;0md\x1b[0m",
    );
    let pre = f.html_pre();
    // reversed: the text takes the page's background, the cell its ink
    assert!(pre.contains(&format!("background:#0a141e{FILL}\">R</span>")), "{pre}");
    // dim: halfway to the background
    assert!(
        pre.contains(&format!(
            "<span style=\"color:#646464;background:#000000{FILL}\">d</span>"
        )),
        "{pre}"
    );
}

#[test]
fn runs_of_the_same_style_share_a_span() {
    let _theme = colour();
    let mut f = Frame::new(10, 1);
    f.print(
        f.area(),
        0,
        &format!(
            "{}{}",
            tinsel::paint(palette::SAGE, "ab"),
            tinsel::paint(palette::SAGE, "cd")
        ),
    );
    let pre = f.html_pre();
    assert!(pre.contains(">abcd      </span>"), "{pre}");
    assert_eq!(pre.matches("<span").count(), 1);
}

#[test]
fn wide_characters_take_two_columns() {
    let _theme = colour();
    let mut f = Frame::new(6, 1);
    f.print(f.area(), 0, "a日b");
    let pre = f.html_pre();
    assert!(pre.contains(&format!("a{}b", boxed("日", 2))), "{pre}");
    // the cell a wide character covers isn't written again
    assert_eq!(strip_tags(&pre), "a日b  ");
}

#[test]
fn symbols_a_font_may_lack_are_kept_to_their_cell() {
    let _theme = colour();
    let mut f = Frame::new(5, 1);
    f.print(f.area(), 0, "a✧é→");
    let pre = f.html_pre();
    assert!(pre.contains(&format!("a{}é{}", boxed("✧", 1), boxed("→", 1))), "{pre}");
    assert_eq!(strip_tags(&pre), "a✧é→ ");
}

#[test]
fn lines_and_blocks_are_drawn_and_still_copy_as_text() {
    let _theme = colour();
    let mut f = Frame::new(6, 2);
    f.print(f.area(), 0, "╭────╮");
    f.print(f.area(), 1, "▁▄█ ab");
    let pre = f.html_pre();
    // the edge's four lines are one box, drawn as a background; the corners curve, in SVG
    assert!(pre.contains(&format!("{UNSEEN}────</span>")), "{pre}");
    assert!(
        pre.contains(&format!(
            "no-repeat;background-color:inherit\">{}</span>",
            " ".repeat(4)
        )),
        "{pre}"
    );
    assert!(pre.contains("0 50%/100% 1.2px"), "{pre}");
    assert_eq!(pre.matches("<svg").count(), 2, "only the two corners: {pre}");
    assert!(
        pre.contains("0 100%/100% 12.5%") && pre.contains("0 100%/100% 100%"),
        "blocks fill from the bottom"
    );
    assert_eq!(strip_tags(&pre), "╭────╮\n▁▄█ ab");
}

#[test]
fn a_light_theme_gets_a_light_page() {
    let _theme = colour();
    let dark = Frame::new(2, 1).html_pre();
    set_theme(Theme::Light);
    let light = Frame::new(2, 1).html_pre();
    set_theme(Theme::Dark);
    assert_ne!(dark, light);
    assert!(light.contains("background:#fdfafc"), "{light}");
}

#[test]
fn a_frame_with_a_background_gets_a_page_of_it() {
    let _theme = colour();
    let mut f = Frame::new(4, 2);
    f.set_background(tinsel::Rgb(21, 17, 15));
    f.print(f.area(), 0, "hi");
    let page = f.html();
    let pre = f.html_pre();
    assert!(
        page.contains("<body style=\"margin:0;padding:16px;background:#15110f\">"),
        "{page}"
    );
    assert!(
        pre.starts_with("<pre style=\"") && pre.contains("background:#15110f;"),
        "{pre}"
    );
    // the cells are the page's own colour, so they need no background of their own
    assert!(!pre.contains("<span style=\"background:#15110f"), "{pre}");
}

#[test]
fn backgrounds_fill_their_rows() {
    let _theme = colour();
    let mut f = Frame::new(4, 2);
    f.print(f.area(), 0, "ab");
    f.tint(Rect::new(0, 0, 4, 2), tinsel::Rgb(60, 30, 20));
    let pre = f.html_pre();
    // two rows tinted the same, each a block as tall as the row, so nothing shows between them
    let row = format!("<span style=\"background:#3c1e14{FILL}\">");
    assert_eq!(pre.matches(&row).count(), 2, "{pre}");
    // text with no background of its own stays inline
    let mut plain = Frame::new(2, 1);
    plain.print(plain.area(), 0, "ab");
    let pre = plain.html_pre();
    assert!(!pre.contains(FILL) && !pre.contains("<span"), "{pre}");
}

#[test]
fn blocks_become_pages_too() {
    let _theme = colour();
    let block = Block::from(vec![tinsel::paint(palette::AMBER, "warn"), "a\tb & c".to_string()]);
    let pre = block.html_pre();
    assert!(
        pre.contains(&format!("<span style=\"color:{}\">warn   </span>", hex(palette::AMBER))),
        "{pre}"
    );
    // as wide as its widest line, tabs and all
    assert_eq!(strip_tags(&pre), "warn   \na b &amp; c");
    assert!(block.html().contains(&pre));
}

#[test]
fn a_whole_screen_draws() {
    let _theme = colour();
    let mut f = Frame::new(40, 8);
    let [left, right] = f.area().columns([Size::Fixed(14), Size::Fill(1)]);
    f.render(left, Panel::new("hosts").body(List::new(["api", "web"]).selected(0)));
    f.render(right, Grid::new(["name", "n"]).row(["api", "1"]).row(["web", "2"]));
    f.tint(Rect::new(0, 7, 40, 1), palette::BERRY);
    let pre = f.html_pre();
    assert!(pre.contains(&format!("background:{}", hex(palette::BERRY))), "{pre}");
    assert_eq!(pre.matches('\n').count(), 7);
}

/// What keeps the spaces that give a drawn or boxed cell its width out of a copy.
const UNSELECTABLE: &str = "-webkit-user-select:none;user-select:none";
/// Characters under a drawn shape: copied, but taking no room.
const UNSEEN: &str = "<span style=\"font-size:0\">";

/// A character kept to `cols` cells.
fn boxed(c: &str, cols: usize) -> String {
    format!(
        "<span style=\"position:relative\"><span style=\"position:absolute;width:100%;text-align:center\">\
         {c}</span><span style=\"{UNSELECTABLE}\">{}</span></span>",
        " ".repeat(cols)
    )
}

#[test]
fn boxes_take_their_width_from_the_font_not_ch() {
    let _theme = colour();
    let mut f = Frame::new(8, 2);
    f.print(f.area(), 0, "ab──▅▅→c");
    f.print(f.area(), 1, "abcdefgh");
    let pre = f.html_pre();
    // CSS rounds 1ch but not the font's advance, so a box sized in ch would drift from text
    assert!(!pre.contains("ch;"), "{pre}");
    // every cell is a space or a character in the font: eight per row, as the text row has
    let row = pre.lines().next().unwrap();
    let cells = row.matches(UNSELECTABLE).count();
    assert_eq!(cells, 3, "the line, the blocks and the arrow: {row}");
    assert_eq!(strip_tags(&pre), "ab──▅▅→c\nabcdefgh");
}

/// The text of some HTML as it copies: tags left out (entities kept), and the spaces that
/// only give boxes their width left out too.
fn strip_tags(html: &str) -> String {
    // the spaces sit in a span of their own with nothing else inside it but a drawing
    let mut html = html.to_string();
    while let Some(style) = html.find(UNSELECTABLE) {
        let open = html[..style].rfind("<span").unwrap();
        let end = style + html[style..].find("</span>").unwrap() + "</span>".len();
        html.replace_range(open..end, "");
    }
    let html = html.as_str();
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}
