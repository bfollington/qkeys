# qkeys — QWERTY Keyboard MIDI Instrument

## Overview

A standalone macOS app that turns a QWERTY keyboard into a fully configurable MIDI instrument. Built in Rust with egui for the UI and midir for CoreMIDI integration. Ships as a single binary with no external dependencies.

The app creates a **virtual MIDI port** that appears in any DAW (Ableton, Logic, Renoise, etc.) as a standard MIDI input device. No IAC Driver setup required.

## Why This Exists

Every DAW has a half-baked "computer keyboard as MIDI" mode (Ableton's `M` key, Renoise's two-octave layout, etc.) but none of them treat the QWERTY keyboard as a real instrument with proper layout design, chord modifiers, or configurability. Standalone tools like VMPK exist but ship with minimal presets and clunky UIs. This fills the gap.

---

## Architecture

```
┌─────────────────────────────────────────────┐
│  egui window (floating, always-on-top opt.)  │
│  ┌─────────────────────────────────────────┐ │
│  │  Visual keyboard grid (shows triggers)  │ │
│  ├─────────────────────────────────────────┤ │
│  │  Preset selector / modifier toggles     │ │
│  └─────────────────────────────────────────┘ │
└──────────────┬──────────────────────────────┘
               │ key events (egui Event::Key)
               ▼
┌──────────────────────────────┐
│  Mapping Engine              │
│  - key → base note           │
│  - apply modifiers (5th,7th) │
│  - apply inversion           │
│  - velocity / channel        │
└──────────────┬───────────────┘
               │ MIDI messages
               ▼
┌──────────────────────────────┐
│  midir virtual output port   │
│  "qkeys" appears in DAW      │
└──────────────────────────────┘
```

### Crates

| Crate | Purpose |
|-------|---------|
| `eframe` / `egui` | Window, UI, keyboard input |
| `midir` | Virtual MIDI output port via CoreMIDI |
| `serde` + `serde_json` | Preset serialization |
| `dirs` | `~/.config/qkeys/` for preset storage |

---

## Focus & Window Behaviour

This is the hardest UX problem. The app needs keyboard focus to receive events, but the user's DAW needs focus to hear output.

### Baseline

- The app window can be toggled **always-on-top** (floating above DAW).
- User clicks into the qkeys window to play, clicks back to DAW to arrange/mix.
- A clear visual indicator shows when the window has focus (border glow, color shift, or similar).
- The window should be **compact** — it's a tool panel, not a full app. Think more like a macOS utility/accessory window.

### Enhancement: Arm/Disarm Toggle

- A **global hotkey** (user-configurable, default: right Option key or CapsLock) toggles "armed" state.
- When armed: keyboard input is captured for MIDI, even if another window has focus.
- When disarmed: keyboard behaves normally for typing.
- This requires macOS Accessibility permissions (`CGEventTap` or similar). The app should request these gracefully and explain why.
- Visual indicator in the UI: armed (green) / disarmed (grey).

### Implementation Notes

- For the baseline, egui/eframe's native `Event::Key` with `physical_key` field is sufficient. Use physical keys so it works regardless of keyboard layout (Dvorak, Colemak, etc.).
- For the global hotkey enhancement, use `core-graphics` crate's `CGEventTapCreate` to intercept key events system-wide. This runs on a separate thread and sends events via a channel to the egui app.
- The global tap should **only** intercept keys that are mapped in the current preset — all other keys pass through normally.

---

## Keyboard Mapping

### Layout Model

Each preset defines a mapping from **physical key positions** to **MIDI note numbers**. The QWERTY keyboard has ~47 usable keys across 4 rows:

