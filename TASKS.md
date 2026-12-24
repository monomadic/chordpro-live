# Tasks

Ordered by impact on a singer using the macOS viewer. `PROPOSAL.md` holds the
product decisions; this file tracks the work needed to make the current build
meet them. A task is complete only after a real window check and the relevant
automated checks. When every task in an epic is checked, the epic moves to
`HISTORY.md` (see AGENTS.md, "Working from the task list").

## P1 — dependable performance behavior

- [ ] Check actual CoreText extents at 1x and 2x against fit bounds in a
  **real 1x window**, which needs a 1x display. Everything else is done
  (HISTORY.md, 2026-10-21): `tests/page_bounds.rs` checks real CoreText ink
  at 1x and 2x across the testdata songs and window sizes, and 1x pages
  were inspected through `chordpro-live render --scale 1`. The repeatable
  capture matrix and the review procedure for that window check are in
  [docs/visual-regression.md](docs/visual-regression.md), with the last
  attempt recorded in
  [docs/visual-regression-validation.md](docs/visual-regression-validation.md);
  a candidate capture alone does not complete this task, and the 1x and 2x
  runs still need reviewing and approving as baselines.

## P2 — complete the proposed viewer

- [ ] Chord grids share `tab_size` with tablature, so the compact staff
  (0.6 of the body, was 0.78) shrank grid rows too. Give grids their own
  size, or draw them, so a grid's chords are not smaller than chords over
  lyrics.
- [ ] Manuscript page, remaining (Figma "Manuscript" page): centre each
  fret number on its column (they are set from the column's left edge,
  unmeasured), and draw chord grids with ruled bar lines, so the monospace
  face leaves the page; a short-lived note when `[` `]` change the key (`Toast/Transpose`);
  key caps in the song page's status strip as search already has.
- [ ] Chords screen, remaining (Figma "Chords" frame): keep `{tuning}` in
  the parse and show it in the screen's byline (the code reads a `tuning`
  metadata value, which nothing sets yet); the mock's `u ukulele` needs a
  ukulele chord set, so it is neither drawn nor hinted; bring the mock's
  status hints in step with the app's (`[ ] transpose     c or Esc back`);
  press `c`, `[` `]` and Escape by hand in a window (so far it is reached
  through `--chords`).
- [ ] Check the Manuscript type in a real window at 1x and 2x and on a long
  setlist; so far it is checked through headless renders and one window
  capture.
- [ ] `cargo clippy` fails on `crates/cpl-app/src/sha256.rs` under the
  current toolchain (`chunks_exact` with a constant size).

- [ ] Verify native window drops by hand: a `.chordpro` file and a folder,
  both from a song and from library search; confirm next/previous navigation.
  Worker coverage is in place; native dragging has not yet been exercised.

- [ ] Build the library, search, sidecar metadata, and setlist navigation.
  Split into:
  - [ ] Saved setlists in the sidecar: an ordered list of fingerprints,
    named, opened from search. Needs a design first: how a setlist is
    built, named, and chosen (no Figma frame exists for it yet).
- [ ] Parse chords inside a comment (`{comment: [C]Capo}`), as the
  reference does; `chordpro-live conform` reports it. Needs a design for drawing a
  comment's chords.
- [ ] Match the reference when a section starts before the previous one
  ends: `conform` over the iCloud tab library still differs on Black
  (Pearl Jam) and Are You Lonesome Tonight, which nest `{start_of_…}`.
- [ ] Lenient import of tab outside a tab section: about a dozen songs in
  the iCloud tab library (Riptide, How Soon Is Now, True Colors) have
  staff lines in a verse, drawn as lyrics. PROPOSAL.md's lenient import
  should recognise them and draw them as tablature.
- [ ] Draw the delegated notation the parser keeps (`abc`, `ly`, `svg`):
  SVG first, since it needs no external program; abc and Lilypond need a
  renderer, which is a dependency question for the user.
- [ ] Make `%{key_actual}` (and any substitution of a value the viewer
  changes) follow the live transpose; substitution now happens at parse.
- [ ] Honour markup, `{chord}`, `{image}` and the layout hints on the
  page; they agree with the reference on parse only.
- [ ] Finish the bundle as PROPOSAL.md's packaging section describes:
  `CFBundleDocumentTypes` for the song extensions together with
  `open_shim.m` (Finder delivers opened files as an Apple Event, not
  argv), `check-icon.swift`, and the version baked into the binary.
- [ ] Add the iOS host after the app and renderer boundaries are stable.

## P3 — backing tracks

Play a song's recording with the vocals and guitar removed. The design is
in [docs/proposals/backing-tracks.md](docs/proposals/backing-tracks.md)
and PROPOSAL.md's "Backing tracks"; the unknowns are PROPOSAL.md's 11–14.

- [ ] Listening spike, no code in the repo: install Demucs by hand,
  separate ten of the user's songs across styles with `htdemucs_6s`,
  listen to the backing (drums, bass, piano, other), and record per song
  the verdict, the time taken and the peak memory. The user judges; the
  result decides whether guitar removal ships or is marked experimental,
  and is written into PROPOSAL.md's unknown 11.
- [ ] Settle with the user: the play key (Space or Return, unknown 13),
  and whether ChordPro 6 has an audio directive (unknown 14).
- [x] Mock the status strip's audio states in Figma (playing, paused,
  each mix, no stems, unreadable recording): "Status strip · states" on
  the Manuscript page.
- [ ] Settle with the user: a level per stem (full, quiet, off on `1`–`6`),
  as the mock shows, beside the four mixes on `m`. The accepted proposal
  only mutes.
- [ ] Playback: the `cpl-audio` crate over AVAudioEngine, pairing by
  filename and sidecar `audio`, transport and mix state in `cpl-app`, the
  transport keys, the status strip, `--play`, `--at` and `--mix` launch
  flags, a `song.stems/` folder, whole-recording playback without stems,
  the next song's stems preloaded, and the `[audio]` config table. Checks:
  the sine-stem fixture through a headless `chordpro-live mix`, the
  frame-path guard, window captures of each strip state, and one
  listened-to song with a song change in the middle.
- [ ] Separation: `chordpro-live stems` over the `demucs` program, the
  stem folder keyed by recording hash and model, the atomic move, the
  encode null test (unknown 12), tests against a stub separator, and "has
  audio" and "has stems" on the library entry and in search.
- [ ] Read the licence of the Demucs pretrained weights before the app
  ever downloads or bundles them (it does neither while it shells out).
- [ ] Playback on iOS from a synced stems folder, after the iOS host.
