# qkeys

A standalone macOS app that turns your QWERTY keyboard into a fully configurable MIDI instrument. Built in Rust with [egui](https://github.com/emilk/egui) and [midir](https://github.com/Boddlnagg/midir).

The app creates a **virtual MIDI port** that appears in any DAW (Ableton, Logic, Renoise, etc.) as a standard MIDI input device. No IAC Driver setup required.

## Why

Every DAW has a half-baked "computer keyboard as MIDI" mode, but none of them treat the QWERTY keyboard as a real instrument with proper layout design, chord modifiers, or configurability. qkeys fills the gap.

## Install

Requires Rust 1.85+ (edition 2024).

```bash
cargo install --path .
```

Or build from source:

```bash
cargo build --release
# binary at target/release/qkeys
```

## Usage

```bash
qkeys
```

1. A window opens with a visual keyboard grid
2. Open your DAW and select **"qkeys"** as a MIDI input
3. Press keys to play notes

### Default Controls (Chromatic 4-Row preset)

**Note keys** — 4 rows mapped chromatically from C2:

```
`  1  2  3  4  5  6  7  8  9  0  -  =     ← F#4 to F#5
 Q  W  E  R  T  Y  U  I  O  P  [  ]       ← F#3 to F4
  A  S  D  F  G  H  J  K  L  ;  '  \      ← F#2 to F3
   Z  X  C  V  B  N                        ← C2 to F2
```

**Chord modifiers** (hold while pressing note keys):

| Key | Function |
|-----|----------|
| M | Add 5th (+7 semitones) |
| , | Add major 3rd (+4) |
| . | Add minor 3rd (+3) |
| / | Add minor 7th (+10) |

Hold multiple modifiers simultaneously — e.g. M + , + a note key = major triad.

**Other controls:**

| Key | Function |
|-----|----------|
| Arrow Up/Down | Octave shift |
| Arrow Left/Right | Pitch bend (smooth ramp) |
| Tab | Cycle chord inversion (root/1st/2nd/3rd) |
| Space | Sustain pedal (CC64) |

### Presets

Switch presets from the toolbar dropdown:

- **Chromatic 4-Row** — All 4 rows chromatic, Renoise-style
- **Piano 2-Row** — Home row = white keys, top row = black keys
- **Wicki-Hayden** — Isomorphic, rows offset by perfect 5th
- **Janko** — Isomorphic, alternating whole-tone rows
- **Guitar** — Rows tuned in 4ths (E-A-D-G), all keys are notes
- **Drum Rack** — GM drum mapping on MIDI channel 10
- **Custom** — Blank template

### Remap Mode

Click **Remap** in the toolbar to enter remap mode. Click any key in the grid to reassign it as a MIDI note, modifier, or unmapped. Save changes as a new preset or overwrite the current one.

## Configuration

Presets and settings are stored in `~/.config/qkeys/`:

```
~/.config/qkeys/
├── config.json          # last preset, MIDI channel, velocity, octave offset
└── presets/
    ├── chromatic-4-row.json
    ├── piano-2-row.json
    └── ...
```

Built-in presets are written to disk on first run so you can edit the JSON directly.

## Building

```bash
cargo build              # debug
cargo build --release    # release
cargo test               # run tests
cargo clippy             # lint
```

## License

MIT
