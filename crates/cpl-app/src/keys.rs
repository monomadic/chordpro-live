//! The keys screen (`?`): every key the viewer answers, grouped as a player
//! thinks of them. The Figma "Manuscript" page's "Keys" frame.
//!
//! `GROUPS` is the one list of keys shown to the player, so a key added to
//! the viewer is added here.

use crate::{Config, Face, Frame, Ink, Measure, Polarity, Shape, Text};

/// The keys of one row, each drawn as a cap, and what they do.
pub type Row = (&'static [&'static str], &'static str);

/// A heading and its rows.
pub const GROUPS: &[(&str, &[Row])] = &[
    (
        "Song",
        &[
            (&["N", "P"], "Next, previous song"),
            (&["←", "→"], "The same"),
            (&["/"], "Search the library"),
            (&["E"], "Edit the song file"),
            (&["Q"], "Quit"),
        ],
    ),
    (
        "Key",
        &[
            (&["]"], "Up a semitone"),
            (&["["], "Down a semitone"),
            (&["0"], "As written"),
        ],
    ),
    (
        "Page",
        &[
            (&["↑", "↓"], "Scroll, or turn a page"),
            (&["Space"], "A screen down"),
            (&["Home", "End"], "Top, bottom"),
            (&["V"], "Scroll or pages"),
            (&["T"], "Show or fold tablature"),
            (&["C"], "The song's chords, large"),
            (&["I"], "Black on white, or white on black"),
            (&["F"], "Full screen"),
        ],
    ),
];

/// How a key is drawn wherever the viewer shows one: an outlined cap with
/// the key centred in it. This screen and the status strips' hints both draw
/// through it, so a key looks the same in each.
#[derive(Debug, Clone, Copy)]
pub struct Caps {
    /// A cap's height, and its least width.
    pub height: f32,
    /// Either side of a key wider than that.
    pub pad: f32,
    /// Between the caps of one row.
    pub gap: f32,
    pub key_size: f32,
}

impl Caps {
    /// The caps of this screen; `scale` shrinks them for a smaller strip.
    pub fn new(config: &Config, scale: f32) -> Self {
        let height = config.search_text_size * 1.25 * scale;
        Self {
            height,
            pad: height * 0.3,
            gap: height * 0.25,
            key_size: config.search_label_size * 0.9 * scale,
        }
    }

    fn key_width(&self, key: &str, measure: &dyn Measure) -> f32 {
        measure.width(key, self.key_size, 500, Face::System)
    }

    pub fn width(&self, key: &str, measure: &dyn Measure) -> f32 {
        (self.key_width(key, measure) + 2.0 * self.pad).max(self.height)
    }

    /// The width of `keys` set side by side.
    pub fn row_width(&self, keys: &[&str], measure: &dyn Measure) -> f32 {
        keys.iter().map(|key| self.width(key, measure)).sum::<f32>()
            + self.gap * keys.len().saturating_sub(1) as f32
    }

    /// Draws `keys` from `x` rightwards, centred on the height `centre`.
    pub fn draw(
        &self,
        keys: &[&str],
        mut x: f32,
        centre: f32,
        measure: &dyn Measure,
        text: &mut Vec<Text>,
        shapes: &mut Vec<Shape>,
    ) {
        for key in keys {
            let w = self.width(key, measure);
            shapes.push(Shape {
                group: 0,
                x,
                y: centre - self.height / 2.0,
                width: w,
                height: self.height,
                radius: self.height * 0.22,
                stroke: Some(1.0),
                ink: Ink::Faint,
            });
            text.push(Text {
                group: 0,
                content: (*key).to_owned(),
                x: x + (w - self.key_width(key, measure)) / 2.0,
                baseline: centre + self.key_size * TEXT_CENTRE,
                size: self.key_size,
                weight: 500,
                face: Face::System,
                tracking: 0.0,
                ink: Ink::Soft,
            });
            x += w + self.gap;
        }
    }
}

/// How far under its optical centre a line of text has its baseline, in em.
const TEXT_CENTRE: f32 = 0.36;

/// One line of key hints for a status strip: each row's caps, then what
/// they do. Laid out from x 0 on baseline 0; `place` sets it on a page.
#[derive(Debug, Clone)]
pub struct Strip {
    pub width: f32,
    text: Vec<Text>,
    shapes: Vec<Shape>,
}

