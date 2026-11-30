# Backing tracks — proposal

*Status: proposed 2026-11-30, not accepted. Nothing here is built. Until
the user accepts it, [PROPOSAL.md](../../PROPOSAL.md) stands unchanged and
this file settles nothing; "What acceptance changes" at the end lists the
edits acceptance would make there and in TASKS.md.*

## The pitch in one paragraph

A song can have a recording beside it. The viewer plays that recording
while the chart is up, with the **vocals and the guitar taken out**, so
the singer and the guitarist play over the rest of the band. The removal
is done once, ahead of time, by a source-separation model that splits the
recording into stems; the viewer then plays the stems in sync and mutes
the ones the performer is replacing. Nothing is separated during a song,
nothing is written to a `.cho` file, and a song with no recording behaves
exactly as it does today.

## What the performer gets

- `song.mp3` (or `.m4a`, `.flac`, `.wav`, `.aiff`) beside `song.cho` is
  that song's recording. No directive, no setup.
- Before the gig, `chordpro-live stems <folder>` separates every recording
  it finds. It takes minutes per song and is never run from the stage.
- On the page, one key plays and pauses. The status strip shows the
  position and what is muted: `▶ 1:05 / 3:42 · no vocals, no guitar`.
- One key cycles the mix: **backing** (vocals and guitar out, the
  default), **no vocals**, **no guitar**, **full**. The switch is
  immediate because all stems are already playing; only gains change.
- A song without stems still plays its recording, whole, and the strip
  says `full mix (no stems)` so the reason is visible.

## How it meets the product contract

| Rule | What this feature does about it |
|---|---|
| The page is always readable | Audio adds nothing to the page but text in the status strip. No waveform, no transport bar. |
| Nothing surprising happens during a song | Playback never starts by itself. Separation never starts by itself. A song change fades the audio out and stops it. Audio files are read on an audio I/O thread, never on the frame path. A missing or unreadable file is a status-strip note, not a dialog. |
| Lyrics first | Unaffected. |
| Instant song change | The next song's stems are opened and their first buffers read while the worker is idle, next to the page preload that already happens. |
| Sidecar only, never write a song file | The pairing is by filename; anything the filename cannot say goes in `library.toml`. Stems go in a cache folder. |
| No winit, wgpu or UIKit types in `cpl-app` | `cpl-app` holds transport state and emits plain commands. AVFoundation stays in a new `cpl-audio` crate. |
| Lean dependencies | Playback needs no new crate (below). Separation, as recommended, needs none either: it shells out, as `conform` does. |

## Design

### 1. Finding the recording

In order:

1. A sidecar `audio = "…"` path on the song's `[song.<fingerprint>]`
   table, set by dropping an audio file on the window while that song is
   up.
2. A file with the song file's stem and an audio extension in the same
   folder (`[audio] extensions` in the config). This is the rule
   PROPOSAL.md already gives for `song.lrc`.

A file of several songs (`{new_song}`) pairs only through the sidecar,
since one filename cannot name three recordings. The library scan stats
the sibling on the worker and stores "has audio" and "has stems" on the
`Entry`, so search can show and filter on them later.

ChordPro 6 has, as far as I know, no audio directive; this should be
checked against chordpro.org before acceptance (the local spec checkout at
`~/src/chordpro-library` was not present on this machine). If one exists,
it outranks rule 2.

DRM-protected files (Apple Music downloads) cannot be decoded and are
reported as unreadable.

### 2. Separation

