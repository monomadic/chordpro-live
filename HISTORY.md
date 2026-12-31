# History

This is a record of implemented work and observed checks. `TASKS.md` holds
open work; `PROPOSAL.md` holds design decisions. Dates are local to the project
session. A passing headless test does not stand in for a visual window check.

## 2026-12-31

- **Confetti Gradient app icon.** Made the blue and pink glitter pick
  the default with a matching sapphire-to-magenta background. Kept the
  black version and Vermilion as alternatives. Verified all ten ICNS
  representations, strict signing and seven offscreen NSWorkspace renders
  from 16 to 512 px. The workspace tests passed. Live Finder and Dock
  appearance were not checked.

- **Vermilion app icon.** Replaced the rainbow LIVE pick with a red pick
  bearing an ivory C and three strings. Kept the previous icon as an alternative.
  Verified all ten native ICNS representations and inspected the signed
  bundle through NSWorkspace at 16, 32, 48, 64, 128, 256 and 512 px.
  At 16 px the strings merge. Workspace tests passed. The live Dock and
  Finder were not inspected.

## 2026-12-24

- **The chords screen (`c`).** Every chord the song uses as a large
  fingering diagram, in centred rows that shrink from `chords_size` (44 pt)
  toward the header's size until they fit, following the live transpose
  and the song's `{define}`s, with a note naming the song's own voicings
  and any chord with no fingering. The song page's status hints gained
  `c chords`, and a strip too narrow for its hints now keeps `? keys`
  rather than nothing. Checked with four tests in `chords.rs`, two new
  goldens (light 1x, dark transposed 2x), headless renders at 1133x744 and
  560x420, and one real 2x window opened with `--chords` (House of the
  Rising Sun, 980x720). The hint change re-blessed fifteen goldens, each
  differing only in its status strip. Unverified: the `c`, `[` `]` and
  Escape keypresses in a window. Not built: the tuning line and ukulele.

- **Clippy is clean again.** The toolchain's `chunks_exact_to_as_chunks`
  lint failed `sha256.rs` and, once that compiled, `cpl-render` and
  `tests/visual.rs`; all eleven uses now take `as_chunks`. Checked with
  `cargo clippy --workspace --all-targets -- -D warnings` and the full
  test run. The Figma Chords frame was brought in step with the app the
  same day: byline without tuning, chord names in the accent at the
  diagram's size, the note and the status hints as the app words them.

## 2026-11-16

- **Sections a file names itself.** Any `{start_of_name}` the spec does
  not define (`intro`, `outro`, `interlude`, `pre_chorus`, `tablature` …)
  is a section of its own, labelled on the page by its name (PRE CHORUS)
  or its `label=`, where it was an unlabelled stanza with an "unsupported
  directive" warning. An empty, unlabelled section is dropped, as the
  reference drops it. `conform` gained a probe for both; over the iCloud
  tab library 316 of 346 files now parse as the reference does, up from
  297. Checked with parser and page tests and in a real window
  (Apocalypse, Cigarettes After Sex, with INTRO and OUTRO). Nested
  sections, the remaining structure mismatch, are a task.

## 2026-11-07

- **Chords follow the mock's `Page/Chord`.** The Figma styles moved to a
  16 pt body with `Page/Chord` SF Pro Bold 11/16 over `Page/Lyric` 16/23,
  a 36 pt pair every 44 pt; the em table now matches (`chord_size` 0.688,
  `chord_baseline` 0.744, `lyric_baseline` 1.887, `line_height` 2.75) and
  the chord weight is a config key, `chord_weight = 700`, for stacked and
  inline chords. This replaces the earlier 14 pt step. Checked against a
  Figma screenshot of the Page frame, in a real window (House of the
  Rising Sun, 1133x744 at 2x), and with re-blessed goldens.