impl Strip {
    /// `rows` in order, their words at `text_size` in soft ink.
    pub fn new(rows: &[Row], caps: &Caps, text_size: f32, measure: &dyn Measure) -> Self {
        let (mut text, mut shapes) = (Vec::new(), Vec::new());
        let centre = -text_size * TEXT_CENTRE;
        let mut x = 0.0;
        for (i, (keys, what)) in rows.iter().enumerate() {
            if i > 0 {
                x += text_size * 1.4;
            }
            caps.draw(keys, x, centre, measure, &mut text, &mut shapes);
            x += caps.row_width(keys, measure) + text_size * 0.5;
            text.push(Text {
                group: 0,
                content: (*what).to_owned(),
                x,
                baseline: 0.0,
                size: text_size,
                weight: 400,
                face: Face::System,
                tracking: 0.0,
                ink: Ink::Soft,
            });
            x += measure.width(what, text_size, 400, Face::System);
        }
        Self {
            width: x,
            text,
            shapes,
        }
    }

    /// The strip `scale` times its size, ending at `right` on `baseline`,
    /// in the scroll group `group`.
    pub fn place(
        &self,
        right: f32,
        baseline: f32,
        scale: f32,
        group: usize,
        text: &mut Vec<Text>,
        shapes: &mut Vec<Shape>,
    ) {
        let left = right - self.width * scale;
        text.extend(self.text.iter().map(|t| Text {
            group,
            x: left + t.x * scale,
            baseline: baseline + t.baseline * scale,
            size: t.size * scale,
            ..t.clone()
        }));
        shapes.extend(self.shapes.iter().map(|s| Shape {
            group,
            x: left + s.x * scale,
            y: baseline + s.y * scale,
            width: s.width * scale,
            height: s.height * scale,
            radius: s.radius * scale,
            ..s.clone()
        }));
    }
}

