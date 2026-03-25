/// Standard PDF font metrics for Times-Roman (based on Adobe AFM data)
/// All widths are in units per 1000 em units
pub struct FontMetrics {
    pub char_widths: std::collections::HashMap<char, f32>,
}

impl FontMetrics {
    /// Get Helvetica metrics
    pub fn helvetica() -> Self {
        let mut char_widths = std::collections::HashMap::new();

        // Common characters with exact widths from Helvetica AFM
        char_widths.insert(' ', 278.0);  // Space
        char_widths.insert('a', 556.0);
        char_widths.insert('b', 556.0);
        char_widths.insert('c', 500.0);
        char_widths.insert('d', 556.0);
        char_widths.insert('e', 556.0);
        char_widths.insert('f', 278.0);
        char_widths.insert('g', 556.0);
        char_widths.insert('h', 556.0);
        char_widths.insert('i', 222.0);
        char_widths.insert('j', 222.0);
        char_widths.insert('k', 500.0);
        char_widths.insert('l', 222.0);
        char_widths.insert('m', 833.0);
        char_widths.insert('n', 556.0);
        char_widths.insert('o', 556.0);
        char_widths.insert('p', 556.0);
        char_widths.insert('q', 556.0);
        char_widths.insert('r', 333.0);
        char_widths.insert('s', 500.0);
        char_widths.insert('t', 278.0);
        char_widths.insert('u', 556.0);
        char_widths.insert('v', 500.0);
        char_widths.insert('w', 722.0);
        char_widths.insert('x', 500.0);
        char_widths.insert('y', 500.0);
        char_widths.insert('z', 500.0);
        char_widths.insert('A', 667.0);
        char_widths.insert('B', 667.0);
        char_widths.insert('C', 722.0);
        char_widths.insert('D', 722.0);
        char_widths.insert('E', 667.0);
        char_widths.insert('F', 611.0);
        char_widths.insert('G', 778.0);
        char_widths.insert('H', 722.0);
        char_widths.insert('I', 278.0);
        char_widths.insert('J', 500.0);
        char_widths.insert('K', 667.0);
        char_widths.insert('L', 556.0);
        char_widths.insert('M', 833.0);
        char_widths.insert('N', 722.0);
        char_widths.insert('O', 778.0);
        char_widths.insert('P', 667.0);
        char_widths.insert('Q', 778.0);
        char_widths.insert('R', 722.0);
        char_widths.insert('S', 667.0);
        char_widths.insert('T', 611.0);
        char_widths.insert('U', 722.0);
        char_widths.insert('V', 667.0);
        char_widths.insert('W', 944.0);
        char_widths.insert('X', 667.0);
        char_widths.insert('Y', 667.0);
        char_widths.insert('Z', 611.0);
        char_widths.insert('.', 278.0);
        char_widths.insert(',', 278.0);
        char_widths.insert(':', 278.0);
        char_widths.insert(';', 278.0);
        char_widths.insert('!', 278.0);
        char_widths.insert('?', 556.0);
        char_widths.insert('(', 333.0);
        char_widths.insert(')', 333.0);
        char_widths.insert('-', 333.0);
        char_widths.insert('_', 556.0);
        char_widths.insert('"', 355.0);
        char_widths.insert('\'', 191.0);
        char_widths.insert('0', 556.0);
        char_widths.insert('1', 556.0);
        char_widths.insert('2', 556.0);
        char_widths.insert('3', 556.0);
        char_widths.insert('4', 556.0);
        char_widths.insert('5', 556.0);
        char_widths.insert('6', 556.0);
        char_widths.insert('7', 556.0);
        char_widths.insert('8', 556.0);
        char_widths.insert('9', 556.0);
        char_widths.insert('/', 278.0);
        char_widths.insert('<', 584.0);
        char_widths.insert('>', 584.0);
        char_widths.insert('[', 278.0);
        char_widths.insert(']', 278.0);
        char_widths.insert('{', 334.0);
        char_widths.insert('}', 334.0);
        char_widths.insert('|', 260.0);
        char_widths.insert('~', 584.0);
        char_widths.insert('`', 222.0);
        char_widths.insert('+', 584.0);
        char_widths.insert('=', 584.0);
        char_widths.insert('*', 389.0);
        char_widths.insert('&', 667.0);
        char_widths.insert('%', 889.0);
        char_widths.insert('$', 556.0);
        char_widths.insert('#', 556.0);
        char_widths.insert('@', 1015.0);
        char_widths.insert('^', 469.0);
        char_widths.insert('\\', 278.0);

        Self { char_widths }
    }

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