```
Row 0 (number row):  ` 1 2 3 4 5 6 7 8 9 0 - =
Row 1 (top alpha):   Q W E R T Y U I O P [ ]
Row 2 (home row):    A S D F G H J K L ; ' \
Row 3 (bottom row):  Z X C V B N M , . /
```

A mapping assigns each of these physical positions a MIDI note number (0-127) or marks it as unmapped.

### Built-in Presets

Ship with these out of the box:

1. **Chromatic 4-Row** — All 4 rows mapped chromatically, bottom-left = C2, spanning ~4 octaves. The "Renoise-style" layout.

2. **Piano (2-Row)** — Home row = white keys (C major scale), top row = black keys (sharps/flats). Maps naturally to how a piano keyboard is staggered. Most intuitive for people who think in piano.

3. **Isomorphic (Wicki-Hayden)** — Each row offset by a 5th from the one below. Same interval shape = same physical shape everywhere on the keyboard. Great for exploring harmony.

4. **Isomorphic (Janko)** — Rows alternate whole-tone scales, offset by a semitone. Every chord has exactly one shape regardless of key.

5. **Guitar-like** — Each row is a "string" tuned in 4ths (E-A-D-G), keys move chromatically along the string. Familiar for guitarists.

6. **Drum Rack** — Maps keys to GM drum note numbers (kick, snare, hats, etc.). Only ~16-20 keys mapped.

7. **Custom** — Blank template for user configuration.

### Preset File Format

Stored as JSON in `~/.config/qkeys/presets/`:

```json
{
  "name": "Chromatic 4-Row",
  "description": "4 octaves, chromatic, bottom-left is C2",
  "base_octave": 2,
  "velocity": 100,
  "channel": 0,
  "mapping": {
    "KeyZ": 36,
    "KeyX": 37,
    "KeyC": 38,
    ...
  },
  "modifier_keys": {
    "add_fifth": "ShiftLeft",
    "add_seventh": "ShiftRight",
    "octave_up": "ArrowUp",
    "octave_down": "ArrowDown",
    "pitch_bend_up": "ArrowRight",
    "pitch_bend_down": "ArrowLeft"
  }
}
```

Keys are identified by physical key code strings (matching egui's `Key` enum names or raw keycode identifiers).

---

## Modifiers

Modifiers add notes relative to the base note being played. They are held simultaneously with note keys.

### Interval Modifiers

Each of these, when held, adds the corresponding interval above every note being played:

| Modifier | Interval | Semitones |
|----------|----------|-----------|
| Add 5th | Perfect 5th | +7 |
| Add 3rd | Major 3rd | +4 |
| Add minor 3rd | Minor 3rd | +3 |
| Add 7th | Minor 7th | +10 |
| Add major 7th | Major 7th | +11 |
| Add 9th | Major 9th | +14 |
| Add 11th | Perfect 11th | +17 |
| Add 13th | Major 13th | +21 |
| Octave double | Octave | +12 |

Multiple modifiers can be held simultaneously (e.g. hold Add 5th + Add 3rd + press C = C major triad).

### Inversion Modifier

- A dedicated key cycles through inversions (root position → 1st → 2nd → 3rd).
- Inversion shifts the lowest N chord tones up by an octave.
- Only applies when interval modifiers are active (i.e. when playing chords).
- The current inversion state is shown in the UI.

### Pitch Bend

- Two keys for pitch bend up/down.
- While held, sends MIDI pitch bend messages.
- Ramps smoothly (not instant jump) — configurable bend range and ramp speed.
- Releases back to center when key is released.

### Octave Shift

- Two keys for octave up/down (transposing the entire keyboard ±12 semitones).
- Current octave offset shown in the UI.
- Shift+octave key could do ±1 semitone transpose instead (for fine tuning / key changes).

### Velocity

- Two keys for velocity up/down in steps (e.g. ±10).
- Or: a "velocity sensitivity" mode where velocity is determined by how many note keys are held simultaneously (more keys = louder). Experimental — could be a toggle.
- Current velocity shown in the UI.

### Sustain

- A dedicated key acts as sustain pedal (sends CC64 on/off).

---

## UI

### Layout

Compact, single-window. Three visual sections stacked vertically:

```
┌─────────────────────────────────────────────┐
│ [Preset ▼] [Ch: 1 ▼] [Vel: 100] [Oct: +0]  │  ← toolbar
├─────────────────────────────────────────────┤
│                                             │
│   ` 1 2 3 4 5 6 7 8 9 0 - =               │
│    Q W E R T Y U I O P [ ]                 │  ← keyboard grid
│     A S D F G H J K L ; '                  │
│      Z X C V B N M , . /                   │
│                                             │
├─────────────────────────────────────────────┤
│ Modifiers: [5th] [3rd] [m3] [7th] [M7]     │
│            [9th] [11th] [13th] [Oct]        │  ← modifier status
│ Inversion: Root  |  Sustain: Off            │
│ Bend: ──────●────── (center)                │
└─────────────────────────────────────────────┘
```

### Keyboard Grid

- Each key is a rounded rectangle, arranged to match the physical stagger of a real keyboard.
- Keys show their **note name** (e.g. "C3", "F#4") based on the current mapping + octave offset.
- When a key is pressed, it lights up (color highlight). Color could encode velocity or just be on/off.
- Modifier keys that are mapped show their function label instead of a note name (e.g. "5th", "Oct▲").
- Unmapped keys are dimmed/greyed out.

### Toolbar

- **Preset dropdown** — select from built-in + user presets.
- **MIDI Channel** — 1-16.
- **Velocity** — current value, click to edit or use modifier keys.
- **Octave offset** — current transposition.
- **Always-on-top toggle** (📌 pin icon).
- **Arm/Disarm toggle** (if global hotkey feature is implemented) — shows green/grey status.
- **MIDI output selector** — dropdown of available MIDI destinations (virtual port is default, but user might want to route to a specific device).

### Remap Mode

- Activated via a button or keyboard shortcut.
- In remap mode, clicking a key in the grid opens a small popover where the user can:
  - Set the MIDI note number (with a mini piano roll or number input).
  - Set the key's function (note, modifier, octave shift, etc.).
  - Clear the mapping.
