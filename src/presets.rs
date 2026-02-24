use crate::mapping::{Preset, ModifierType};
use std::collections::HashMap;

pub fn chromatic_4row() -> Preset {
    let mut mapping = HashMap::new();
    // Row 3 (bottom) - note keys only Z through N
    mapping.insert("Z".into(), 36u8);  // C2
    mapping.insert("X".into(), 37);     // C#2
    mapping.insert("C".into(), 38);     // D2
    mapping.insert("V".into(), 39);     // D#2
    mapping.insert("B".into(), 40);     // E2
    mapping.insert("N".into(), 41);     // F2
    // Row 2 (home row)
    mapping.insert("A".into(), 42);     // F#2
    mapping.insert("S".into(), 43);     // G2
    mapping.insert("D".into(), 44);     // G#2
    mapping.insert("F".into(), 45);     // A2
    mapping.insert("G".into(), 46);     // A#2
    mapping.insert("H".into(), 47);     // B2
    mapping.insert("J".into(), 48);     // C3
    mapping.insert("K".into(), 49);     // C#3
    mapping.insert("L".into(), 50);     // D3
    mapping.insert("Semicolon".into(), 51); // D#3
    mapping.insert("Quote".into(), 52);     // E3
    mapping.insert("Backslash".into(), 53); // F3
    // Row 1 (top alpha)
    mapping.insert("Q".into(), 54);     // F#3
    mapping.insert("W".into(), 55);     // G3
    mapping.insert("E".into(), 56);     // G#3
    mapping.insert("R".into(), 57);     // A3
    mapping.insert("T".into(), 58);     // A#3
    mapping.insert("Y".into(), 59);     // B3
    mapping.insert("U".into(), 60);     // C4 (middle C)
    mapping.insert("I".into(), 61);     // C#4
    mapping.insert("O".into(), 62);     // D4
    mapping.insert("P".into(), 63);     // D#4
    mapping.insert("OpenBracket".into(), 64);  // E4
    mapping.insert("CloseBracket".into(), 65); // F4
    // Row 0 (number row)
    mapping.insert("Backtick".into(), 66);  // F#4
    mapping.insert("Num1".into(), 67);      // G4
    mapping.insert("Num2".into(), 68);      // G#4
    mapping.insert("Num3".into(), 69);      // A4
    mapping.insert("Num4".into(), 70);      // A#4
    mapping.insert("Num5".into(), 71);      // B4
    mapping.insert("Num6".into(), 72);      // C5
    mapping.insert("Num7".into(), 73);      // C#5
    mapping.insert("Num8".into(), 74);      // D5
    mapping.insert("Num9".into(), 75);      // D#5
    mapping.insert("Num0".into(), 76);      // E5
    mapping.insert("Minus".into(), 77);     // F5
    mapping.insert("Equals".into(), 78);    // F#5

    let mut modifier_keys = HashMap::new();
    // Bottom-row right side as interval modifiers
    modifier_keys.insert("M".into(), ModifierType::AddInterval(7));      // 5th
    modifier_keys.insert("Comma".into(), ModifierType::AddInterval(4));  // maj 3rd
    modifier_keys.insert("Period".into(), ModifierType::AddInterval(3)); // min 3rd
    modifier_keys.insert("Slash".into(), ModifierType::AddInterval(10)); // min 7th
    // Arrow keys
    modifier_keys.insert("ArrowUp".into(), ModifierType::OctaveUp);
    modifier_keys.insert("ArrowDown".into(), ModifierType::OctaveDown);
    modifier_keys.insert("ArrowLeft".into(), ModifierType::PitchBendDown);
    modifier_keys.insert("ArrowRight".into(), ModifierType::PitchBendUp);
    // Space and Tab
    modifier_keys.insert("Space".into(), ModifierType::Sustain);
    modifier_keys.insert("Tab".into(), ModifierType::InversionCycle);

    Preset {
        name: "Chromatic 4-Row".into(),
        description: "4 rows mapped chromatically, bottom-left is C2. Renoise-style layout.".into(),
        base_octave: 2,
        velocity: 100,
        channel: 0,
        mapping,
        modifier_keys,
    }
}

