# App and page composition

`cpl-app` owns the headless `App`, `Config`, and plain `Frame` data.
`App::new` takes a parsed `Song` and the host's text `Measure`. It keeps the
source song intact and measures it whole, tablature included. It measures the song at the floor and larger whole-point
sizes up to the configured maximum. `frame` and `frame_scrolled` then take
only logical window dimensions and the scroll offset, and never measure, so
resize, scroll and polarity changes need no new CoreText measurement. The
macOS host owns `App` on a worker and submits viewport requests from the
window thread; only the newest complete result is accepted. `cpl-app` has no
window or GPU dependency.

The page uses up to four columns, `column_gutter` apart. The body follows
the Figma mock at 16 pt: a chord/lyric pair is `Page/Chord` (SF Pro
Bold 11/16 pt at `chord_weight`, in the chord accent) over `Page/Lyric`
(16/23 pt, ink), the lyric's box tucked three points under the chord row
so each chord sits close on its words, repeated every `line_height`
(44 pt, the 36 pt pair plus 8);
a section's `Page/Label` (Bold 14/27 pt, tracked 8%, ink-soft, ink for a
chorus) sits `label_gap` above its first line, its baseline `label_baseline`
into its row. Sections get `section_gap` after the last line's lead, with
half that gap in the compact spacing step.