- **A faster, smoother library page.** Search measured every result's
  cells with CoreText on every frame to size its columns (60 ms over the
  341-song iCloud library); widths are now cached across frames (0.2 ms),
  so a key or scroll step costs about 5 ms of raster at 2x. The list
  scrolls by fractions of a row, clipped under the header, so a trackpad
  glides. The query takes ⌘A and ⇧ arrows (with ⌥ and ⌘) to select, and
  an edit, copy or cut acts on the selection. Key, capo, tempo and year
  columns stop at `search_cell_max`, so a long capo note no longer crowds
  the title; the sorted column's header shows ↑ or ↓. Text sat up to a
  pixel and a half low everywhere, which showed most inside pills: the
  raster's reported baseline now matches where it is drawn. Checked with
  tests for selection, the column cap, the sort arrow and scroll
  clipping, a part-scrolled headless render, re-blessed goldens, and a
  real window of the iCloud library (980x720, 2x). Scrolling and typing
  were not exercised in a window, since captures never inject input.
- **Smaller chords; tablature opens folded and its label is a switch.**
  Chord names drop from 15 to 14 pt at the 17 pt body (`chord_size`
  0.824). Tablature opens folded; `t` or a click on the tab's label (a hand
  pointer over it) shows it and folds it again, and `--tabs auto` restores
  the ladder's step 5. Checked in a real window (Greensleeves, 980x720 at
  2x), with app tests for the label's click box on fitted and scrolling
  pages, and with the visual goldens re-blessed after inspection. The click
  itself was not exercised in a window, since captures never inject input.
  The Figma `Page/Chord` style still says 15 pt.
- **Open songs and folders by dropping them onto the window.** ChordPro
  extensions, including `.chordpro`, open through the worker; folders become
  name-ordered setlists, multi-song files keep every song, and successful
  drops leave search. Invalid drops preserve the current setlist. The worker
  regression test and workspace build passed; two real window launches
  presented successfully. Native dragging still needs the hand check in
  TASKS.md. Workspace tests reached visual goldens, where three cases exceeded
  their pixel tolerance; goldens were not changed. Strict Clippy reports three
  existing `chunks_exact_to_as_chunks` warnings in `cpl-app/src/sha256.rs`.

## 2026-11-05

- **Colour, sparingly; a mouse in search.** The no-colour rule is lifted
  to "monochrome first": chord names (rows, inline chords, diagram names)
  take an accent from a new **Theme** menu (Blue `#007AFF` by default,
  Indigo, Purple, Pink, Red, Orange, Green, Teal, or Ink for the old
  monochrome), each item with its swatch; `--accent` opens on one. Search:
  `FILTERS` sits on its own line with the pills under it, now the song
  page's metadata pills exactly; matches sit on a highlighter yellow (amber
  in dark); the hint is in a new muted ink; the pointer focuses a row on
  move, opens it on click, and the wheel scrolls the list. Checked in a
  real window: the Theme menu shows the swatches and choosing Purple
  recolours the open page; search renders checked headlessly in light and
  dark. Workspace build, tests, strict clippy and the re-blessed goldens
  pass. Not yet verified by hand in a window: hover, click and wheel
  scrolling in search. Unchanged: the Figma mock (pills, highlight,
  accent), and the theme is not remembered across launches.

## 2026-11-03

- **Open the source in an external editor.** `e` hands the current song to
  `$EDITOR` (or `vi`) in macOS Terminal, following the TUI binding in
  `chordpro-tui/internal/tui/model.go`. The viewer keeps running; built-in
  samples have no file to open and search keeps `e` as text input. Saved
  edits load when the song is reopened from search. Checked filename quoting
  with shell metacharacters and ran a real Terminal handoff with a stand-in
  editor recording the exact source path. Workspace build, tests (including
  visual goldens), and strict Clippy passed.
- **Real scraped tabs wrap like printed tab.** Checked the 16 tab
  sections of the user's iCloud tab library (`Music/Tablature/ChordPro`)
  at 980, 560 and 400 points wide. Fixed what they showed: a chord-name
  or count row over or under the staff no longer stops the string names
  from repeating on a continuation, and its words follow their bars;
  evening out systems no longer trades a bar-line break for one inside a
  bar; a second staff written beside the first breaks before its names
  instead of after them; a note beside the staff that wraps alone drops
  the names. `tab.rs` gained a test for each, shaped after the songs.
  Checked in a real window (Crowded House at 560×720, 2x) and with the
  workspace tests, clippy and the visual goldens, which did not change.
  The tabs drawn as lyrics outside a tab section, and
  `{start_of_tablature}`, are new tasks.
