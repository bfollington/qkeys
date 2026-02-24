use std::collections::{HashMap, HashSet};
use eframe::egui;
use crate::mapping::{self, KeyRole, Preset, ModifierType};
use crate::config;

#[derive(Clone, Debug, PartialEq)]
enum RemapChoice {
    Note(u8),
    Modifier(ModifierType),
    Unmapped,
}

pub struct QkeysApp {
    midi: Option<crate::midi::MidiPort>,
    preset: Preset,
    key_states: HashSet<egui::Key>,
    note_tracker: HashMap<egui::Key, Vec<u8>>,
    held_base_notes: HashMap<egui::Key, u8>,
    active_modifiers: HashSet<egui::Key>,
    inversion: u8,
    velocity: u8,
    channel: u8,
    octave_offset: i32,
    pitch_bend_current: f32,
    pitch_bend_target: f32,
    was_focused: bool,
    preset_names: Vec<String>,
    selected_preset_name: String,
    config_dirty: bool,
    // Remap mode state
    remap_mode: bool,
    remap_editing_key: Option<egui::Key>,
    remap_original_preset: Option<Preset>,
    remap_save_dialog: bool,
    remap_choice: RemapChoice,
}

impl QkeysApp {
    pub fn new() -> Self {
        config::ensure_config_dir();
        let cfg = config::load_config();
        let preset = config::load_preset(&cfg.last_preset)
            .unwrap_or_else(crate::presets::chromatic_4row);

        let midi = match crate::midi::MidiPort::new() {
            Ok(port) => {
                eprintln!("MIDI virtual port 'qkeys' created");
                Some(port)
            }
            Err(e) => {
                eprintln!("Failed to create MIDI port: {e}");
                None
            }
        };

        let preset_names = config::list_presets();
        let selected_preset_name = preset.name.clone();

        Self {
            midi,
            velocity: cfg.velocity,
            channel: cfg.midi_channel,
            octave_offset: cfg.octave_offset,
            preset,
            key_states: HashSet::new(),
            note_tracker: HashMap::new(),
            held_base_notes: HashMap::new(),
            active_modifiers: HashSet::new(),
            inversion: 0,
            pitch_bend_current: 0.0,
            pitch_bend_target: 0.0,
            was_focused: true,
            preset_names,
            selected_preset_name,
            config_dirty: false,
            remap_mode: false,
            remap_editing_key: None,
            remap_original_preset: None,
            remap_save_dialog: false,
            remap_choice: RemapChoice::Unmapped,
        }
    }

    fn active_intervals(&self) -> Vec<i32> {
        let mut intervals = Vec::new();
        for key in &self.active_modifiers {
            if let KeyRole::Modifier(mapping::ModifierType::AddInterval(semitones)) = self.preset.lookup(key) {
                intervals.push(semitones);
            }
        }
        intervals
    }

    fn send_note_on(&mut self, key: egui::Key, base_note: u8) {
        let active_intervals = self.active_intervals();
        let notes = mapping::compute_chord(base_note, &active_intervals, self.inversion, self.octave_offset);

        for &note in &notes {
            if let Some(midi) = &mut self.midi {
                midi.note_on(note, self.velocity, self.channel);
            }
        }

        self.note_tracker.insert(key, notes);
        self.held_base_notes.insert(key, base_note);
    }

    fn send_note_off_for_key(&mut self, key: &egui::Key) {
        if let Some(notes) = self.note_tracker.remove(key) {
            for note in notes {
                if let Some(midi) = &mut self.midi {
                    midi.note_off(note, self.channel);
                }
            }
        }
        self.held_base_notes.remove(key);
    }

    fn recompute_held_notes(&mut self) {
        let active_intervals = self.active_intervals();
        let keys_to_update: Vec<egui::Key> = self.held_base_notes.keys().copied().collect();

        for key in keys_to_update {
            if let Some(&base_note) = self.held_base_notes.get(&key) {
                let new_notes = mapping::compute_chord(base_note, &active_intervals, self.inversion, self.octave_offset);
                let old_notes = self.note_tracker.get(&key).cloned().unwrap_or_default();

                // Find notes to turn off (in old but not in new)
                for &note in &old_notes {
                    if !new_notes.contains(&note)
                        && let Some(midi) = &mut self.midi {
                            midi.note_off(note, self.channel);
                        }
                }

                // Find notes to turn on (in new but not in old)
                for &note in &new_notes {
                    if !old_notes.contains(&note)
                        && let Some(midi) = &mut self.midi {
                            midi.note_on(note, self.velocity, self.channel);
                        }
                }

                self.note_tracker.insert(key, new_notes);
            }
        }
    }

