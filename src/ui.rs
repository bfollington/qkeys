use eframe::egui;
use crate::mapping::{self, Preset, KeyRole, ModifierType};
use std::collections::HashSet;

const KEYBOARD_ROWS: &[&[egui::Key]] = &[
    // Row 0 (number row)
    &[
        egui::Key::Backtick, egui::Key::Num1, egui::Key::Num2, egui::Key::Num3,
        egui::Key::Num4, egui::Key::Num5, egui::Key::Num6, egui::Key::Num7,
        egui::Key::Num8, egui::Key::Num9, egui::Key::Num0, egui::Key::Minus, egui::Key::Equals,
    ],
    // Row 1 (top alpha)
    &[
        egui::Key::Q, egui::Key::W, egui::Key::E, egui::Key::R, egui::Key::T,
        egui::Key::Y, egui::Key::U, egui::Key::I, egui::Key::O, egui::Key::P,
        egui::Key::OpenBracket, egui::Key::CloseBracket,
    ],
    // Row 2 (home row)
    &[
        egui::Key::A, egui::Key::S, egui::Key::D, egui::Key::F, egui::Key::G,
        egui::Key::H, egui::Key::J, egui::Key::K, egui::Key::L, egui::Key::Semicolon,
        egui::Key::Quote, egui::Key::Backslash,
    ],
    // Row 3 (bottom row)
    &[
        egui::Key::Z, egui::Key::X, egui::Key::C, egui::Key::V, egui::Key::B,
        egui::Key::N, egui::Key::M, egui::Key::Comma, egui::Key::Period, egui::Key::Slash,
    ],
];

// Stagger offsets in key-widths for each row
const ROW_OFFSETS: &[f32] = &[0.0, 0.4, 0.7, 1.1];

pub fn render_toolbar(
    ui: &mut egui::Ui,
    preset_name: &mut String,
    preset_names: &[String],
    channel: u8,
    velocity: u8,
    octave_offset: i32,
    midi_active: bool,
    remap_mode: bool,
) -> (bool, bool) {
    let mut changed = false;
    let mut remap_clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;

        ui.label("Preset:");
        egui::ComboBox::from_id_salt("preset")
            .selected_text(preset_name.as_str())
            .show_ui(ui, |ui| {
                for name in preset_names {
                    if ui.selectable_value(preset_name, name.clone(), name).clicked() {
                        changed = true;
                    }
                }
            });
        ui.separator();
        ui.label(format!("Ch: {}", channel + 1));
        ui.label(format!("Vel: {}", velocity));
        ui.label(format!("Oct: {:+}", octave_offset));

        ui.separator();

        // MIDI status indicator
        let color = if midi_active {
            egui::Color32::from_rgb(50, 200, 50)
        } else {
            egui::Color32::from_rgb(200, 50, 50)
        };
        let center = ui.cursor().left_top() + egui::vec2(8.0, 8.0);
        ui.painter().circle_filled(center, 6.0, color);
        ui.add_space(16.0);

        // Remap mode button
        let remap_text = if remap_mode { "Exit Remap" } else { "Remap" };
        if ui.button(remap_text).clicked() {
            remap_clicked = true;
        }

        // Placeholder for always-on-top pin
        if ui.button("Pin").clicked() {
            // Placeholder - will be implemented later
        }
    });
    (changed, remap_clicked)
}

pub fn render_keyboard_grid(
    ui: &mut egui::Ui,
    preset: &Preset,
    key_states: &HashSet<egui::Key>,
    octave_offset: i32,
    remap_mode: bool,
) -> Option<egui::Key> {
    let key_size = 40.0;
    let gap = 4.0;
    let step = key_size + gap;
    let start_pos = ui.min_rect().left_top() + egui::vec2(10.0, 10.0);

    let pointer_pos = ui.input(|i| i.pointer.latest_pos());
    let clicked = ui.input(|i| i.pointer.primary_clicked());
    let mut clicked_key = None;

    for (row_idx, row) in KEYBOARD_ROWS.iter().enumerate() {
        let y = start_pos.y + row_idx as f32 * step;
        let x_offset = start_pos.x + ROW_OFFSETS[row_idx] * step;

        for (col_idx, key) in row.iter().enumerate() {
            let x = x_offset + col_idx as f32 * step;
            let rect = egui::Rect::from_min_size(
                egui::pos2(x, y),
                egui::vec2(key_size, key_size),
            );

            let key_role = preset.lookup(key);
            let is_pressed = key_states.contains(key);

            // Check for click in remap mode
            if remap_mode && clicked
                && let Some(pos) = pointer_pos
                    && rect.contains(pos) {
                        clicked_key = Some(*key);
                    }

            // Choose background color
            let bg_color = if is_pressed {
                egui::Color32::from_rgb(100, 200, 100)
            } else {
                match key_role {
                    KeyRole::Note(_) => egui::Color32::from_rgb(60, 60, 80),
                    KeyRole::Modifier(_) => egui::Color32::from_rgb(80, 60, 60),
                    KeyRole::Unmapped => egui::Color32::from_rgb(40, 40, 40),
                }
            };

            // Draw rounded rectangle
            ui.painter().rect_filled(rect, 4.0, bg_color);

            // Draw label
            let label_text = match key_role {
                KeyRole::Note(note) => {
                    let adjusted_note = (note as i32 + octave_offset * 12).clamp(0, 127) as u8;
                    mapping::note_to_name(adjusted_note)
                }
                KeyRole::Modifier(ref mod_type) => modifier_label(mod_type).to_string(),
                KeyRole::Unmapped => key_display_char(key).to_string(),
            };

            let text_color = if is_pressed {
                egui::Color32::BLACK
            } else {
                match key_role {
                    KeyRole::Unmapped => egui::Color32::from_rgb(100, 100, 100),
                    _ => egui::Color32::from_rgb(200, 200, 200),
                }
            };

            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label_text,
                egui::FontId::proportional(11.0),
                text_color,
            );
        }
    }

    // Allocate space for the keyboard grid
    let total_height = KEYBOARD_ROWS.len() as f32 * step + 20.0;
    ui.allocate_space(egui::vec2(ui.available_width(), total_height));

    clicked_key
}