- **Continuous lyrics under chords.** Chord widths no longer insert gaps
  inside words or between lyric segments. Chords start at their syllable,
  moving right only when needed to clear a preceding chord. Checked in a
  real window with `Oh E[A]lise`, with wrapped/unwrapped regression coverage,
  page-bound checks, and inspected visual goldens at 1x and 2x.

## 2026-11-01

- **A library folder for the Finder-launched `.app`.** A Finder launch runs
  in `/`, so a bare launch used to open the library of `/`. It now opens the
  config's new `[library] folders`, else the current folder, else (when
  started in `/`) `[library] app_folder`, `~/Music/ChordPro` by default,
  made on first launch. A unit test covers each case and the table's
  errors. Checked by launching the built `.app` through LaunchServices
  (`open`): it ran in `/` and opened an empty library at `~/Music/ChordPro`
  at once. `scripts/window-id.swift` now also finds the bundle's windows,
  which macOS names "ChordPro Live".
- **Parse differences from `conform` closed.** `{start_of_grid}`, the
  delegated `abc`, `ly`, `svg` and `textblock` environments, `{new_song}`,
  `[*annotation]` (kept as a chord named `*…`), `%{…}` substitution and
  selectors such as `{comment-guitar}` now parse as the reference does;
  each was probed in the reference first and matched to what it printed.
  Grids are cells (margin, bars, chords, comment) drawn as aligned
  monospace rows with their chords transposed; text blocks read as verses;
  both use the compact inline rows. abc, ly and svg are kept verbatim,
  diagnosed and left off the page. Annotations sit in the chord row and
  never transpose. Selectors match the guitar or a set metadata item, and a
  skipped environment drops to its end. A file of several songs is several
  setlist songs and search rows, each with its own fingerprint; a file of
  one song keeps the whole file's. Six new probes cover margins,
  conditionals and selector forms, and `testdata/harbour_lights.cho` uses
  all of it: 59 of 60 constructs and 7 of 7 files parse alike. Window
  checks at 760x900: both songs of that file, the second transposed +2,
  search listing both and opening the second. New golden
  `harbour-transposed-760x900@1x`; the two search goldens re-blessed for
  the larger library.
- **ChordPro 6 conformance measured against the reference.** `conform`
  runs the reference (ChordPro 6.101.0 from CPAN, in `~/perl5`) through
  `scripts/conform/ChordPro/Output/CplJSON.pm`, an output backend that
  writes its parse as JSON (the reference has none of its own), and
  compares songs, metadata, structure, chords and text with `cpl-song`'s.
  The song note's status table is generated from 53 probe songs and six
  files; `--check` and `tests/conform.rs` fail when it is stale. At first
  44 of 53 constructs and 5 of 6 files parsed alike. It found one parser
  defect, fixed: an unlabelled tab was given the label "Tab"; the label is
  now kept as written and the page still says TAB. Not a window change;
  goldens unchanged.

## 2026-10-31

- **Live transpose, remembered per song.** `[` `]` transpose a semitone
  and `0` resets, with chordpro-tui's spelling rules: `transpose.go` and
  its tests were ported into `cpl_song::transpose`. `{transpose: n}` (with
  `f`/`s`, and empty to cancel) shifts the chords after it and sets
  `key_actual`, which the KEY pill shows; chord diagrams follow. The
  worker's `Setlist` keeps a transpose per song, within an octave, and
  re-measures only that song; the old page stays up until the new one is
  composed. The status strip names the key after the mode as the mock does
  (`FIT · Bm +2 · …`) and the fit hints lead with `[ ] transpose`.
  `--transpose N` opens transposed (`render` too). The sidecar keeps
  `transpose = n` in the song's table, written whenever it changes and
  dropped at 0, and a setlist made at launch or from search opens each song
  at it. Checked in 2x windows (Greensleeves at +2: chords, folded tabs and
  status; a `--transpose -2` run wrote the sidecar and a second launch with
  no flag opened Greensleeves in Gm), headless at 1x, and by worker tests
  (writes, restore in a fresh worker and from search, reset forgets). A new
  golden holds House of the Rising Sun at −3; the status change re-blessed
  seven others. Unverified: real `[` `]` `0` keypresses in a window, and
  the mock's `c chords` hint, which waits on a chord viewer.