    fn all_notes_off(&mut self) {
        for (_key, notes) in self.note_tracker.drain() {
            for note in notes {
                if let Some(midi) = &mut self.midi {
                    midi.note_off(note, self.channel);
                }
            }
        }
        self.key_states.clear();
        self.held_base_notes.clear();
        self.active_modifiers.clear();
        self.pitch_bend_current = 0.0;
        if let Some(midi) = &mut self.midi {
            midi.all_notes_off(self.channel);
            midi.send_pitch_bend(0x2000, self.channel);
        }
    }
}

impl eframe::App for QkeysApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Focus loss detection
        let focused = ctx.input(|i| i.focused);
        if self.was_focused && !focused {
            self.all_notes_off();
        }
        self.was_focused = focused;

        // Process key events
        let events = ctx.input(|i| i.events.clone());
        for event in &events {
            if let egui::Event::Key { key, physical_key, pressed, repeat, .. } = event {
                if *repeat { continue; }
                let actual_key = physical_key.unwrap_or(*key);

                if *pressed {
                    if self.key_states.contains(&actual_key) { continue; }
                    self.key_states.insert(actual_key);

                    match self.preset.lookup(&actual_key) {
                        KeyRole::Note(base_note) => {
                            self.send_note_on(actual_key, base_note);
                        }
                        KeyRole::Modifier(mod_type) => {
                            use mapping::ModifierType;
                            match mod_type {
                                ModifierType::OctaveUp => {
                                    self.octave_offset = (self.octave_offset + 1).min(4);
                                    self.recompute_held_notes();
                                }
                                ModifierType::OctaveDown => {
                                    self.octave_offset = (self.octave_offset - 1).max(-4);
                                    self.recompute_held_notes();
                                }
                                ModifierType::VelocityUp => {
                                    self.velocity = self.velocity.saturating_add(10).min(127);
                                }
                                ModifierType::VelocityDown => {
                                    self.velocity = self.velocity.saturating_sub(10).max(1);
                                }
                                ModifierType::InversionCycle => {
                                    self.inversion = (self.inversion + 1) % 4;
                                    self.recompute_held_notes();
                                }
                                ModifierType::Sustain => {
                                    self.active_modifiers.insert(actual_key);
                                    if let Some(midi) = &mut self.midi {
                                        midi.send_cc(64, 127, self.channel);
                                    }
                                }
                                ModifierType::AddInterval(_) => {
                                    self.active_modifiers.insert(actual_key);
                                    self.recompute_held_notes();
                                }
                                ModifierType::PitchBendUp => {
                                    self.active_modifiers.insert(actual_key);
                                    self.pitch_bend_target = 1.0;
                                }
                                ModifierType::PitchBendDown => {
                                    self.active_modifiers.insert(actual_key);
                                    self.pitch_bend_target = -1.0;
                                }
                            }
                        }
                        KeyRole::Unmapped => {}
                    }
                } else {
                    if !self.key_states.contains(&actual_key) { continue; }
                    self.key_states.remove(&actual_key);

                    match self.preset.lookup(&actual_key) {
                        KeyRole::Note(_) => {
                            self.send_note_off_for_key(&actual_key);
                        }
                        KeyRole::Modifier(mod_type) => {
                            use mapping::ModifierType;
                            self.active_modifiers.remove(&actual_key);
                            match mod_type {
                                ModifierType::Sustain => {
                                    if let Some(midi) = &mut self.midi {
                                        midi.send_cc(64, 0, self.channel);
                                    }
                                }
                                ModifierType::AddInterval(_) => {
                                    self.recompute_held_notes();
                                }
                                ModifierType::PitchBendUp | ModifierType::PitchBendDown => {
                                    self.pitch_bend_target = 0.0;
                                }
                                _ => {
                                    // OctaveUp/Down, VelocityUp/Down, InversionCycle
                                    // Nothing special on release
                                }
                            }
                        }
                        KeyRole::Unmapped => {}
                    }
                }
            }
        }

        // Pitch bend ramping
        if (self.pitch_bend_current - self.pitch_bend_target).abs() > 0.001 {
            self.pitch_bend_current += (self.pitch_bend_target - self.pitch_bend_current) * 0.15;
            // Convert to 14-bit MIDI value: -1.0→0x0000, 0.0→0x2000, 1.0→0x3FFF
            let midi_value = ((self.pitch_bend_current + 1.0) * 0.5 * 16383.0) as u16;
            if let Some(midi) = &mut self.midi {
                midi.send_pitch_bend(midi_value.min(0x3FFF), self.channel);
            }
            ctx.request_repaint(); // Keep animating
        }

        // Three-panel UI layout
        let (preset_changed, remap_clicked) = egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            crate::ui::render_toolbar(
                ui,
                &mut self.selected_preset_name,
                &self.preset_names,
                self.channel,
                self.velocity,
                self.octave_offset,
                self.midi.is_some(),
                self.remap_mode,
            )
        }).inner;

        // Handle remap mode toggle
        if remap_clicked {
            if self.remap_mode {
                // Exiting remap mode - show save dialog
                self.remap_save_dialog = true;
            } else {
                // Entering remap mode - save original preset
                self.remap_mode = true;
                self.remap_original_preset = Some(self.preset.clone());
            }
        }

        // Handle preset change
        if preset_changed {
            self.all_notes_off();
            if let Some(new_preset) = config::load_preset(&self.selected_preset_name) {
                self.preset = new_preset;
                self.config_dirty = true;
            }
        }

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            crate::ui::render_modifier_status(
                ui,
                &self.preset,
                &self.active_modifiers,
                self.inversion,
                self.pitch_bend_current,
            );
        });

        let clicked_key = egui::CentralPanel::default().show(ctx, |ui| {
            crate::ui::render_keyboard_grid(
                ui,
                &self.preset,
                &self.key_states,
                self.octave_offset,
                self.remap_mode,
            )
        }).inner;

        // Handle key click in remap mode
        if let Some(key) = clicked_key {
            self.remap_editing_key = Some(key);
            // Initialize remap_choice based on current key role
            self.remap_choice = match self.preset.lookup(&key) {
                KeyRole::Note(note) => RemapChoice::Note(note),
                KeyRole::Modifier(mod_type) => RemapChoice::Modifier(mod_type),
                KeyRole::Unmapped => RemapChoice::Unmapped,
            };
        }

        // Show remap popup window
        if let Some(editing_key) = self.remap_editing_key {
            let mut close_popup = false;
            egui::Window::new("Edit Key Mapping")
                .fixed_pos(ctx.viewport_rect().center())
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(format!("Editing key: {:?}", editing_key));
                    ui.separator();

                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.remap_choice, RemapChoice::Unmapped, "Unmapped");
                    });

                    // Note option
                    let mut is_note = matches!(self.remap_choice, RemapChoice::Note(_));
                    if ui.radio(is_note, "Note").clicked() {
                        self.remap_choice = RemapChoice::Note(60);
                        is_note = true;
                    }
                    if is_note
                        && let RemapChoice::Note(ref mut note) = self.remap_choice {
                            ui.horizontal(|ui| {
                                ui.label("MIDI Note:");
                                ui.add(egui::Slider::new(note, 0..=127));
                            });
                        }

                    // Modifier option
                    let mut is_modifier = matches!(self.remap_choice, RemapChoice::Modifier(_));
                    if ui.radio(is_modifier, "Modifier").clicked() {
                        self.remap_choice = RemapChoice::Modifier(ModifierType::OctaveUp);
                        is_modifier = true;
                    }
                    if is_modifier
                        && let RemapChoice::Modifier(ref mut mod_type) = self.remap_choice {
                            ui.horizontal(|ui| {
                                ui.label("Type:");
                                egui::ComboBox::from_id_salt("modifier_type")
                                    .selected_text(format!("{:?}", mod_type))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(mod_type, ModifierType::OctaveUp, "OctaveUp");
                                        ui.selectable_value(mod_type, ModifierType::OctaveDown, "OctaveDown");
                                        ui.selectable_value(mod_type, ModifierType::VelocityUp, "VelocityUp");
                                        ui.selectable_value(mod_type, ModifierType::VelocityDown, "VelocityDown");
                                        ui.selectable_value(mod_type, ModifierType::InversionCycle, "InversionCycle");
                                        ui.selectable_value(mod_type, ModifierType::Sustain, "Sustain");
                                        ui.selectable_value(mod_type, ModifierType::PitchBendUp, "PitchBendUp");
                                        ui.selectable_value(mod_type, ModifierType::PitchBendDown, "PitchBendDown");
                                        ui.selectable_value(mod_type, ModifierType::AddInterval(4), "AddInterval(4) - M3");
                                        ui.selectable_value(mod_type, ModifierType::AddInterval(3), "AddInterval(3) - m3");
                                        ui.selectable_value(mod_type, ModifierType::AddInterval(7), "AddInterval(7) - 5th");
                                        ui.selectable_value(mod_type, ModifierType::AddInterval(10), "AddInterval(10) - m7");
                                        ui.selectable_value(mod_type, ModifierType::AddInterval(11), "AddInterval(11) - M7");
                                        ui.selectable_value(mod_type, ModifierType::AddInterval(12), "AddInterval(12) - Octave");
                                    });
                            });
                        }

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Apply").clicked() {
                            // Apply the mapping change
                            let key_str = mapping::key_to_string(&editing_key);
                            match &self.remap_choice {
                                RemapChoice::Note(note) => {
                                    self.preset.mapping.insert(key_str.clone(), *note);
                                    self.preset.modifier_keys.remove(&key_str);
                                }
                                RemapChoice::Modifier(mod_type) => {
                                    self.preset.modifier_keys.insert(key_str.clone(), mod_type.clone());
                                    self.preset.mapping.remove(&key_str);
                                }
                                RemapChoice::Unmapped => {
                                    self.preset.mapping.remove(&key_str);
                                    self.preset.modifier_keys.remove(&key_str);
                                }
                            }
                            close_popup = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close_popup = true;
                        }
                    });
                });

            if close_popup {
                self.remap_editing_key = None;
            }
        }

        // Show save dialog when exiting remap mode
        if self.remap_save_dialog {
            let mut close_dialog = false;
            let mut save_as_name = String::new();
            let mut show_save_as_input = false;

            egui::Window::new("Save Preset Changes")
                .fixed_pos(ctx.viewport_rect().center())
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Save changes to preset?");
                    ui.separator();

                    if ui.button("Overwrite Current Preset").clicked() {
                        if let Err(e) = config::save_preset(&self.preset) {
                            eprintln!("Failed to save preset: {e}");
                        }
                        self.remap_mode = false;
                        self.remap_original_preset = None;
                        close_dialog = true;
                    }

                    if ui.button("Save As...").clicked() {
                        show_save_as_input = true;
                    }

                    if show_save_as_input {
                        ui.horizontal(|ui| {
                            ui.label("Preset name:");
                            ui.text_edit_singleline(&mut save_as_name);
                        });
                        if ui.button("Save").clicked() && !save_as_name.is_empty() {
                            let mut new_preset = self.preset.clone();
                            new_preset.name = save_as_name.clone();
                            if let Err(e) = config::save_preset(&new_preset) {
                                eprintln!("Failed to save preset: {e}");
                            } else {
                                self.preset = new_preset;
                                self.selected_preset_name = save_as_name.clone();
                                self.preset_names = config::list_presets();
                                self.config_dirty = true;
                            }
                            self.remap_mode = false;
                            self.remap_original_preset = None;
                            close_dialog = true;
                        }
                    }

                    ui.separator();
                    if ui.button("Discard Changes").clicked() {
                        if let Some(original) = &self.remap_original_preset {
                            self.preset = original.clone();
                        }
                        self.remap_mode = false;
                        self.remap_original_preset = None;
                        close_dialog = true;
                    }
                });

            if close_dialog {
                self.remap_save_dialog = false;
            }
        }

        // Save config if dirty
        if self.config_dirty {
            let cfg = config::GlobalConfig {
                last_preset: self.preset.name.clone(),
                midi_channel: self.channel,
                velocity: self.velocity,
                octave_offset: self.octave_offset,
                always_on_top: false,
                pitch_bend_range: 2,
                pitch_bend_ramp_ms: 50,
            };
            if let Err(e) = cfg.save() {
                eprintln!("Failed to save config: {e}");
            }
            self.config_dirty = false;
        }
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        // Save config on app close
        let cfg = config::GlobalConfig {
            last_preset: self.preset.name.clone(),
            midi_channel: self.channel,
            velocity: self.velocity,
            octave_offset: self.octave_offset,
            always_on_top: false,
            pitch_bend_range: 2,
            pitch_bend_ramp_ms: 50,
        };
        if let Err(e) = cfg.save() {
            eprintln!("Failed to save config on exit: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chord_computation() {
        let _app = QkeysApp {
            midi: None,
            preset: crate::presets::chromatic_4row(),
            key_states: HashSet::new(),
            note_tracker: HashMap::new(),
            held_base_notes: HashMap::new(),
            active_modifiers: HashSet::new(),
            inversion: 0,
            velocity: 100,
            channel: 0,
            octave_offset: 0,
            pitch_bend_current: 0.0,
            pitch_bend_target: 0.0,
            was_focused: true,
            preset_names: vec!["Chromatic 4-Row".to_string()],
            selected_preset_name: "Chromatic 4-Row".to_string(),
            config_dirty: false,
            remap_mode: false,
            remap_editing_key: None,
            remap_original_preset: None,
            remap_save_dialog: false,
            remap_choice: RemapChoice::Unmapped,
        };

        // Test single note (no intervals)
        let notes = mapping::compute_chord(60, &[], 0, 0);
        assert_eq!(notes, vec![60]);

        // Test major triad (base + maj3 + 5th)
        let notes = mapping::compute_chord(60, &[4, 7], 0, 0);
        assert_eq!(notes, vec![60, 64, 67]); // C E G

        // Test first inversion (lowest note up by octave)
        let notes = mapping::compute_chord(60, &[4, 7], 1, 0);
        assert_eq!(notes, vec![64, 67, 72]); // E G C

        // Test octave offset
        let notes = mapping::compute_chord(60, &[4, 7], 0, 1);
        assert_eq!(notes, vec![72, 76, 79]); // C5 E5 G5
    }
}
