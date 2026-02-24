use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use eframe::egui;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum ModifierType {
    AddInterval(i32),  // semitones to add
    OctaveUp,
    OctaveDown,
    PitchBendUp,
    PitchBendDown,
    VelocityUp,
    VelocityDown,
    InversionCycle,
    Sustain,
}

#[derive(Debug)]
pub enum KeyRole {
    Note(u8),
    Modifier(ModifierType),
    Unmapped,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub description: String,
    pub base_octave: i32,
    pub velocity: u8,
    pub channel: u8,
    pub mapping: HashMap<String, u8>,
    pub modifier_keys: HashMap<String, ModifierType>,
}

impl Preset {
    pub fn lookup(&self, key: &egui::Key) -> KeyRole {
        let key_str = key_to_string(key);
        if let Some(&note) = self.mapping.get(&key_str) {
            return KeyRole::Note(note);
        }
        if let Some(modifier) = self.modifier_keys.get(&key_str) {
            return KeyRole::Modifier(modifier.clone());
        }
        KeyRole::Unmapped
    }
}

// Convert egui::Key to string for preset serialization
pub fn key_to_string(key: &egui::Key) -> String {
    format!("{key:?}")
}

pub fn note_to_name(note: u8) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let octave = (note as i32 / 12) - 1;
    format!("{}{}", NAMES[(note % 12) as usize], octave)
}

/// Compute a chord from a base note with intervals and inversion
pub fn compute_chord(base_note: u8, active_intervals: &[i32], inversion: u8, octave_offset: i32) -> Vec<u8> {
    let root = base_note as i32 + octave_offset * 12;
    let mut notes: Vec<i32> = vec![root];
    for &interval in active_intervals {
        notes.push(root + interval);
    }
    // Apply inversion: shift lowest N notes up by 12
    notes.sort();
    for i in 0..(inversion as usize).min(notes.len().saturating_sub(1)) {
        notes[i] += 12;
    }
    notes.sort();
    // Deduplicate and clamp to 0-127
    notes.dedup();
    notes.into_iter()
        .filter(|&n| (0..=127).contains(&n))
        .map(|n| n as u8)
        .collect()
}