pub fn piano_2row() -> Preset {
    let mut mapping = HashMap::new();
    // Home row = white keys (C major scale starting from C3)
    mapping.insert("A".into(), 48);  // C3
    mapping.insert("S".into(), 50);  // D3
    mapping.insert("D".into(), 52);  // E3
    mapping.insert("F".into(), 53);  // F3
    mapping.insert("G".into(), 55);  // G3
    mapping.insert("H".into(), 57);  // A3
    mapping.insert("J".into(), 59);  // B3
    mapping.insert("K".into(), 60);  // C4
    mapping.insert("L".into(), 62);  // D4
    mapping.insert("Semicolon".into(), 64); // E4
    mapping.insert("Quote".into(), 65);     // F4

    // Top row = black keys at staggered positions
    mapping.insert("W".into(), 49);  // C#3
    mapping.insert("E".into(), 51);  // D#3
    mapping.insert("T".into(), 54);  // F#3
    mapping.insert("Y".into(), 56);  // G#3
    mapping.insert("U".into(), 58);  // A#3
    mapping.insert("O".into(), 61);  // C#4
    mapping.insert("P".into(), 63);  // D#4

    let mut modifier_keys = HashMap::new();
    // Bottom row right side as modifiers same as chromatic
    modifier_keys.insert("M".into(), ModifierType::AddInterval(7));      // 5th
    modifier_keys.insert("Comma".into(), ModifierType::AddInterval(4));  // maj 3rd
    modifier_keys.insert("Period".into(), ModifierType::AddInterval(3)); // min 3rd
    modifier_keys.insert("Slash".into(), ModifierType::AddInterval(10)); // min 7th
    // Arrow keys, Space, Tab same as chromatic
    modifier_keys.insert("ArrowUp".into(), ModifierType::OctaveUp);
    modifier_keys.insert("ArrowDown".into(), ModifierType::OctaveDown);
    modifier_keys.insert("ArrowLeft".into(), ModifierType::PitchBendDown);
    modifier_keys.insert("ArrowRight".into(), ModifierType::PitchBendUp);
    modifier_keys.insert("Space".into(), ModifierType::Sustain);
    modifier_keys.insert("Tab".into(), ModifierType::InversionCycle);

    Preset {
        name: "Piano 2-Row".into(),
        description: "Piano-style layout with white keys on home row and black keys on top row.".into(),
        base_octave: 3,
        velocity: 100,
        channel: 0,
        mapping,
        modifier_keys,
    }
}

pub fn wicki_hayden() -> Preset {
    let mut mapping = HashMap::new();
    // Row 3: Each row offset by +7 (perfect 5th)
    mapping.insert("Z".into(), 48);  // C3
    mapping.insert("X".into(), 50);  // D3
    mapping.insert("C".into(), 52);  // E3
    mapping.insert("V".into(), 54);  // F#3
    mapping.insert("B".into(), 56);  // G#3
    mapping.insert("N".into(), 58);  // A#3

    // Row 2
    mapping.insert("A".into(), 55);  // G3
    mapping.insert("S".into(), 57);  // A3
    mapping.insert("D".into(), 59);  // B3
    mapping.insert("F".into(), 61);  // C#4
    mapping.insert("G".into(), 63);  // D#4
    mapping.insert("H".into(), 65);  // F4
    mapping.insert("J".into(), 67);  // G4
    mapping.insert("K".into(), 69);  // A4
    mapping.insert("L".into(), 71);  // B4

    // Row 1
    mapping.insert("Q".into(), 62);  // D4
    mapping.insert("W".into(), 64);  // E4
    mapping.insert("E".into(), 66);  // F#4
    mapping.insert("R".into(), 68);  // G#4
    mapping.insert("T".into(), 70);  // A#4
    mapping.insert("Y".into(), 72);  // C5
    mapping.insert("U".into(), 74);  // D5
    mapping.insert("I".into(), 76);  // E5
    mapping.insert("O".into(), 78);  // F#5
    mapping.insert("P".into(), 80);  // G#5

    // Row 0
    mapping.insert("Backtick".into(), 69); // A4
    mapping.insert("Num1".into(), 71);     // B4
    mapping.insert("Num2".into(), 73);     // C#5
    mapping.insert("Num3".into(), 75);     // D#5
    mapping.insert("Num4".into(), 77);     // F5
    mapping.insert("Num5".into(), 79);     // G5
    mapping.insert("Num6".into(), 81);     // A5
    mapping.insert("Num7".into(), 83);     // B5
    mapping.insert("Num8".into(), 85);     // C#6
    mapping.insert("Num9".into(), 87);     // D#6
    mapping.insert("Num0".into(), 89);     // F6
    mapping.insert("Minus".into(), 91);    // G6
    mapping.insert("Equals".into(), 93);   // A6

    let mut modifier_keys = HashMap::new();
    modifier_keys.insert("M".into(), ModifierType::AddInterval(7));
    modifier_keys.insert("Comma".into(), ModifierType::AddInterval(4));
    modifier_keys.insert("Period".into(), ModifierType::AddInterval(3));
    modifier_keys.insert("Slash".into(), ModifierType::AddInterval(10));
    modifier_keys.insert("ArrowUp".into(), ModifierType::OctaveUp);
    modifier_keys.insert("ArrowDown".into(), ModifierType::OctaveDown);
    modifier_keys.insert("ArrowLeft".into(), ModifierType::PitchBendDown);
    modifier_keys.insert("ArrowRight".into(), ModifierType::PitchBendUp);
    modifier_keys.insert("Space".into(), ModifierType::Sustain);
    modifier_keys.insert("Tab".into(), ModifierType::InversionCycle);

    Preset {
        name: "Wicki-Hayden".into(),
        description: "Isomorphic layout with rows offset by perfect 5th (+7 semitones).".into(),
        base_octave: 3,
        velocity: 100,
        channel: 0,
        mapping,
        modifier_keys,
    }
}