pub fn render_modifier_status(
    ui: &mut egui::Ui,
    preset: &Preset,
    active_modifiers: &HashSet<egui::Key>,
    inversion: u8,
    pitch_bend: f32,
) {
    ui.horizontal(|ui| {
        // Active interval modifiers as chips
        let mut intervals = Vec::new();
        for key in active_modifiers {
            if let KeyRole::Modifier(ModifierType::AddInterval(semitones)) = preset.lookup(key) {
                intervals.push(semitones);
            }
        }

        if !intervals.is_empty() {
            ui.label("Intervals:");
            for interval in intervals {
                ui.label(format!("+{}", interval));
            }
            ui.separator();
        }

        // Inversion
        let inv_label = match inversion {
            0 => "Root",
            1 => "1st",
            2 => "2nd",
            3 => "3rd",
            _ => "?",
        };
        ui.label(format!("Inv: {}", inv_label));

        // Sustain
        let sustain_active = active_modifiers.iter().any(|key| {
            matches!(preset.lookup(key), KeyRole::Modifier(ModifierType::Sustain))
        });
        if sustain_active {
            ui.separator();
            ui.colored_label(egui::Color32::from_rgb(100, 200, 100), "Sustain");
        }

        ui.separator();

        // Pitch bend bar
        ui.label("Bend:");
        let bar_width = 100.0;
        let bar_height = 10.0;
        let bar_rect = egui::Rect::from_min_size(
            ui.cursor().left_top(),
            egui::vec2(bar_width, bar_height),
        );

        // Draw bar background
        ui.painter().rect_filled(
            bar_rect,
            2.0,
            egui::Color32::from_rgb(50, 50, 50),
        );

        // Draw center line
        let center_x = bar_rect.left() + bar_width / 2.0;
        ui.painter().vline(
            center_x,
            bar_rect.y_range(),
            egui::Stroke::new(1.0, egui::Color32::from_rgb(100, 100, 100)),
        );

        // Draw marker
        let marker_x = bar_rect.left() + (pitch_bend + 1.0) / 2.0 * bar_width;
        ui.painter().circle_filled(
            egui::pos2(marker_x, bar_rect.center().y),
            5.0,
            egui::Color32::from_rgb(200, 200, 100),
        );

        ui.allocate_space(egui::vec2(bar_width, bar_height));
    });
}

fn modifier_label(mod_type: &ModifierType) -> &'static str {
    match mod_type {
        ModifierType::AddInterval(7) => "5th",
        ModifierType::AddInterval(4) => "M3",
        ModifierType::AddInterval(3) => "m3",
        ModifierType::AddInterval(10) => "m7",
        ModifierType::AddInterval(11) => "M7",
        ModifierType::AddInterval(14) => "9th",
        ModifierType::AddInterval(17) => "11th",
        ModifierType::AddInterval(21) => "13th",
        ModifierType::AddInterval(12) => "Oct",
        ModifierType::AddInterval(_) => "+?",
        ModifierType::OctaveUp => "Oct+",
        ModifierType::OctaveDown => "Oct-",
        ModifierType::PitchBendUp => "Bnd+",
        ModifierType::PitchBendDown => "Bnd-",
        ModifierType::VelocityUp => "Vel+",
        ModifierType::VelocityDown => "Vel-",
        ModifierType::InversionCycle => "Inv",
        ModifierType::Sustain => "Sus",
    }
}

fn key_display_char(key: &egui::Key) -> &'static str {
    match key {
        egui::Key::A => "A", egui::Key::B => "B", egui::Key::C => "C",
        egui::Key::D => "D", egui::Key::E => "E", egui::Key::F => "F",
        egui::Key::G => "G", egui::Key::H => "H", egui::Key::I => "I",
        egui::Key::J => "J", egui::Key::K => "K", egui::Key::L => "L",
        egui::Key::M => "M", egui::Key::N => "N", egui::Key::O => "O",
        egui::Key::P => "P", egui::Key::Q => "Q", egui::Key::R => "R",
        egui::Key::S => "S", egui::Key::T => "T", egui::Key::U => "U",
        egui::Key::V => "V", egui::Key::W => "W", egui::Key::X => "X",
        egui::Key::Y => "Y", egui::Key::Z => "Z",
        egui::Key::Num0 => "0", egui::Key::Num1 => "1", egui::Key::Num2 => "2",
        egui::Key::Num3 => "3", egui::Key::Num4 => "4", egui::Key::Num5 => "5",
        egui::Key::Num6 => "6", egui::Key::Num7 => "7", egui::Key::Num8 => "8",
        egui::Key::Num9 => "9",
        egui::Key::Backtick => "`", egui::Key::Minus => "-", egui::Key::Equals => "=",
        egui::Key::OpenBracket => "[", egui::Key::CloseBracket => "]",
        egui::Key::Backslash => "\\",
        egui::Key::Semicolon => ";", egui::Key::Quote => "'",
        egui::Key::Comma => ",", egui::Key::Period => ".", egui::Key::Slash => "/",
        egui::Key::Space => "Spc", egui::Key::Tab => "Tab",
        _ => "?",
    }
}