- **CoreText fonts, no lock.** The shim builds its fonts with `CTFont`
  rather than AppKit's `NSFont`, so measurement is thread-safe without the
  process-wide lock in `cpl-render/src/text.rs`, as a second worker or the
  iOS host will need. The shim uses CoreText, CoreGraphics and
  CoreFoundation only (no AppKit link in `cpl-render`). Faces are the
  system UI font with a weight trait, plus the monospace trait after the
  weight; every weight was checked against AppKit's face by name, and all
  seventeen goldens are pixel-identical. The first attempt applied the
  weight after the monospace trait, which CoreText ignores, and the goldens
  caught the regular-weight diagram names; a unit test now pins that.
  `tests/coretext_threads.rs` passed five runs in a row without the lock.
  The shim's unused truncation, tabular-figure and caret-offset options
  went with it. Window-checked at 2x.

## 2026-10-29

- **The song body matches the Figma mock.** Chords are `Page/Chord` SF Pro
  Semibold 15 pt and labels `Page/Label` Bold 14 pt tracked 8%, both
  ink-soft (a chorus label is ink); a chord/lyric pair repeats every 53 pt;
  sections are 18 pt apart; columns 32 pt; the status strip is SF Pro 12 pt
  ink-soft with the mode's keys flush right; the inks are the mock's
  Polarity variables (ink-faint 184/74, ink-wash 242/22). Checked against
  the mock at 1x through `render` (label, chord, lyric and pitch offsets
  exact) and in light and dark 2x windows; goldens re-blessed. Not
  matched: `Page/Comment` is italic in the mock and upright here (the shim
  has no italic face).
- **Last-opened and a live rescan.** The worker notes `opened` (a UTC
  date-time) in the sidecar once per song change, after the page has gone
  out, and search's Tab sort gains RECENT. While search is open the library
  folders are rescanned every `search_rescan_seconds` (2), keeping the
  selection on the same file. Checked in a 2x window: a song saved into the
  folder appeared and a deleted one went within one interval; an
  `--open 2 --next 2` run wrote both shown songs' `opened`. Unverified: the
  RECENT sort in a window (covered headless only; no flag reaches it).
- **Opening from search makes the results the setlist.** `n`/`p` step
  through what was filtered, in its order. Tested headless
  (`Worker::search_input` with Enter) and in 2x windows through
  `--search Q --open N [--next K]`, which sends the worker the keys a
  performer would press (Home, Down, Enter) and then steps as `n`/`p` do:
  rows 2 then 3 and 1 of the unfiltered library opened in order, and
  `--search "+folk " --open 1 --next 5` stopped on the filter's last song.
  Unverified: real keypresses in a window.
- **Library, sidecar and search (first slice of the P2 library epic).**
  `/` or `o` opens a search screen built after the Figma mock. It lists every
  ChordPro file under the folders named on the command line, scanned on the
  worker and re-read only when size or mtime change
  (`cpl-app/src/library.rs`). Each song is fingerprinted by a hand-written
  SHA-256 of its normalised text, checked against the FIPS vectors. Ratings
  (digits 0–5) and tags (`#name⏎`) go to a `library.toml` sidecar keyed by
  that fingerprint (`store.rs`): written atomically, unknown keys kept, never
  overwritten when unreadable, and song files never touched. The fuzzy
  match is ported with its tests from chordpro-tui's
  `internal/tui/picker.go`; `l:` adds lyrics. `+tag␣` and `*3` become filter
  pills, Tab cycles the sort, and the metadata columns drop narrowest first
  (`search.rs`). Enter makes the rows the setlist. The host sends search keys
  as messages that are never coalesced. New flags: `--search`, `--store`,
  and `cpl render <folder>`. New inks: `Paper` and `Wash`. Checked: 22 new
  unit and worker tests, two search goldens (1x light, 2x dark narrow with
  pills), a real 2x window opened in search, and launch checks. Not
  checked: the search keys and an open-then-`n`/`p` run in a window.

