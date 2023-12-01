use crate::resources::background::{
    BLUE_PATTERN, BLUE_PATTERN_HIGHLIGHTED, GREEN_PATTERN, GREEN_PATTERN_HIGHLIGHTED,
    MARBLE_PATTERN, MARBLE_PATTERN_HIGHLIGHTED, RED_PATTERN, RED_PATTERN_HIGHLIGHTED,
};
use crate::ui::widget::common::Background;
use einstein_visuals::palette::Color;

#[derive(Clone, Copy)]
pub enum DialogTheme {
    Blue,
    Green,
    White,
    Red,
}

impl DialogTheme {
    pub fn background(&self, highlighted: bool) -> Background {
        match (self, highlighted) {
            (DialogTheme::Blue, false) => Background::Image(&BLUE_PATTERN, None),
            (DialogTheme::Blue, true) => Background::Image(&BLUE_PATTERN_HIGHLIGHTED, None),
            (DialogTheme::Green, false) => Background::Image(&GREEN_PATTERN, None),
            (DialogTheme::Green, true) => Background::Image(&GREEN_PATTERN_HIGHLIGHTED, None),
            (DialogTheme::White, false) => Background::Image(&MARBLE_PATTERN, None),
            (DialogTheme::White, true) => Background::Image(&MARBLE_PATTERN_HIGHLIGHTED, None),
            (DialogTheme::Red, false) => Background::Image(&RED_PATTERN, None),
            (DialogTheme::Red, true) => Background::Image(&RED_PATTERN_HIGHLIGHTED, None),
        }
    }

    pub fn text_color(&self) -> Color {
        match self {
            DialogTheme::Blue => Color::new(1.0, 1.0, 0.0),
            DialogTheme::Green => Color::new(1.0, 1.0, 0.0),
            DialogTheme::White => Color::new(1.0, 0.0, 0.0),
            DialogTheme::Red => Color::new(1.0, 1.0, 1.0),
        }
    }

    pub fn colors3d(&self) -> (Color, Color) {
        match self {
            DialogTheme::Blue => (Color::new(0.8, 0.92, 1.0), Color::new(0.2, 0.2, 0.3)),
            DialogTheme::Green => (Color::new(0.53, 0.63, 0.55), Color::new(0.2, 0.3, 0.2)),
            DialogTheme::White => (Color::new(1.0, 1.0, 1.0), Color::new(0.2, 0.3, 0.3)),
            DialogTheme::Red => (Color::new(0.8, 0.63, 0.63), Color::new(0.2, 0.2, 0.2)),
        }
    }
}