pub fn janko() -> Preset {
    let mut mapping = HashMap::new();
    // Row 3 (whole-tone scale 1)
    mapping.insert("Z".into(), 48);  // C3
    mapping.insert("X".into(), 50);  // D3
    mapping.insert("C".into(), 52);  // E3
    mapping.insert("V".into(), 54);  // F#3
    mapping.insert("B".into(), 56);  // G#3
    mapping.insert("N".into(), 58);  // A#3

    // Row 2 (whole-tone scale 2)
    mapping.insert("A".into(), 49);  // C#3
    mapping.insert("S".into(), 51);  // D#3
    mapping.insert("D".into(), 53);  // F3
    mapping.insert("F".into(), 55);  // G3
    mapping.insert("G".into(), 57);  // A3
    mapping.insert("H".into(), 59);  // B3
    mapping.insert("J".into(), 61);  // C#4
    mapping.insert("K".into(), 63);  // D#4
    mapping.insert("L".into(), 65);  // F4

    // Row 1 (whole-tone scale 1 +12)
    mapping.insert("Q".into(), 60);  // C4
    mapping.insert("W".into(), 62);  // D4
    mapping.insert("E".into(), 64);  // E4
    mapping.insert("R".into(), 66);  // F#4
    mapping.insert("T".into(), 68);  // G#4
    mapping.insert("Y".into(), 70);  // A#4
    mapping.insert("U".into(), 72);  // C5
    mapping.insert("I".into(), 74);  // D5
    mapping.insert("O".into(), 76);  // E5
    mapping.insert("P".into(), 78);  // F#5

    // Row 0 (whole-tone scale 2 +12)
    mapping.insert("Backtick".into(), 61); // C#4
    mapping.insert("Num1".into(), 63);     // D#4
    mapping.insert("Num2".into(), 65);     // F4
    mapping.insert("Num3".into(), 67);     // G4
    mapping.insert("Num4".into(), 69);     // A4
    mapping.insert("Num5".into(), 71);     // B4
    mapping.insert("Num6".into(), 73);     // C#5
    mapping.insert("Num7".into(), 75);     // D#5
    mapping.insert("Num8".into(), 77);     // F5
    mapping.insert("Num9".into(), 79);     // G5
    mapping.insert("Num0".into(), 81);     // A5
    mapping.insert("Minus".into(), 83);    // B5
    mapping.insert("Equals".into(), 85);   // C#6

    let mut modifier_keys = HashMap::new();
    modifier_keys.insert("M".into(), ModifierType::AddInterval(7));
    modifier_keys.insert("Comma".into(), ModifierType::AddInterval(4));
    modifier_keys.insert("Period".into(), ModifierType::AddInterval(3));
    modifier_keys.insert("Slash".into(), ModifierType::AddInterval(10));
    modifier_keys.insert("ArrowUp".into(), ModifierType::OctaveUp);
    modifier_keys.insert("ArrowDown".into(), ModifierType::OctaveDown);
    modifier_keys.insert("ArrowLeft".into(), ModifierType::PitchBendDown);
    modifier_keys.insert("ArrowRight".into(), ModifierType::PitchBendUp);
    modifier_keys.insert("Space".into(), ModifierType::Sustain);
    modifier_keys.insert("Tab".into(), ModifierType::InversionCycle);

    Preset {
        name: "Janko".into(),
        description: "Isomorphic layout with alternating whole-tone scale rows.".into(),
        base_octave: 3,
        velocity: 100,
        channel: 0,
        mapping,
        modifier_keys,
    }
}

