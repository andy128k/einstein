use crate::resources::manager::ResourceManager;
use crate::ui::brick::*;
use crate::ui::common::{HorizontalAlign, Size, VerticalAlign};
use crate::ui::widget::common::*;
use crate::ui::widget::widget::*;
use einstein_visuals::palette::Color;
use never::Never;

pub struct Label {
    size: Size,
    text: String,
    font_size: FontSize,
    color: Color,
    horizontal_align: HorizontalAlign,
    vertical_align: VerticalAlign,
}

impl Label {
    pub fn new(size: Size, text: &str, color: Color, horizontal_align: HorizontalAlign) -> Self {
        Self {
            size,
            text: text.to_string(),
            font_size: FontSize::TEXT,
            color,
            horizontal_align,
            vertical_align: VerticalAlign::Middle,
        }
    }

    pub fn title(size: Size, text: &str) -> Self {
        Self {
            size,
            text: text.to_string(),
            font_size: FontSize::TITLE,
            color: Color::new(1.0, 1.0, 0.0),
            horizontal_align: HorizontalAlign::Center,
            vertical_align: VerticalAlign::Middle,
        }
    }
}

impl Widget<Never> for Label {
    fn get_size(&self) -> Size {
        self.size
    }

    fn draw(&self, _resource_manager: &dyn ResourceManager) -> Brick {
        Brick::new(self.get_size().width, self.get_size().height).text(
            Text::new(&self.text)
                .font_size(self.font_size)
                .color(self.color)
                .shadow()
                .halign(self.horizontal_align)
                .valign(self.vertical_align),
        )
    }
}