**The model.** Removing vocals *and* guitar needs a model with a guitar
stem. Hybrid Transformer Demucs's six-source model, `htdemucs_6s`, gives
drums, bass, vocals, guitar, piano and other. The common four-stem models
(Open-Unmix, Spleeter's 4 and 5 stems, the default `htdemucs`) have no
guitar stem: guitar lands in "other" with keyboards and strings, and
cannot be muted alone. Newer RoFormer-family models beat Demucs on vocals,
and community guitar models exist for them, but Demucs is the one
well-known open model that ships all six in one pass. The model name is a
config key, so it can be swapped without a design change.

**How good it is — the main risk.** Vocal removal with these models is
good. Guitar removal is noticeably weaker:

- distorted and heavily effected guitars bleed into "other" and survive;
- acoustic strumming leaves a faint, phasey residue;
- when the guitar *is* the arrangement (solo singer-songwriter), what
  remains is thin, sometimes only room sound and artefacts;
- Demucs's own notes rate the six-source model's guitar as acceptable and
  its piano as poor, so piano may smear into "other". That is harmless
  here because both stay in the backing.

Whether this is good enough to rehearse or perform over is a listening
judgement on the user's own songs, which is why Phase 0 is a listening
spike and nothing else.

**Where it runs.** Four options were considered:

| Option | Cost | Verdict |
|---|---|---|
| **A. Shell out to the `demucs` program** (Python; found via `$CPL_DEMUCS`, then `PATH`) | No crate, no bundled weights. The user installs Python and PyTorch (a couple of GB). Mac only. | **Recommended first.** Same shape as `conform` and the reference `chordpro`. |
| **B. In-process inference** (Core ML, or ONNX Runtime through a crate) | A large new dependency or a model conversion that may not survive Demucs's STFT and transformer layers; weights of tens of MB fetched on first use. | The only route to separating on iOS or in a self-contained `.app`. A later spike, not a first step. |
| **C. Vendor a C++ port** (`demucs.cpp`) through `cc` | A cross-compiled C++ library with Eigen, CPU only and slow. | Rejected: it breaks the "no cross-compiled C library" simplification the iOS section relies on. |
| **D. Bring your own stems** | None. | **Always supported**, see below. It is also the escape hatch when another tool (Logic Pro's Stem Splitter, UVR) separates a song better. |

No public Apple API separates stems; the one in Apple Music and Logic is
not available to apps.

**The command.** `chordpro-live stems <song-or-folder>…` separates each
paired recording that has no current stems, prints one line per song, and
exits non-zero if any failed. `--force` redoes them; `--model` overrides
the config. It decodes the output, checks that all six stems have the
recording's length and sample rate, encodes them, and only then moves the
finished folder into place, so a killed run never leaves half a song.

Demucs on a CPU takes roughly 1.5 times a track's length; on Apple silicon
with GPU acceleration it is well under real time. A fifty-song library is
an unattended job of minutes to an hour or two. A row action in search
("separate this song") can follow once the command exists; it would run
the same job at background priority and is refused while audio is playing.

Centre-channel cancellation (the "karaoke" trick of subtracting left from
right) is rejected: it needs no model, but it removes bass and kick along
with the vocal and cannot touch guitar.

### 3. Where stems live

```
~/Library/Application Support/chordpro-live/stems/
  <sha256 of the recording>/<model>/
    drums.m4a  bass.m4a  vocals.m4a  guitar.m4a  piano.m4a  other.m4a
    stems.toml        model, source length, sample rate, tool version
```

- Keyed by the recording's content hash (the existing `sha256.rs`) and the
  model, so a renamed or moved recording keeps its stems and a model
  change never plays stale ones.
- Application Support, not Caches: the system may purge Caches, and stems
  vanishing before a gig is the surprise rule 2 forbids. `[audio]
  stems_folder` moves it, for instance into iCloud Drive so an iPad sees
  stems the Mac made.
- **All six stems are kept**, not a pre-mixed backing. Muting is then a
  gain change, the performer chooses per song what to replace, and a later
  pitch-follow (below) can leave drums untouched.
- AAC at 256 kbit/s is about 7.7 MB per stem for a four-minute song, so
  about 46 MB per song; lossless would be several times that. `[audio]
  stem_format` chooses. Encoding and decoding go through AVFoundation, so
  neither needs ffmpeg.
- **Bring your own:** a `song.stems/` folder beside the song holding files
  named for the stems wins over the cache. Any names are accepted; names
  the mix does not know count as backing.

### 4. Playback (`cpl-audio`, new crate)

AVAudioEngine, which is the same framework on macOS and iOS: one
`AVAudioPlayerNode` per stem into the main mixer, every node started
against the same host time so the stems stay sample-aligned, and a short
gain ramp on every mute, pause and stop so nothing clicks. It is reached
through a small Objective-C shim compiled by `cc`, exactly as
`cpl-render`'s `text_shim.m` reaches CoreText. **No new crate
dependency.** The crate's Rust surface is plain: `load(stems)`, `play`,
`pause`, `seek(seconds)`, `set_gains([f32])`, `position() -> seconds`,
`stop`.

`cpl-app` owns the product state — which song has audio, transport state,
the mix — and returns `AudioCommand`s to the host beside the frame, as it
returns other host actions. The host passes them to `cpl-audio` and feeds
the position back as an input event a few times a second, which is all
the status strip needs. `cpl-app` never sees an AVFoundation type, and its
tests drive the transport with a fake clock.

On iOS the host additionally sets the audio session to playback and pauses
on an interruption (a call) or a route change (headphones pulled).
PROPOSAL.md's statement that iOS "needs no media layer" stays true in the
sense that matters there: a system framework, no cross-compiled library.

### 5. On the page

| Key | Action |
|---|---|
| Return | Play or pause |
| `,` `.` | Seek back or forward `[audio] seek_seconds` |
| `;` | Back to the start |
| `m` | Cycle the mix: backing, no vocals, no guitar, full |

PROPOSAL.md reserves Space for play and pause in the planned sync mode,
but Space scrolls and turns pages today and a foot pedal may send it, so
Return is proposed and the conflict is listed as an open decision. Every
state has a launch flag for captures and tests: `--play`, `--at 1:05`,
`--mix backing|no-vocals|no-guitar|full`.

The mix last used is remembered per song in the sidecar (`mix`), as
`transpose` already is. Transposing the chart does not change the
recording; the strip shows the mismatch (`audio in original key`) rather
than hiding it.

### 6. Config

```toml
[audio]
extensions    = ["m4a", "mp3", "flac", "wav", "aiff"]
stems_folder  = ""            # empty: Application Support/chordpro-live/stems
model         = "htdemucs_6s"
stem_format   = "aac"         # or "alac"
mute          = ["vocals", "guitar"]   # the "backing" mix
seek_seconds  = 5
fade_ms       = 30
```

## Later, deliberately not in the first build

- **The recording as the sync clock.** PROPOSAL.md's line following wants
  a clock and a `{duration}`; a playing recording supplies both exactly.
  An `audio_offset` in the sidecar would mark where the first line starts.
  This is the feature's biggest second-order payoff and belongs with
  Phase 4, the singer.
- **Pitch-follow.** Shifting the backing by the live transpose with
  `AVAudioUnitTimePitch`, leaving the drum stem unshifted. Quality past
  two or three semitones is doubtful; needs its own listening test.
- **Tempo change and section looping** for practice.
- **Separation inside the app and on iOS** (option B).

Audio *following* — tracking a live performance through the microphone —
stays out of scope, as PROPOSAL.md already settles.

## Unknowns

1. **Is the guitar removal good enough?** *Spike:* run `htdemucs_6s` over
   ten of the user's songs across styles, listen to drums+bass+piano+other,
   and note per song: usable, usable for rehearsal only, or not. If most
   are not, the feature ships as "no vocals" with guitar removal marked
   experimental, or waits for a better model.
2. **Stem alignment after encoding.** AAC adds encoder delay. *Check:* a
   null test — decode the six encoded stems, sum them, subtract the
   decoded recording, and require the residue to stay below a threshold
   and to show no offset.
3. **Model weights licence.** Demucs's code is MIT; the terms of the
   pretrained weights must be read before the app downloads or bundles
   them. Option A sidesteps this, since the user installs Demucs.
4. **Demucs's upkeep.** The original repository is archived and the
   author's fork is lightly maintained. The stems folder contract (option
   D) means the viewer does not depend on any one separator.
5. **Memory and time on the user's Mac** for long tracks. *Measurement:*
   the Phase 0 spike records both.
6. **The play key** (Space or Return), above.

## Verification

- `cpl-app`: transport and mix state under a fake clock; pairing rules;
  sidecar round-trip of `audio` and `mix`.
- `cpl-audio`: a fixture of six one-second sine stems at different
  pitches. A headless `chordpro-live mix song.cho --mix backing --out
  mix.wav` renders offline through the same engine graph; the test checks
  the muted pitches are absent and the others are sample-aligned.
- `chordpro-live stems` against a stub separator script, so CI needs no
  Python: argument passing, the atomic move, refusal of short or
  mismatched output.
- A drift guard that `frame()` opens no audio file, beside the existing
  filesystem guard.
- Real window check: captures through `--play --at` of the status strip
  in each mix, and one listened-to run of a full song with a song change
  in the middle.
- Tests and captures keep passing `--store` and `--config`, and add
  `[audio] stems_folder` under `tests/fixtures/` so none touch the user's
  stems.

## Phases

Each ends with something that runs.

- **Phase 0 — listening spike, a day.** Install Demucs by hand, separate
  ten songs, listen, time it. No code in the repo. Decides unknown 1 and
  whether to go on.
- **Phase 1 — playback.** `cpl-audio`, pairing, the transport keys and
  status strip, bring-your-own stems, whole-recording playback when there
  are none. Useful alone with stems from any tool.
- **Phase 2 — separation.** The `stems` subcommand over Demucs, the cache
  folder, the null test, "has audio" and "has stems" in search.
- **Phase 3 — iOS.** Playback in the iOS host from a synced stems folder.
  Depends on the iOS host existing.
- **Later.** The sync clock, pitch-follow, in-app separation.

## What acceptance changes

- PROPOSAL.md: a "Backing tracks" section summarising the design;
  `cpl-audio` in the architecture tree; the unknowns above added to the
  ranked list; the phases folded in; the iOS "no media layer" sentence
  reworded; "Settled decisions" gains the rules here (stems are separated
  ahead of time, never during a song; six stems kept; pairing by filename
  and sidecar).
- TASKS.md: a new epic with Phase 0's spike as its first task.
- AGENTS.md: this file in "Where things are written down", and the
  feature under "Still planned".
- `docs/architecture/audio.md` when Phase 1 lands.
- Figma: the status strip's audio states.