pub fn guitar() -> Preset {
    let mut mapping = HashMap::new();
    // Row 3 (E string, tuned to E2=40)
    mapping.insert("Z".into(), 40);      // E2
    mapping.insert("X".into(), 41);      // F2
    mapping.insert("C".into(), 42);      // F#2
    mapping.insert("V".into(), 43);      // G2
    mapping.insert("B".into(), 44);      // G#2
    mapping.insert("N".into(), 45);      // A2
    mapping.insert("M".into(), 46);      // A#2
    mapping.insert("Comma".into(), 47);  // B2
    mapping.insert("Period".into(), 48); // C3
    mapping.insert("Slash".into(), 49);  // C#3

    // Row 2 (A string, tuned to A2=45, +5 semitones from E)
    mapping.insert("A".into(), 45);          // A2
    mapping.insert("S".into(), 46);          // A#2
    mapping.insert("D".into(), 47);          // B2
    mapping.insert("F".into(), 48);          // C3
    mapping.insert("G".into(), 49);          // C#3
    mapping.insert("H".into(), 50);          // D3
    mapping.insert("J".into(), 51);          // D#3
    mapping.insert("K".into(), 52);          // E3
    mapping.insert("L".into(), 53);          // F3
    mapping.insert("Semicolon".into(), 54);  // F#3
    mapping.insert("Quote".into(), 55);      // G3
    mapping.insert("Backslash".into(), 56);  // G#3

    // Row 1 (D string, tuned to D3=50, +5 from A)
    mapping.insert("Q".into(), 50);              // D3
    mapping.insert("W".into(), 51);              // D#3
    mapping.insert("E".into(), 52);              // E3
    mapping.insert("R".into(), 53);              // F3
    mapping.insert("T".into(), 54);              // F#3
    mapping.insert("Y".into(), 55);              // G3
    mapping.insert("U".into(), 56);              // G#3
    mapping.insert("I".into(), 57);              // A3
    mapping.insert("O".into(), 58);              // A#3
    mapping.insert("P".into(), 59);              // B3
    mapping.insert("OpenBracket".into(), 60);    // C4
    mapping.insert("CloseBracket".into(), 61);   // C#4

    // Row 0 (G string, tuned to G3=55, +5 from D)
    mapping.insert("Backtick".into(), 55); // G3
    mapping.insert("Num1".into(), 56);     // G#3
    mapping.insert("Num2".into(), 57);     // A3
    mapping.insert("Num3".into(), 58);     // A#3
    mapping.insert("Num4".into(), 59);     // B3
    mapping.insert("Num5".into(), 60);     // C4
    mapping.insert("Num6".into(), 61);     // C#4
    mapping.insert("Num7".into(), 62);     // D4
    mapping.insert("Num8".into(), 63);     // D#4
    mapping.insert("Num9".into(), 64);     // E4
    mapping.insert("Num0".into(), 65);     // F4
    mapping.insert("Minus".into(), 66);    // F#4
    mapping.insert("Equals".into(), 67);   // G4

    // NO dedicated modifier keys on bottom row - all are note keys
    // Only arrow keys, Space, Tab as modifiers
    let mut modifier_keys = HashMap::new();
    modifier_keys.insert("ArrowUp".into(), ModifierType::OctaveUp);
    modifier_keys.insert("ArrowDown".into(), ModifierType::OctaveDown);
    modifier_keys.insert("ArrowLeft".into(), ModifierType::PitchBendDown);
    modifier_keys.insert("ArrowRight".into(), ModifierType::PitchBendUp);
    modifier_keys.insert("Space".into(), ModifierType::Sustain);
    modifier_keys.insert("Tab".into(), ModifierType::InversionCycle);

    Preset {
        name: "Guitar".into(),
        description: "Guitar-like layout with rows tuned in 4ths (E-A-D-G).".into(),
        base_octave: 2,
        velocity: 100,
        channel: 0,
        mapping,
        modifier_keys,
    }
}