/// The keys screen at `width` by `height` points.
pub fn frame(
    width: f32,
    height: f32,
    polarity: Polarity,
    config: &Config,
    measure: &dyn Measure,
) -> Frame {
    let c = config;
    let text_size = c.search_text_size;
    let label_size = c.search_label_size;
    let row = text_size * 1.75;
    let caps = Caps::new(c, 1.0);
    let mut out = Frame {
        width,
        height,
        polarity,
        text: Vec::new(),
        shapes: Vec::new(),
        fits: true,
        columns: 0,
        ladder_step: 0,
        toggles: Vec::new(),
        clip: None,
    };
    let text = |content: &str, x, baseline, size, weight, face, tracking, ink| Text {
        group: 0,
        content: content.to_owned(),
        x,
        baseline,
        size,
        weight,
        face,
        tracking,
        ink,
    };
    let rule = |y: f32| Shape {
        group: 0,
        x: c.margin_x,
        y,
        width: width - 2.0 * c.margin_x,
        height: c.header_rule * c.header_size,
        radius: 0.0,
        stroke: None,
        ink: Ink::Strong,
    };

    // The heading, set as a song's title is, and how to leave.
    let title_size = c.search_query_size;
    let title_baseline = c.margin_top + title_size;
    out.text.push(text(
        "Keys",
        c.margin_x,
        title_baseline,
        title_size,
        600,
        Face::Serif,
        0.0,
        Ink::Strong,
    ));
    let leave = "? or Esc closes";
    let leave_width = measure.width(leave, label_size, 400, Face::System);
    out.text.push(text(
        leave,
        width - c.margin_x - leave_width,
        title_baseline,
        label_size,
        400,
        Face::System,
        0.0,
        Ink::Soft,
    ));
    let rule_y = title_baseline + title_size * 0.5;
    out.shapes.push(rule(rule_y));

    // One key column for every group, so descriptions share a left edge.
    let keys_column = GROUPS
        .iter()
        .flat_map(|(_, rows)| rows.iter())
        .map(|(keys, _)| caps.row_width(keys, measure))
        .fold(0.0, f32::max)
        + text_size;
    let group_width = |rows: &[Row]| {
        keys_column
            + rows
                .iter()
                .map(|(_, what)| measure.width(what, text_size, 400, Face::System))
                .fold(0.0, f32::max)
    };
    let top = rule_y + row;
    let bottom = height - c.margin_bottom;
    let (mut x, mut y, mut column_width) = (c.margin_x, top, 0.0_f32);
    // Side by side when the window is wide enough for every group, as the
    // mock sets them; otherwise down the page, a new column only when the
    // next group would pass the bottom margin.
    let gutter = 2.5 * text_size;
    let abreast = GROUPS
        .iter()
        .map(|(_, rows)| group_width(rows))
        .sum::<f32>()
        + gutter * (GROUPS.len() - 1) as f32
        <= width - 2.0 * c.margin_x;
    for (name, rows) in GROUPS {
        let group_height = row * (rows.len() + 1) as f32;
        if y > top && (abreast || y + group_height > bottom) {
            x += column_width + gutter;
            y = top;
            column_width = 0.0;
        }
        column_width = column_width.max(group_width(rows));
        out.columns = out.columns.max(1);
        out.text.push(text(
            &name.to_uppercase(),
            x,
            y + label_size,
            label_size,
            600,
            Face::System,
            c.label_tracking,
            Ink::Strong,
        ));
        y += row;
        for (keys, what) in *rows {
            let centre = y + row / 2.0;
            caps.draw(keys, x, centre, measure, &mut out.text, &mut out.shapes);
            out.text.push(text(
                what,
                x + keys_column,
                centre + text_size * TEXT_CENTRE,
                text_size,
                400,
                Face::System,
                0.0,
                Ink::Strong,
            ));
            y += row;
        }
        y += row * 0.75;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed;
    impl Measure for Fixed {
        fn width(&self, text: &str, size_pt: f32, _: u16, _: Face) -> f32 {
            text.chars().count() as f32 * size_pt * 0.5
        }
    }

    #[test]
    fn every_key_and_what_it_does_is_on_the_screen_inside_the_margins() {
        let config = Config::default();
        let frame = frame(980.0, 720.0, Polarity::Light, &config, &Fixed);
        for (name, rows) in GROUPS {
            assert!(frame.text.iter().any(|t| t.content == name.to_uppercase()));
            for (keys, what) in *rows {
                assert!(frame.text.iter().any(|t| t.content == *what));
                for key in *keys {
                    assert!(frame.text.iter().any(|t| t.content == *key));
                }
            }
        }
        for text in &frame.text {
            assert!(text.x >= config.margin_x && text.baseline <= 720.0 - config.margin_bottom);
        }
    }

    #[test]
    fn a_status_strip_draws_a_key_as_this_screen_does() {
        let config = Config::default();
        let screen = frame(980.0, 720.0, Polarity::Light, &config, &Fixed);
        let strip = Strip::new(
            &[(&["Space"], "turn"), (&["C"], "chords")],
            &Caps::new(&config, 1.0),
            12.0,
            &Fixed,
        );
        let (mut text, mut shapes) = (Vec::new(), Vec::new());
        strip.place(900.0, 700.0, 1.0, 0, &mut text, &mut shapes);
        assert_eq!(text.len(), 4);
        for (key, cap) in ["Space", "C"].into_iter().zip(&shapes) {
            let on = |texts: &[Text]| texts.iter().find(|t| t.content == key).cloned().unwrap();
            let (here, there) = (on(&text), on(&screen.text));
            assert_eq!(
                (here.size, here.weight, here.face, here.ink),
                (there.size, there.weight, there.face, there.ink)
            );
            let on_screen = screen
                .shapes
                .iter()
                .find(|s| {
                    s.stroke.is_some()
                        && (s.x..s.x + s.width).contains(&there.x)
                        && (s.y..s.y + s.height).contains(&there.baseline)
                })
                .expect("the key's cap");
            assert_eq!(
                (cap.width, cap.height, cap.radius, cap.stroke, cap.ink),
                (
                    on_screen.width,
                    on_screen.height,
                    on_screen.radius,
                    on_screen.stroke,
                    on_screen.ink
                )
            );
            // The key sits in its cap as it does there.
            assert!((here.x - cap.x - (there.x - on_screen.x)).abs() < 1e-3);
            assert!((here.baseline - cap.y - (there.baseline - on_screen.y)).abs() < 1e-3);
        }
        assert!(text.iter().all(|t| t.x + 1e-3 >= 900.0 - strip.width));
    }

    #[test]
    fn groups_sit_side_by_side_when_the_window_is_wide_and_stack_when_it_is_not() {
        let config = Config::default();
        let headings = |f: &Frame| -> Vec<(f32, f32)> {
            f.text
                .iter()
                .filter(|t| t.tracking > 0.0)
                .map(|t| (t.x, t.baseline))
                .collect()
        };
        let wide = headings(&frame(980.0, 720.0, Polarity::Light, &config, &Fixed));
        assert!(wide.windows(2).all(|w| w[1].0 > w[0].0 && w[1].1 == w[0].1));
        let narrow = headings(&frame(420.0, 900.0, Polarity::Light, &config, &Fixed));
        assert!(
            narrow
                .windows(2)
                .all(|w| w[1].0 == w[0].0 && w[1].1 > w[0].1)
        );
    }
}
