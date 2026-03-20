/// Font family selection
#[derive(Debug, Clone, Copy)]
pub enum FontFamily {
    Serif,
    SansSerif,
    Monospace,
}

/// Color representation (RGB)
#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0 };
    pub const WHITE: Color = Color {
        r: 255,
        g: 255,
        b: 255,
    };
    pub const GRAY: Color = Color {
        r: 128,
        g: 128,
        b: 128,
    };
}

/// Default styling theme
#[derive(Debug, Clone)]
pub struct Theme {
    pub default_font: FontFamily,
    pub default_font_size: f32,
    pub heading_color: Color,
    pub text_color: Color,
    pub code_background: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            default_font: FontFamily::Serif,
            default_font_size: 12.0,
            heading_color: Color::BLACK,
            text_color: Color::BLACK,
            code_background: Color::GRAY,
        }
    }
}