- **Tablature is back, compact.** Tab sections draw again, now as a part for
  the player: the monospaced face at 0.78 of the body in the soft ink,
  beside a faint rule, so a long tab no longer outweighs the lyrics. Each
  staff (a run of tab lines) wraps as a unit: a staff wider than the page
  breaks every row at the same column, preferring a bar line, otherwise
  between frets and never inside a fret number or technique. The breaks are
  balanced (eight bars over two systems go four and four), and each
  continuation repeats the string names (`crates/cpl-layout/src/tab.rs`).
  Every system is one scroll and page group, so a turn never cuts one.
  Ladder step 5 folds a tab to its label with a faint `FOLDED` cue. The
  reader's choice, `t` in the window or `--tabs show|fold` on `--view` and
  `cpl render`, pins it and takes step 5 out (`Tabs`, `solve_with`,
  `App::set_tabs`). Config gains `tab_size`, `tab_row`, `tab_baseline`,
  `tab_system_gap`, `tab_inset` and `tab_rule`. A long fixture,
  `testdata/greensleeves.cho`, also exposed a wrap bug, now fixed: a line
  with a word split by a chord (`dis[E]courteously`) did not break before
  that word even when it could. New tests cover staves, bars, gaps,
  balancing, overflow, the pin, groups, the fold cue, CoreText bounds for the
  fixture shown and folded at four sizes, and three new goldens. Checked in
  real 2x windows at 980×720, folded and shown, and with six launch checks.
  Not checked: the key-driven `t` toggle in a window, and tabs from a real
  scraped corpus (none on hand).

## 2026-10-21

- **Chord diagrams and ladder step 4.** Every chord a song uses (outside
  tablature) gets a fingering diagram under the header, in first-use order,
  wrapping in rows at the content width: name, o/x marks, a grid with a
  heavy nut or an `Nfr` starting-fret note, dots, barres as capsules (as in
  the Figma mock) and finger numbers, drawn from shapes and text with
  chordpro-pdf's geometry (`chordpro-tui/internal/pdf/layout.go` and
  `pdf.go`) as config keys. Shapes come from the song's `{define}` — now
  parsed, fingers included — or a built-in table: 828 guitar chords from
  tombatossals/chords-db (MIT), converted once from chordpro-tui's
  `internal/chords/guitar.json` into `crates/cpl-song/data/guitar.tsv` by
  `scripts/chords-from-json.py` rather than adding a JSON dependency, with
  `Lookup` and its tests ported from `internal/chords/db.go`. Step 4 drops
  the diagrams; a scroll page whose header would pass half the viewport
  drops diagrams, then pills, then the title. Filled shapes thinner than a
  device pixel widen to one, so grid lines hold at 1x. New tests cover the
  table, `{define}`, diagram flow and step order, and an app page with a
  define; four goldens gained diagrams and were re-blessed after
  inspection; the sample page was captured in a real 2x window. This closes
  the P2 task for diagram and pill reductions.
- **Metadata pills and ladder step 6.** The header shows the song's key,
  capo, tempo and time as outlined capsules (key in soft ink, value in
  strong ink, faint outline), with chordpro-pdf's pill geometry from
  `chordpro-tui/internal/pdf/layout.go` as config keys. They sit
  right-aligned on the header's last line when the title block leaves room,
  as in the Figma mock, and otherwise flow in rows under the byline. Step 6
  drops them, after tabs fold and before the title goes. To draw them, frames
  gained `Shape`s: rounded rectangles, filled or outlined, drawn beneath the
  text by the compositor with signed-distance coverage and a one-device-pixel
  minimum stroke, scrolled and banded by group like text. New tests cover
  shape coverage and slabs, pill placement beside and below the title, and
  the ladder order; three goldens changed as intended (House gained pills,
  Crowded Chords now needs step 6, Scarborough at 280 pt wraps its pills)
  and were re-blessed; House was captured in a dark 2x window.