The status strip is `Page/Status` (SF Pro 12/21 pt, ink-soft) `status_drop`
above the bottom margin: where the page stands on the left (the mode,
the key the player reads with any live transpose, as `Bm +2`, then the
columns and size; a strip under 500 pt names the key only when
transposed), and the keys
for the page's mode at the right margin when both fit with two em between
them. The hints' widths are measured once per candidate body size in
`App::new`, so composing never measures. All page dimensions are in
`config/default.toml`. Sizes and spacing are in body-size units, except
`body_size`, `comfort_size` and `max_body_size`, the margins and the
`search_*` keys, which are in points (`search_rescan_seconds` is seconds).
`Config::with_overrides` lays a user's `[page]` and `[library]` tables over
those defaults: the file names only the keys it changes, a key the defaults
lack is an error, and a `body_size` above `max_body_size` raises it unless
the file sets it. `body_size` is
the readability floor; `Config::with_floor` (the host's `--floor`) sets it
from 6 to 72 pt and raises `max_body_size` to meet it. `App::fit_solution`
weighs every ladder candidate that fits at the floor (`cpl_layout::candidates`)
by `Config::size_value` of its largest fitting size less
`Config::step_cost`, so text shrinks toward the floor before the page drops
diagrams, pills or the title; a tab fold the reader pinned costs nothing. A
page that fits at no candidate scrolls at `Config::scroll_size`: `comfort_size`, clamped between the
floor and the maximum and rounded down to a whole point, as does the search screen's strip. A song crossing the bottom
margin scrolls at the same body size. A line wider than the content box
wraps (see [layout](layout.md)); only an unbreakable run reaches the
width-needed state, and a scrolling page clips a too-wide title rather than
withholding the song.
Comments render in the soft ink at lyric size until the Figma mock defines
a comment style. Chord-only progressions sit on one compact row at full
chord size. The
spaces between their chords are measured for alignment but not drawn as an
empty lyric run.

`frame` takes the best-scoring candidate from `fit_solution` (above) for
the content box (inside the margins, above the status strip) and composes it in
points; the ladder order and its skip rules are in [layout](layout.md). An
unfit candidate draws no lyrics. When fit fails, `frame_scrolled` lays the
full song out as one column of unbounded height, falling back to inline
chords only if a line is too wide, and selects complete chord/lyric line
groups for the viewport. The macOS host owns the offset and handles
Up/Down, Space, Page Up/Down, Home and End. The scroll status names the section
containing the first visible song line, even after its label leaves the
viewport.

## Tablature

A shown tab section draws each system of its staves (see
[layout](layout.md)) as one group, a compact staff. Columns are the
monospaced advance at `tab_size` that layout measured, but nothing is set
in that face: each fret number, technique or word is its own run in the
sans face at its column, numbers in the strong ink and text in the soft.
A staff line's dashes and bars are ruled: each run of dashes is a soft
hairline `tab_rule` thick, `tab_line_rise` above the row's baseline, and
each column of bars is one strong rule down the strings that carry it,
`tab_open_bar` thick for the bar that opens the system. String names are
drawn only when they are not standard tuning (`e B G D A E`); otherwise
the staff starts at the column's edge. A row of text directly over a staff
is raised `tab_text_rise`, and a system that is only a note is set whole. Rows are `tab_row` apart, with the
baseline at `tab_baseline`, and systems are `tab_system_gap` apart. A
paged or scrolled view therefore never cuts a system. A folded tab draws its
label and a faint `· FOLDED` cue, or `FOLDED` in the column when the label
sits in the margin. `App::set_tabs` takes the reader's `Tabs` choice, drops
the prepared page, and applies the choice to the fit and to the scroll page.
The choice starts as `Fold`. `tabs_folded` tells the host whether this
viewport folds a tab, so the `t` key can unfold a folded tab or fold a shown
one; a song without tablature ignores `t`. `Frame::toggles` holds a `Rect`
around each tab label (and its cue), in page points with its scroll group;
the host keeps those that show, shifted by the view offset, and a click in
one does what `t` does, with a hand pointer over it. The default config is embedded at build time.

## Setlist

`Setlist` is the ordered song queue, headless like the rest of the crate.
It owns the parsed songs and a map of measured `App`s for the current song
and its immediate neighbours: `current` measures on demand, `preload` measures
one missing neighbour per call (next before previous) so a worker can slot it
between requests, and `go_to`/`step` move without wrapping and drop any
`App` more than one song away, so memory is bounded by three measured songs.
The host keeps the song index and the scroll offset; a song change is a page
request like any other, which is what lets the old page stay visible until
the new song's complete page replaces it. `Setlist` also keeps a live
transpose per song, within ±11 semitones; `set_transpose` drops that song's
measured `App` so it is measured again in the new key.

## Retained page and view

`App::page` returns the frame to retain for a viewport: a fitted page at
window height with its status strip, or the whole scrolled song as one tall
frame in page coordinates without one. `App::view` answers a scroll step from
the same prepared page with no measurement and no composition: the clamped
offset, the window-space band covering exactly the complete chord/lyric
groups `frame_scrolled` would draw (with 0.15 em of slack for ascenders and
descenders, safe because neighbouring groups keep 0.45 em clear), and the
status text. The renderer masks outside the band, so the retained page can
be drawn at any offset while partial lines stay hidden. `frame_scrolled`
remains for headless checks and shares the status text with `view`.

## Paged mode

A scrolling page also carries its page starts. Walking the groups in order,
each page begins at the top of the first group whose bottom falls past the
content box on the page before, so a page always opens on a whole
chord/lyric group, no line repeats or is skipped, and the last page may be
short. `App::page_view(width, height, page)` returns the same `ScrollView`
as `view` at that start (unclamped by `max_offset`, clamped to the last
page), with a status naming the section and `PAGE n / N`;
`App::page_count` is 1 for a song that fits. The host keeps the page index
and toggles the mode with `v`.

A scroll page lays its header out at the content width like any other.
The header is one scroll group, and a group taller than the viewport could
never be shown whole, so the scroll page keeps its header under half the
viewport by dropping diagrams, then pills, then the title, the ladder's own
order.

Frames carry `Shape`s beside `Text`: rounded rectangles in page points,
filled or outlined, with a group and an ink like text. The header's metadata (still "pills" in the code) is a key in the
soft ink and its value in the ink on the byline's baseline; `meta_stroke`
and `meta_pad` above zero draw each as an outlined capsule, as search's
filter pills are. Faces come from the role (`Metrics::style`): the system
serif for title, byline, lyrics and directions, the system sans for the
rest, the monospace for tablature only. On a page that fits, the header is drawn across the body columns' span, never narrower than it was laid out, unless `full_size_header` is set. `chords.rs` composes the chords screen (`App::chords`): the measured header's diagrams through the same `compose_diagram`, at the largest unit from `chords_size` down to `header_size` whose centred rows fit above the status strip, with its own heading, note and status line; the host answers it in place of the song page while `c` is up. `keys.rs` composes the keys screen
(`?`) from its `GROUPS` table, the one list of keys shown to the player. A scroll
page's group bounds include its shapes, so a pill shows only with its header.

A diagram is composed by `App::compose_diagram`, after `drawDiagram` in
chordpro-tui's `internal/pdf/pdf.go`: the name centred over the grid, o and x over open and muted
strings, grid lines as thin filled shapes, a heavy nut (or the `Nfr` note
for a shape above it), a dot per fretted string, a capsule for each barre,
and finger numbers under the strings. Name, grid and dots are strong ink;
the marks are soft.

## External editor

The macOS host handles `e` outside search by sending the displayed setlist
ID and song index to the worker. It resolves that song's source path, ignores
stale setlists and built-in samples, and on a separate thread runs the
config's `[edit] command` from the user's login shell, or, when that is
empty, `[edit] terminal_command` (else `$EDITOR`, else `vi`) in Terminal.
`{file}` in either stands for the path; without it the path is appended. Editor arguments and quoting are interpreted
by the user's shell; the absolute filename is separately shell-quoted. The
window and page worker keep running. Reopen the song from search to load
saved edits; this handoff does not automatically reload the active page.

## Window drops

The host forwards dropped paths to the page worker, which accepts the library's
ChordPro extensions (including `.chordpro`, case insensitive) and expands folders
using the command-line rule: immediate song files in name order. A successful
drop replaces the setlist and leaves search, starting at the first song;
multi-song files contribute each song. Search then uses the dropped folders
and file parents. Unsupported, empty or unreadable drops keep the current page.
File checks, reads, parsing and transpose restoration all run on the worker.