pub fn drum_rack() -> Preset {
    let mut mapping = HashMap::new();
    // GM drum notes
    mapping.insert("Z".into(), 36); // Kick
    mapping.insert("X".into(), 38); // Snare
    mapping.insert("C".into(), 42); // Closed hat
    mapping.insert("V".into(), 46); // Open hat
    mapping.insert("A".into(), 37); // Side stick
    mapping.insert("S".into(), 40); // Snare rim
    mapping.insert("D".into(), 43); // Low tom
    mapping.insert("F".into(), 45); // Mid tom
    mapping.insert("G".into(), 47); // High tom
    mapping.insert("Q".into(), 49); // Crash 1
    mapping.insert("W".into(), 51); // Ride
    mapping.insert("E".into(), 52); // China
    mapping.insert("R".into(), 54); // Tambourine
    mapping.insert("T".into(), 56); // Cowbell
    mapping.insert("B".into(), 39); // Clap
    mapping.insert("N".into(), 48); // Crash 2

    let mut modifier_keys = HashMap::new();
    modifier_keys.insert("ArrowUp".into(), ModifierType::OctaveUp);
    modifier_keys.insert("ArrowDown".into(), ModifierType::OctaveDown);
    modifier_keys.insert("Space".into(), ModifierType::Sustain);

    Preset {
        name: "Drum Rack".into(),
        description: "GM drum mapping for percussion.".into(),
        base_octave: 0,
        velocity: 100,
        channel: 9, // MIDI channel 10 (0-indexed = 9)
        mapping,
        modifier_keys,
    }
}

pub fn custom() -> Preset {
    Preset {
        name: "Custom".into(),
        description: "Blank template for custom configuration.".into(),
        base_octave: 3,
        velocity: 100,
        channel: 0,
        mapping: HashMap::new(),
        modifier_keys: HashMap::new(),
    }
}

pub fn builtin_presets() -> Vec<Preset> {
    vec![
        chromatic_4row(),
        piano_2row(),
        wicki_hayden(),
        janko(),
        guitar(),
        drum_rack(),
        custom(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::KeyRole;
    use eframe::egui::Key;

    #[test]
    fn test_chromatic_4row_mapping() {
        let preset = chromatic_4row();

        // Test note keys
        match preset.lookup(&Key::Z) {
            KeyRole::Note(note) => assert_eq!(note, 36), // C2
            _ => panic!("Z should be a note key"),
        }

        match preset.lookup(&Key::U) {
            KeyRole::Note(note) => assert_eq!(note, 60), // C4 (middle C)
            _ => panic!("U should be a note key"),
        }

        // Test modifier keys
        match preset.lookup(&Key::Space) {
            KeyRole::Modifier(_) => {},
            _ => panic!("Space should be a modifier key"),
        }

        // Test unmapped key
        match preset.lookup(&Key::Escape) {
            KeyRole::Unmapped => {},
            _ => panic!("Escape should be unmapped"),
        }
    }

    #[test]
    fn test_all_presets_valid() {
        let presets = builtin_presets();
        assert_eq!(presets.len(), 7);

        // Check each preset has a name and valid fields
        for preset in &presets {
            assert!(!preset.name.is_empty());
            assert!(!preset.description.is_empty());
            assert!(preset.channel < 16);
            assert!(preset.velocity > 0 && preset.velocity <= 127);
        }

        // Check specific preset names
        let names: Vec<&str> = presets.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"Chromatic 4-Row"));
        assert!(names.contains(&"Piano 2-Row"));
        assert!(names.contains(&"Wicki-Hayden"));
        assert!(names.contains(&"Janko"));
        assert!(names.contains(&"Guitar"));
        assert!(names.contains(&"Drum Rack"));
        assert!(names.contains(&"Custom"));
    }

    #[test]
    fn test_piano_2row() {
        let preset = piano_2row();
        // Test white key mapping (C major scale)
        match preset.lookup(&Key::A) {
            KeyRole::Note(note) => assert_eq!(note, 48), // C3
            _ => panic!("A should be C3"),
        }
        match preset.lookup(&Key::K) {
            KeyRole::Note(note) => assert_eq!(note, 60), // C4
            _ => panic!("K should be C4"),
        }
        // Test black key
        match preset.lookup(&Key::W) {
            KeyRole::Note(note) => assert_eq!(note, 49), // C#3
            _ => panic!("W should be C#3"),
        }
    }

    #[test]
    fn test_guitar_no_modifier_keys_on_bottom_row() {
        let preset = guitar();
        // Guitar uses M, Comma, Period, Slash as note keys, not modifiers
        match preset.lookup(&Key::M) {
            KeyRole::Note(_) => {},
            _ => panic!("M should be a note key in guitar preset"),
        }
        match preset.lookup(&Key::Comma) {
            KeyRole::Note(_) => {},
            _ => panic!("Comma should be a note key in guitar preset"),
        }
    }
}
