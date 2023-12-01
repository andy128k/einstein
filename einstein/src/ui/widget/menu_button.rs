use crate::resources::manager::ResourceManager;
use crate::ui::brick::*;
use crate::ui::common::Size;
use crate::ui::widget::button::*;
use crate::ui::widget::common::*;
use einstein_visuals::palette::Color;
use sdl2::keyboard::Keycode;

pub struct MenuButton {
    size: Size,
    text: String,
}

impl ButtonRenderer for MenuButton {
    fn draw(&self, _resource_manager: &dyn ResourceManager, highlighted: bool) -> Brick {
        let color = if highlighted {
            Color::new(0.6, 1.0, 1.0)
        } else {
            Color::new(0.1, 1.0, 1.0)
        };
        Brick::new(self.size.width, self.size.height).text(
            Text::new(&self.text)
                .font_size(FontSize(20))
                .color(color)
                .shadow(),
        )
    }
}

pub fn new_menu_button<A>(
    size: Size,
    text: &str,
    keys: &[Keycode],
    action: A,
) -> Button<MenuButton, A> {
    Button::<MenuButton, A>::new(
        size,
        keys,
        action,
        MenuButton {
            size,
            text: text.to_string(),
        },
    )
}