- **No more blank first window.** `CPL_TIMING` logs now carry a
  millisecond stamp from process start and record window creation, each
  accepted page and each present. They showed every launch skipping its
  first presents as `Occluded` while the window appears; a fast page
  (the inline sample, 7 ms) could be accepted inside that window, skipped,
  and never presented, leaving the window blank until a keypress — the two
  blank captures seen earlier. `Gpu::render` returns `Presented::{Yes,
  Skipped, Reconfigure}`; a skip is remembered and retried on
  `WindowEvent::Occluded(false)` and on a 100 ms idle tick, after which the
  loop sleeps on `ControlFlow::Wait` again. 20 captured first-launches after
  a rebuild (inline sample, Scarborough Fair at 980×720, sample page) all
  drew the page; 2 of them needed the retry. `scripts/launch-check.sh`
  automates the log half of that check. Workspace tests, the visual goldens
  and strict Clippy passed.
- **Visual regression goldens.** `tests/visual.rs` runs eleven `cpl render`
  cases and compares each with a committed golden in `tests/goldens/`,
  `sips`-compressed so the set is about 540 KB and every golden opens in Preview or
  on GitHub. `cpl-render/src/png.rs` gained a decoder (full inflate after
  puff.c, all five row filters) to read them back. Tolerance: a pixel differs
  when a channel moves more than 24 levels, a case fails past 0.02% of its
  pixels; a failing case leaves its render and a diff in `target/visual/`,
  and `CPL_BLESS=1` rewrites the goldens. Checked by shifting lyric baselines
  0.1 em (every chords-above case failed) and widening the chord gap (caught
  only once `testdata/crowded_chords.cho` was added, since no other case
  crowds chords). The first goldens showed the inline sample drawing only its
  title: the 28 pt title strip from the chromeless window had taken the room
  that sample was sized for, so its default window is now 300×228 pt, back at
  step 9, confirmed in a real window. Light and dark polarity and body sizes
  17, 18, 19, 26 and 28 pt were inspected in the goldens. Workspace tests and
  strict Clippy passed. While capturing, a fresh window stayed blank once;
  that became the next P1 task.
- **Real CoreText ink checked against page bounds; three defects fixed.**
  `tests/page_bounds.rs` now covers both testdata songs at five window sizes
  and the scroll end, and wrapped lines with long chords, at 1x and 2x. It
  found: (1) a title wider than the content box running into the margin — a
  title now wraps by words (`HeaderLayout::title_rows`, new `title_leading`
  config key), fit mode keeps a long title instead of dropping it at step 7
  for width alone, and a scroll page drops a title that would wrap past half
  the viewport, since a header taller than the viewport could never be shown
  whole; (2) side labels chosen at the floor carried to a larger body size
  where the fixed-point margin no longer held them, drawing a label at
  −21 pt — `layout` now marks such a candidate unfit; (3) measuring while
  another thread rasterised returned wrong advances in about one layout in
  ten — the shim is serialised behind a process-wide lock, and
  `tests/coretext_threads.rs` fails without it. `cpl render` writes the page
  the window would present to a PNG at any scale (a dependency-free encoder
  in `cpl-render/src/png.rs`); 1x and 2x renders of both songs, the scroll
  sample and a dark paged sample were inspected. Workspace tests and strict
  Clippy passed; the page-bounds test passed 30 of 30 parallel runs.
  Unverified: a real 1x window.
