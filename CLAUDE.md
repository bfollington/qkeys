# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

qkeys is a macOS app that turns a QWERTY keyboard into a configurable MIDI instrument. Built in Rust with egui/eframe for UI and midir for CoreMIDI virtual port output. Ships as a single binary. See SPEC.md for the full design document.

## Build & Run

```bash
cargo build              # debug build
cargo build --release    # release build (target/release/qkeys)
cargo run                # build and run (dev)
cargo test               # run all tests
cargo test <test_name>   # run a single test
cargo clippy             # lint
cargo fmt                # format
```

Uses Rust edition 2024.

## Module Structure

```
src/
├── main.rs      # Entry point, eframe::run_native()
├── app.rs       # QkeysApp struct, eframe::App impl, event loop, remap mode
├── midi.rs      # MidiPort wrapper: virtual port, note on/off, CC, pitch bend
├── mapping.rs   # Preset/ModifierType/KeyRole structs, compute_chord(), key↔string conversion
├── presets.rs   # 7 built-in preset definitions (chromatic_4row, piano_2row, etc.)
├── config.rs    # GlobalConfig persistence, ~/.config/qkeys/ management
└── ui.rs        # render_toolbar, render_keyboard_grid, render_modifier_status
```

## Architecture

Three layers, all on the main thread:

1. **UI (ui.rs)** — Three-panel egui layout: toolbar (top), keyboard grid (center), modifier status (bottom). Keyboard grid renders 4 rows with QWERTY stagger using painter API. Remap mode allows clicking keys to reassign notes/modifiers.

2. **Mapping Engine (mapping.rs, presets.rs)** — `Preset` maps key strings to MIDI notes or `ModifierType` variants. `compute_chord(base_note, intervals, inversion, octave_offset)` returns the full note set. `KeyRole` enum: `Note(u8) | Modifier(ModifierType) | Unmapped`.

3. **MIDI Output (midi.rs)** — `MidiPort` wraps `midir::MidiOutputConnection` with a virtual port named "qkeys". Methods: `note_on`, `note_off`, `all_notes_off` (CC123), `send_cc`, `send_pitch_bend` (14-bit).

**Critical data flow in app.rs:**
- `key_states: HashSet<Key>` — currently pressed physical keys
- `note_tracker: HashMap<Key, Vec<u8>>` — maps each held key to its sounding MIDI notes
- `held_base_notes: HashMap<Key, u8>` — base note per held key (needed for recomputing chords when modifiers change)
- `active_modifiers: HashSet<Key>` — currently held modifier keys (AddInterval, Sustain, PitchBend)

When modifiers change while notes are held: recompute chord for each held key, diff old vs new notes, send note-off/note-on for changes only.

## Key Design Decisions

- **Physical keys over logical** — `physical_key.unwrap_or(key)` for layout independence (Dvorak, Colemak).
- **Key repeat filtered** — only press/release events, never `repeat: true`.
- **Modifier key constraint** — egui doesn't distinguish ShiftLeft/ShiftRight. Bottom-row right-side keys (M, Comma, Period, Slash) serve as interval modifiers in most presets. Guitar preset uses all bottom-row keys for notes instead.
- **Presets are JSON** in `~/.config/qkeys/presets/`. Built-in presets embedded in binary, written to disk on first run. Key names match `egui::Key` Debug format (e.g. "Z", "Num1", "Semicolon").
- **Config** at `~/.config/qkeys/config.json` — saved on preset change and app exit.
- **Pitch bend ramping** — lerp toward target each frame (0.15 factor), convert to 14-bit MIDI value.
- **Focus loss safety** — `all_notes_off()` clears tracker, sends CC123, resets pitch bend to center.

## Preset Types

Seven built-in: Chromatic 4-Row, Piano 2-Row, Wicki-Hayden, Janko, Guitar, Drum Rack (channel 10), Custom (blank).

## Dependencies

- `eframe` 0.33 — window + UI + keyboard input (re-exports `egui`)
- `midir` 0.10 — virtual MIDI output via CoreMIDI (`os::unix::VirtualOutput`)
- `serde` + `serde_json` — preset/config serialization
- `dirs` 6 — home directory resolution
