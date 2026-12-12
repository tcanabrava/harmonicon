# Options

**Main Menu → Options** holds every audio and display setting:

![Options page](images/options.png)

- **Music** / **Metronome volume** sliders.
- **Input lag** slider — manually nudges the same offset
  [Calibrating Input Lag](calibration.md) sets automatically; the results
  screen after a scored song also offers a one-click "apply the measured
  offset" shortcut if your timing consistently reads early or late.
- **Microphone** — a dropdown of every input device your system reports.
  A warning banner appears here (and nowhere else) if no working
  microphone is detected; see
  [Troubleshooting](troubleshooting.md#no-microphone-detected).
- **Pitch detect** — choose **JIT-MPE** for live chords, including strummed
  guitar. The trained detector runs on your device. **FFT** is the
  low-cost default. **NMF** also detects chords. **YIN**, **pYIN**, and
  **MPM** follow one pitch at a time.
- **Note labels** — swaps the up/down arrow on falling notes for the
  actual hole number in [Play 2D](play-2d.md).
- **Adaptive Difficulty** — off by default; turns on gradual note
  unlocking for every song (see [Playing a Song](playing-a-song.md)). One
  setting shared by every song, not picked per song — the pause menu's own
  toggle during a song changes this same setting.
- **Fullscreen** — borderless fullscreen on the current display.
- **Colorblind Palette** — a fixed colorblind-safe blow/draw colour pair
  on the highway instead of the current theme's note colours.
- **Reduced Motion** — stills the decorative motion on the highway: the
  pop when a note is hit, the flowing animation on note tails and the
  shimmer on a held note. Notes
  keep scrolling as usual (that *is* the game), a missed note still
  shrinks — just immediately, without the movement into it — and the hit
  line never moves either way. On the skill tree, opening or closing a
  unit snaps straight to the new layout instead of animating.
- **Zoom** — scales the whole interface, in steps of 100%, 125%, 150%,
  175% and 200%, each marked under the slider. How far it goes depends on
  the window: it always leaves at least a 1280×720 screen's worth of room, so
  on a 1920×1080 window it stops at 150%, and never passes 200%. After
  each change the game asks whether to keep it; if you don't answer
  within 15 seconds (or press `Esc`, or choose No), the previous zoom
  comes back.
- **Theme** — opens the [theme picker](themes.md).
- **Lessons & songs** — where your lessons and songs come from, and
  their updates: see [Lessons & Songs](content-sources.md).
- **Calibrate input lag** — opens [input-lag calibration](calibration.md).

## My instruments

What you play on, so you only say it once:

- **Guitar tuning** — the tuning your guitar is in, or **As each song is
  written** to follow each chart. A song written for another tuning plays
  the same notes on the frets yours needs.
- **Guitar capo** — the fret your capo is on, **No capo**, or as each
  song is written.
- **Flute foot joint** — a C or B foot, or as each song is written. Notes
  below your foot are shown but not counted.
- **Flute fingering chart** — shown or hidden under a flute part's
  highway; the same setting as the pause menu's **Fingering chart**.
- **Voice type** — soprano, mezzo-soprano, alto, tenor, baritone or bass,
  each listed with its range, or as each song is written. The Note
  Trainer drills that range, and a song written for another voice is sung
  whole octaves away to fit it, the way a tenor sings a soprano's melody
  an octave down.

The page before each guitar or flute song opens on these, and an answer
given there is saved here too.

All Options settings persist to disk automatically and apply the moment
you change them — there's no separate "Apply" or "Save" step.
