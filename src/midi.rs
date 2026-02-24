use midir::{MidiOutput, MidiOutputConnection, os::unix::VirtualOutput};

pub struct MidiPort {
    conn: MidiOutputConnection,
}

impl MidiPort {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let midi_out = MidiOutput::new("qkeys")?;
        let conn = midi_out.create_virtual("qkeys")?;
        Ok(Self { conn })
    }

    pub fn note_on(&mut self, note: u8, velocity: u8, channel: u8) {
        let _ = self.conn.send(&[0x90 | (channel & 0x0F), note, velocity]);
    }

    pub fn note_off(&mut self, note: u8, channel: u8) {
        let _ = self.conn.send(&[0x80 | (channel & 0x0F), note, 0]);
    }

    pub fn all_notes_off(&mut self, channel: u8) {
        // CC123 = All Notes Off
        let _ = self.conn.send(&[0xB0 | (channel & 0x0F), 123, 0]);
    }

    pub fn send_cc(&mut self, controller: u8, value: u8, channel: u8) {
        let _ = self.conn.send(&[0xB0 | (channel & 0x0F), controller, value]);
    }

    pub fn send_pitch_bend(&mut self, value: u16, channel: u8) {
        // value is 14-bit, 0x2000 = center
        let lsb = (value & 0x7F) as u8;
        let msb = ((value >> 7) & 0x7F) as u8;
        let _ = self.conn.send(&[0xE0 | (channel & 0x0F), lsb, msb]);
    }
}
