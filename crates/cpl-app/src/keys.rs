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
    let key_size = label_size * 0.9;
    let row = text_size * 1.75;
    let cap = text_size * 1.25;
    let cap_pad = cap * 0.3;
    let cap_gap = cap * 0.25;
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

    let cap_width =
        |key: &str| (measure.width(key, key_size, 500, Face::System) + 2.0 * cap_pad).max(cap);
    let caps_width = |keys: &[&str]| {
        keys.iter().map(|key| cap_width(key)).sum::<f32>()
            + cap_gap * keys.len().saturating_sub(1) as f32
    };
    // One key column for every group, so descriptions share a left edge.
    let keys_column = GROUPS
        .iter()
        .flat_map(|(_, rows)| rows.iter())
        .map(|(keys, _)| caps_width(keys))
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
            let mut key_x = x;
            for key in *keys {
                let w = cap_width(key);
                out.shapes.push(Shape {
                    group: 0,
                    x: key_x,
                    y: centre - cap / 2.0,
                    width: w,
                    height: cap,
                    radius: cap * 0.22,
                    stroke: Some(1.0),
                    ink: Ink::Faint,
                });
                let key_width = measure.width(key, key_size, 500, Face::System);
                out.text.push(text(
                    key,
                    key_x + (w - key_width) / 2.0,
                    centre + key_size * 0.36,
                    key_size,
                    500,
                    Face::System,
                    0.0,
                    Ink::Soft,
                ));
                key_x += w + cap_gap;
            }
            out.text.push(text(
                what,
                x + keys_column,
                centre + text_size * 0.36,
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
