/// Standard PDF font metrics for Times-Roman (based on Adobe AFM data)
/// All widths are in units per 1000 em units
pub struct FontMetrics {
    pub char_widths: std::collections::HashMap<char, f32>,
}

impl FontMetrics {
    /// Get Times Roman metrics
    pub fn times_roman() -> Self {
        let mut char_widths = std::collections::HashMap::new();

        // Common characters with exact widths from Times Roman AFM
        char_widths.insert(' ', 250.0);  // Space
        char_widths.insert('a', 444.0);
        char_widths.insert('b', 500.0);
        char_widths.insert('c', 444.0);
        char_widths.insert('d', 500.0);
        char_widths.insert('e', 444.0);
        char_widths.insert('f', 333.0);
        char_widths.insert('g', 500.0);
        char_widths.insert('h', 500.0);
        char_widths.insert('i', 278.0);
        char_widths.insert('j', 278.0);
        char_widths.insert('k', 500.0);
        char_widths.insert('l', 278.0);
        char_widths.insert('m', 778.0);
        char_widths.insert('n', 500.0);
        char_widths.insert('o', 500.0);
        char_widths.insert('p', 500.0);
        char_widths.insert('q', 500.0);
        char_widths.insert('r', 333.0);
        char_widths.insert('s', 389.0);
        char_widths.insert('t', 278.0);
        char_widths.insert('u', 500.0);
        char_widths.insert('v', 500.0);
        char_widths.insert('w', 722.0);
        char_widths.insert('x', 500.0);
        char_widths.insert('y', 500.0);
        char_widths.insert('z', 444.0);
        char_widths.insert('A', 722.0);
        char_widths.insert('B', 667.0);
        char_widths.insert('C', 667.0);
        char_widths.insert('D', 722.0);
        char_widths.insert('E', 611.0);
        char_widths.insert('F', 556.0);
        char_widths.insert('G', 722.0);
        char_widths.insert('H', 722.0);
        char_widths.insert('I', 333.0);
        char_widths.insert('J', 389.0);
        char_widths.insert('K', 722.0);
        char_widths.insert('L', 611.0);
        char_widths.insert('M', 889.0);
        char_widths.insert('N', 722.0);
        char_widths.insert('O', 722.0);
        char_widths.insert('P', 556.0);
        char_widths.insert('Q', 722.0);
        char_widths.insert('R', 667.0);
        char_widths.insert('S', 556.0);
        char_widths.insert('T', 611.0);
        char_widths.insert('U', 722.0);
        char_widths.insert('V', 722.0);
        char_widths.insert('W', 944.0);
        char_widths.insert('X', 722.0);
        char_widths.insert('Y', 722.0);
        char_widths.insert('Z', 611.0);
        char_widths.insert('.', 250.0);
        char_widths.insert(',', 250.0);
        char_widths.insert(':', 278.0);
        char_widths.insert(';', 278.0);
        char_widths.insert('!', 333.0);
        char_widths.insert('?', 444.0);
        char_widths.insert('(', 333.0);
        char_widths.insert(')', 333.0);
        char_widths.insert('-', 333.0);
        char_widths.insert('_', 500.0);
        char_widths.insert('"', 408.0);
        char_widths.insert('\'', 180.0);
        char_widths.insert('0', 500.0);
        char_widths.insert('1', 500.0);
        char_widths.insert('2', 500.0);
        char_widths.insert('3', 500.0);
        char_widths.insert('4', 500.0);
        char_widths.insert('5', 500.0);
        char_widths.insert('6', 500.0);
        char_widths.insert('7', 500.0);
        char_widths.insert('8', 500.0);
        char_widths.insert('9', 500.0);

        Self { char_widths }
    }

    /// Get the width of a string in font units (per 1000 em)
    pub fn string_width(&self, text: &str) -> f32 {
        text.chars()
            .map(|ch| *self.char_widths.get(&ch).unwrap_or(&500.0))
            .sum()
    }

    /// Convert font units to points for a given font size
    pub fn units_to_points(&self, units: f32, font_size: f32) -> f32 {
        units * font_size / 1000.0
    }
}