- **Paged mode.** `v` switches an overflowing song between scrolling and
  turning pages. `App::page_count` and `App::page_view` give the pages of
  the prepared scroll page: each begins at the top of the first chord/lyric
  group the page before could not hold whole (a group taller than a page
  starts its own page instead of looping), the last page may be short, and
  the status names the section and `PAGE n / N`. The host's worker now
  computes the view before choosing a slab, so a page turn is an offset
  over the retained slab and composes nothing unless it leaves the slab; a
  slab reaching the end of the page covers a short last page. Space also
  scrolls in scroll mode. `--paged` and `--page N` open paged for captures.
  Two new headless tests (every line once and in order across pages; a
  fitted song is one page); workspace tests and strict Clippy passed;
  pages 1, 2 and a clamped 9 of the scroll sample captured at 2x. Unverified:
  key-driven turns in a window.
- **Wide lyric lines wrap.** Measurement now records every word of a line
  with its width, and one pure row flow (`MeasuredLine::rows`) produces both
  the unwrapped runs and the wrapped rows: a break is allowed only after a
  word ending in whitespace, a chord stays over the first word of its
  segment, consecutive words of one segment merge back into a single run,
  and continuation rows start at `wrap_indent` (new config key, 1 em). The
  ladder's blocks wrap at the content width, each candidate counts its
  continuation rows, and the app takes a larger body size only when it wraps
  no more than the floor does. The scroll page tolerates a header wider than
  the window. `WIDTH NEEDED` survives only for an unbreakable run. Workspace
  tests (five new) and strict Clippy passed. Window check, 2026-10-22, at
  2x: the scroll sample at 280×420 pt wraps "falling on the road" and
  "bringing us back home" with Am and G following their words onto indented
  rows; Scarborough Fair at 420×720 pt fits at step 9 with "strand" wrapped.
  The capture showed the scroll status running off a 280 pt window, so under
  400 pt it now reads section, SCROLL and an arrow (one more test).
  Unverified: a 1x display, and wrapping at a column's own width.
- **Scrolling over a retained page, and a chromeless window.** The worker
  now retains each song's positioned page per viewport and composes a slab of
  it up to three viewports tall; `cpl_app::App::page` and `App::view` give the
  retained frame and, per step, the offset, the band of complete chord/lyric
  groups and the status text. The shader places the slab by a `View` uniform,
  paints paper outside the band and reads a separate one-line status texture,
  so a scroll step inside the slab uploads nothing but that strip; a step that
  leaves the slab composes the next slab from the retained frame without
  measuring. The next song's page and slab are preloaded the same way. The
  macOS window is chromeless with winit's own attributes (transparent
  titlebar, hidden title, full-size content view, no shadow, which on macOS 26
  is what removes the window contour); the page runs under a 28 pt title
  strip of paper so the traffic lights float over it, and `q` quits beside
  Escape. `--scroll N` opens a song scrolled, for captures. Headless tests
  check that a view's band contains exactly what `frame_scrolled` drew, that a
  fitted page views as itself, that a slab equals the matching rows of the
  whole page, and the uniform layout; workspace tests and strict Clippy
  passed; the fitted, scrolled (0 and 120 pt) and dark pages were captured at
  2x. Measured in a debug build: slab 50–120 ms, view 2 µs (fit) / 3–9 ms
  (scroll status strip). Unverified: a key-driven scroll in a window, release
  timings, and the window on a 1x display.
- **Setlists with the next song preloaded.** `cpl --view` now takes several
  songs or a folder (ChordPro extensions, name order) and opens them as a
  setlist; `n`/`p` and ← → move through it without wrapping, and the window
  title carries the song's position. `cpl_app::Setlist` keeps the current
  song and its two neighbours measured and drops anything further away; the
  page worker measures a missing neighbour or composes the next song's first
  page at the last viewport whenever it has no request waiting, one unit of
  work between checks for requests. A song change is an ordinary generation-
  stamped request, so the old page stays up until the new song's complete
  page arrives, and when the preloaded page matches the viewport and
  polarity it is sent without measuring or rasterising. `--song N` opens on
  a given song so a capture needs no keypress; `scripts/window-id.swift`
  finds the window for `screencapture -l`. Headless tests cover preload
  order, neighbour pruning, non-wrapping steps and folder expansion;
  workspace tests and strict Clippy passed; both songs of the two-song
  testdata setlist were captured at 980×720. Unverified: the key-driven
  swap in a window, and the latency of a swap on a long song.