- Changes are live — take effect immediately.
- Exiting remap mode prompts to save as a new preset or overwrite the current one.

### Visual Feedback

- MIDI output activity indicator (small LED-style dot that flashes on note output).
- If the virtual port has no consumers (nothing is listening), show a subtle warning: "No DAW connected".

---

## MIDI Output

### Virtual Port

- On startup, create a virtual MIDI output port named `"qkeys"` using midir.
- This appears as a MIDI input source in any DAW on the system.
- No configuration needed — it just works via CoreMIDI.

### Messages

- **Note On**: `0x9n kk vv` (channel n, key kk, velocity vv)
- **Note Off**: `0x8n kk 00` (channel n, key kk, velocity 0)
- **Pitch Bend**: `0xEn ll mm` (channel n, 14-bit bend value)
- **CC64 (Sustain)**: `0xBn 40 vv` (channel n, value 0 or 127)

### Note Management

- Track which MIDI notes are currently on (to avoid stuck notes).
- On any modifier change while notes are held: send note-off for old notes, note-on for new notes.
- On window losing focus: send all-notes-off (CC123) to prevent stuck notes.
- On app quit: send all-notes-off.

---

## Persistence

### Config Location

`~/.config/qkeys/`

```
~/.config/qkeys/
├── config.json          # global settings (last preset, window pos, MIDI channel, etc.)
└── presets/
    ├── chromatic-4row.json
    ├── piano-2row.json
    ├── wicki-hayden.json
    ├── janko.json
    ├── guitar.json
    ├── drum-rack.json
    └── my-custom-preset.json
```

### Global Config

```json
{
  "last_preset": "chromatic-4row",
  "midi_channel": 0,
  "velocity": 100,
  "octave_offset": 0,
  "always_on_top": true,
  "window_position": [100, 100],
  "window_size": [700, 400],
  "pitch_bend_range": 2,
  "pitch_bend_ramp_ms": 50
}
```

### First Run

- If `~/.config/qkeys/` doesn't exist, create it and write all built-in presets.
- Built-in presets are embedded in the binary (not loaded from disk) but are written to disk on first run so the user can edit them.

---

## Implementation Notes

### Key Event Handling

- Use `physical_key` from egui's `Event::Key` where available — this gives layout-independent key positions.
- Fall back to logical `key` if `physical_key` is `None`.
- Filter out `repeat: true` events — we only want press/release, not key repeat.
- Track key state internally (HashMap<Key, bool>) to handle press/release correctly.

### Threading Model

- Main thread: egui event loop + UI rendering.
- MIDI output: happens synchronously on the main thread (midir send is fast enough, <1ms).
- If global hotkey (CGEventTap) is implemented: separate thread with channel back to main thread.

### Polyphony

- Full polyphony — every key can be pressed simultaneously (limited by keyboard hardware's n-key rollover, typically 6-key for cheap keyboards, full rollover for mechanical).
- Each held key + active modifiers = a set of MIDI notes. Track the full set per physical key so we can cleanly release when the key comes up.

### Modifier Interaction

When a note key is pressed:
1. Look up base note from mapping.
2. Check which modifier keys are currently held.
3. Compute chord: base note + all active intervals.
4. Apply current inversion (rotate lowest N notes up an octave).
5. Clamp all notes to 0-127.
6. Send note-on for each note in the chord.

When a note key is released:
1. Send note-off for all notes that were triggered by that key (stored from step above).

When a modifier key is pressed/released while note keys are held:
1. Compute the new chord for each held note key.
2. Diff against the currently sounding notes for that key.
3. Send note-off for removed notes, note-on for added notes.

---

## Stretch Goals (not for v1)

- **MIDI input** — receive from a MIDI controller, apply the same modifier/chord logic, re-emit. Turns qkeys into a chord generator/harmonizer for hardware controllers.
- **Scale lock** — constrain all output to a selected scale (e.g. C minor pentatonic). Out-of-scale notes snap to nearest in-scale note.
- **Arpeggiator** — when holding a chord, arpeggiate the notes at a configurable rate. Sync to MIDI clock if available.
- **Multiple layers** — different modifier combos select different instruments/channels.
- **Linux/Windows support** — midir already supports these platforms. Main work is the global hotkey implementation per-platform.
- **Keyboard learning** — press a key on the physical keyboard, then assign it a note by clicking the target on a visual piano. More intuitive than editing JSON.

---

## Build & Run

```bash
cargo build --release
# binary at target/release/qkeys

# Or during development:
cargo run
```

No build scripts, no external dependencies beyond what Cargo handles. Just Rust.

The thing I'd flag for Claude Code: the modifier-while-notes-held logic is the most subtle part. It needs per-key tracking of which MIDI notes are currently sounding so releases are clean. Everything else is fairly mechanical.
