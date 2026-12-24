//! The chords screen (`c`): a fingering diagram for every chord in the
//! current song, large enough to read from the stand. The Figma file's
//! "Chords" frame.
//!
//! It is the header's diagram row drawn again at a larger unit, so it
//! follows the live transpose and the song's `{define}`s as the page does.

use crate::{App, Face, Frame, Ink, Measure, Shape, Text, keys};

/// Between the parts of the line under the heading and of the note.
const SEPARATOR: &str = "  ·  ";
/// Between the status strip's items, as on the song page.
const STATUS_SEPARATOR: &str = "   ·   ";
/// The status strip's key hints.
const HINTS: &[keys::Row] = &[(&["[", "]"], "transpose"), (&["C", "Esc"], "back")];

impl App {
    /// The chords screen at `width` by `height` points. Diagrams take the
    /// largest unit from `chords_size` down to the header's at which every
    /// row fits between the heading and the status strip.
    pub fn chords(&self, width: f32, height: f32, measure: &dyn Measure) -> Frame {
        let c = &self.config;
        let song = &self.song;
        let header = &self.measured.header;
        let text_size = c.search_text_size;
        let note_size = c.search_label_size;
        let mut out = Frame {
            width,
            height,
            polarity: self.polarity,
            text: Vec::new(),
            shapes: Vec::new(),
            fits: true,
            columns: 1,
            ladder_step: 0,
            toggles: Vec::new(),
            clip: None,
        };
        let text = |content: String, x, baseline, size, weight, face, ink| Text {
            group: 0,
            content,
            x,
            baseline,
            size,
            weight,
            face,
            tracking: 0.0,
            ink,
        };
        let content_width = width - 2.0 * c.margin_x;

        // The heading, set as a song's title is, and whose chords these are.
        let title_size = c.search_query_size;
        let title_baseline = c.margin_top + title_size;
        out.text.push(text(
            "Chords".into(),
            c.margin_x,
            title_baseline,
            title_size,
            600,
            Face::Serif,
            Ink::Strong,
        ));
        let mut byline = vec![song.first_meta("title").unwrap_or("Untitled").to_owned()];
        let key = self.key_status("", true);
        if !key.is_empty() {
            byline.push(key);
        }
        if let Some(tuning) = song.first_meta("tuning").map(str::trim)
            && !tuning.is_empty()
        {
            byline.push(format!("tuning {tuning}"));
        }
        let byline_baseline = title_baseline + text_size * 1.6;
        out.text.push(text(
            byline.join(SEPARATOR),
            c.margin_x,
            byline_baseline,
            text_size,
            400,
            Face::SerifItalic,
            Ink::Soft,
        ));
        let rule_y = byline_baseline + text_size * 0.55;
        out.shapes.push(Shape {
            group: 0,
            x: c.margin_x,
            y: rule_y,
            width: content_width,
            height: c.header_rule * c.header_size,
            radius: 0.0,
            stroke: None,
            ink: Ink::Strong,
        });

        // The status strip, where the song page has its own.
        let status_size = c.status_size * c.header_size;
        let status_baseline = height - c.margin_bottom - c.status_drop * c.header_size;
        let count = header.diagrams.len();
        let left = format!("CHORDS{STATUS_SEPARATOR}{count} in song{STATUS_SEPARATOR}guitar");
        let left_width = measure.width(&left, status_size, 400, Face::System);
        let hints = keys::Strip::new(HINTS, &keys::Caps::new(c, 1.0), status_size, measure);
        out.text.push(text(
            left,
            c.margin_x,
            status_baseline,
            status_size,
            400,
            Face::System,
            Ink::Soft,
        ));
        if left_width + 2.0 * c.header_size + hints.width <= content_width {
            hints.place(
                width - c.margin_x,
                status_baseline,
                1.0,
                usize::MAX,
                &mut out.text,
                &mut out.shapes,
            );
        }

        // What the diagrams do not say for themselves: which voicings are
        // the song's own, and which chords have none.
        let shown = |name: &str| header.diagrams.iter().any(|d| d.name == name);
        let defined: Vec<&str> = header
            .diagrams
            .iter()
            .map(|d| d.name.as_str())
            .filter(|name| song.defines.contains_key(*name))
            .collect();
        let missing: Vec<&str> = song
            .chord_names()
            .into_iter()
            .filter(|name| !shown(name))
            .collect();
        let mut notes = Vec::new();
        if count == 0 && missing.is_empty() {
            notes.push("This song names no chords".to_owned());
        }
        if !defined.is_empty() && defined.len() == count {
            notes.push("voicings from the song’s {define}".to_owned());
        } else if !defined.is_empty() {
            notes.push(format!(
                "{} from the song’s {{define}}{SEPARATOR}the others from the built-in guitar set",
                defined.join(", ")
            ));
        }
        if !missing.is_empty() {
            notes.push(format!("no fingering for {}", missing.join(", ")));
        }
        let note = notes.join(SEPARATOR);
        let note_room = if note.is_empty() {
            0.0
        } else {
            2.5 * note_size
        };

        // Rows of diagrams, centred, at the largest unit that fits.
        let top = rule_y + 1.5 * text_size;
        let bottom = height - c.margin_bottom - c.status_height * c.header_size - note_room;
        let rows_at = |unit: f32| {
            let m = self.page_metrics(unit);
            let gap = c.diagram_cell_gap * unit;
            let mut rows: Vec<(Vec<usize>, f32)> = Vec::new();
            for (i, diagram) in header.diagrams.iter().enumerate() {
                let w = m.diagram_width(diagram) * unit;
                match rows.last_mut() {
                    Some((row, row_width)) if *row_width + gap + w <= content_width => {
                        row.push(i);
                        *row_width += gap + w;
                    }
                    _ => rows.push((vec![i], w)),
                }
            }
            let n = rows.len() as f32;
            let block =
                n * m.diagram_height() * unit + (n - 1.0).max(0.0) * c.diagram_row_gap * unit;
            (rows, block)
        };
        let floor = c.header_size.min(c.chords_size);
        let mut unit = c.chords_size;
        while unit > floor && rows_at(unit).1 > bottom - top {
            unit = (unit - 1.0).max(floor);
        }
        let (rows, block) = rows_at(unit);
        let m = self.page_metrics(unit);
        let mut y = top;
        for (row, row_width) in &rows {
            let mut x = c.margin_x + ((content_width - row_width) / 2.0).max(0.0);
            for &i in row {
                let diagram = &header.diagrams[i];
                self.compose_diagram(&mut out, &m, diagram, (x, y), unit, header.mark_width);
                x += (m.diagram_width(diagram) + c.diagram_cell_gap) * unit;
            }
            y += (m.diagram_height() + c.diagram_row_gap) * unit;
        }
        if !note.is_empty() {
            let note_width = measure.width(&note, note_size, 400, Face::System);
            out.text.push(text(
                note,
                c.margin_x + ((content_width - note_width) / 2.0).max(0.0),
                (top + block + 2.0 * note_size).min(bottom + 2.0 * note_size),
                note_size,
                400,
                Face::System,
                Ink::Soft,
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Config, Polarity};

    struct Fixed;
    impl Measure for Fixed {
        fn width(&self, text: &str, size_pt: f32, _: u16, _: Face) -> f32 {
            text.chars().count() as f32 * size_pt * 0.5
        }
    }

    fn app(source: &str) -> App {
        App::new(
            cpl_song::parse(source).song,
            Config::default(),
            Polarity::Light,
            &Fixed,
        )
    }

    fn name<'a>(frame: &'a Frame, content: &str) -> &'a Text {
        frame
            .text
            .iter()
            .find(|t| t.content == content && t.ink == Ink::Accent)
            .unwrap_or_else(|| panic!("no diagram named {content}"))
    }

    #[test]
    fn every_chord_is_drawn_larger_than_in_the_header_and_inside_the_margins() {
        let app = app("{title: T}\n{key: Am}\n[Am]One [C]two [G]three\n");
        let config = Config::default();
        let frame = app.chords(980.0, 720.0, &Fixed);
        for chord in ["Am", "C", "G"] {
            let text = name(&frame, chord);
            assert!(text.size > config.diagram_name_size * config.header_size);
        }
        assert!(name(&frame, "Am").x < name(&frame, "C").x);
        assert_eq!(name(&frame, "Am").baseline, name(&frame, "G").baseline);
        for shape in &frame.shapes {
            assert!(shape.x >= config.margin_x - 1.0);
            assert!(shape.x + shape.width <= 980.0 - config.margin_x + 1.0);
            assert!(shape.y + shape.height <= 720.0 - config.margin_bottom);
        }
        assert!(frame.text.iter().any(|t| t.content.starts_with("T  ·  Am")));
        assert!(frame.text.iter().any(|t| t.content.contains("3 in song")));
    }

    #[test]
    fn many_chords_wrap_into_rows_and_shrink_to_stay_above_the_status_strip() {
        let source = "{title: T}\n[A][Am][B][Bm][C][Cm][D][Dm][E][Em][F][Fm][G][Gm][A7][B7][C7][D7][E7][G7]x\n";
        let app = app(source);
        let config = Config::default();
        let roomy = app.chords(1400.0, 1000.0, &Fixed);
        let tight = app.chords(700.0, 480.0, &Fixed);
        assert!(name(&tight, "A").size < name(&roomy, "A").size);
        assert!(name(&tight, "G7").baseline > name(&tight, "A").baseline);
        let strip = 480.0 - config.margin_bottom - config.status_height * config.header_size;
        // The strip's own key caps aside.
        for shape in tight.shapes.iter().filter(|s| s.group != usize::MAX) {
            assert!(shape.y + shape.height <= strip + 1.0, "{shape:?}");
        }
    }

    #[test]
    fn the_note_says_which_voicings_are_the_songs_and_which_chords_have_none() {
        let app = app(
            "{title: T}\n{define: F base-fret 1 frets 1 3 3 2 1 1}\n[F]One [C]two [Zz9]three\n",
        );
        let frame = app.chords(980.0, 720.0, &Fixed);
        let note = frame
            .text
            .iter()
            .find(|t| t.content.contains("{define}"))
            .expect("a note");
        assert!(note.content.starts_with("F from the song"));
        assert!(note.content.ends_with("no fingering for Zz9"));
        let plain = super::tests::app("{title: T}\n[C]One\n").chords(980.0, 720.0, &Fixed);
        assert!(!plain.text.iter().any(|t| t.content.contains("define")));
    }

    #[test]
    fn the_screen_follows_the_live_transpose() {
        let song = cpl_song::parse("{title: T}\n{key: G}\n[G]One [D]two\n").song;
        let app = App::new(
            song.transposed(2),
            Config::default(),
            Polarity::Light,
            &Fixed,
        );
        let frame = app.chords(980.0, 720.0, &Fixed);
        name(&frame, "A");
        name(&frame, "E");
        assert!(frame.text.iter().any(|t| t.content.contains("A +2 from G")));
    }
}