- **Epic closed: P0 — make the song page usable.** Six tasks, all checked
  against the supplied “What's Up” source in a 1960×1504 px Retina window
  (`--view <song> --size 980x720`): tablature blocks hidden from the page but
  kept in the parsed song and the file; the screenshot reproduced at a fixed
  window size with focused regression tests for hidden tab, chord-only Intro,
  section context and post-tab text; the first viewport coherent, with no
  orphaned chord row at startup or after Page Down; chord-only lines drawn as
  compact rows; the title's quotation marks confirmed as authored; text after
  a hidden tab kept visible, since the viewer cannot tell a legend from an
  instruction. Unverified: a 1x window, and songs other than the supplied one.

- **Prepared complete pages on a worker.** The macOS callback now sends
  viewport requests; a worker owns song measurement, layout and CoreText page
  composition. A generation check discards stale resize or scroll results,
  and the previous texture remains visible until a completed replacement is
  uploaded. Workspace tests and strict Clippy passed. The supplied song was
  inspected in the macOS preview at startup, after Page Down, and after a
  polarity switch. Next-song preloading and scroll upload reduction remain
  open.
- **Reproducible song window size.** `--view <song> --size 980x720` sets a
  logical-point window size for the real-song visual check. The supplied song
  was inspected again in a 1960×1504 px Retina window. The first screen keeps
  Intro, Verse 1, and chord/lyric pairs within the page. A synthetic regression
  test confirms that ordinary text after a hidden tab remains visible: the
  viewer cannot reliably infer that such text is a tab legend. Put tab-only
  notes inside the tab environment in authored source.

## 2026-10-20

- **Checked the supplied “What's Up” source in the macOS window.** At a
  1960×1504 px Retina capture, the initial scroll position shows Intro,
  its compact chord row, and Verse 1 lyric/chord pairs without the tab block.
  After Page Down, pairs remain together and the status names CHORUS when its
  label is above the viewport. The title's quotation marks are authored in
  the ChordPro file. A notation legend outside the tab block remains visible
  as ordinary text; a fixed-size repeatable capture was added on 2026-10-21.
- **Measured ink against page bounds.** A macOS integration test now rasterises
  every positioned item on fitted pages through CoreText at 1x and 2x and
  checks its actual ink against the content bounds. The tested title, byline,
  labels, lyrics, and long chords stayed inside. This is a focused regression
  check, not a claim about every song or font fallback.
- **Scroll status retains section context.** The status strip now names the
  section containing the top visible song line, including after a label
  scrolls away. A focused headless test passed, and the built-in scroll
  sample was inspected in the macOS preview at its initial position and after
  Page Down. The user's “What's Up” source is still needed for its exact
  screenshot regression.
- **Chord-only progressions use a compact row.** Lines without sung words now
  keep normal-size chords and avoid drawing an empty lyric run, including at
  the inline reduction step. Headless layout and page tests passed; the
  affected real song still needs a window capture.
- **Tablature hidden from the macOS performance page.** `cpl-app` now measures
  and fits a display song without `Tab` sections while retaining the complete
  parsed song. Headless tests cover fit and scroll output. This responds to a
  user screenshot where a long tab dominated the page; the corrected window
  has not yet been captured with that source song.
- `22642aa` — added point-size candidates from the 17 pt floor to a
  configurable 28 pt maximum, measured at their actual drawn sizes. Workspace
  tests and strict Clippy passed. Visual verification was still outstanding.
- `c3906be` — reused the prepared scroll page and cached CoreText coverage by
  text, face, weight, size, and display scale. Scrolling still composites and
  uploads the visible page texture.
- `b8bd4bf` — included header width in the fit decision, so an overflowing
  title cannot be accepted as a fitting page.

Earlier implementation and design history is available in Git. New entries
should state what shipped, what was checked, and what remains unverified.
