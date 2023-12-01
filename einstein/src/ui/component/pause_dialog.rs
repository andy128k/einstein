use crate::resources::messages::Messages;
use crate::ui::common::{HorizontalAlign, Size};
use crate::ui::component::dialog::*;
use crate::ui::widget::any_key::*;
use crate::ui::widget::container::Container;
use crate::ui::widget::label::*;
use crate::ui::widget::widget::*;
use einstein_visuals::palette::Color;

pub fn new_pause_dialog(messages: &Messages) -> Container<()> {
    let size = Size::new(240, 50);

    let container = dialog_container(size, DialogTheme::Green)
        .add(
            0,
            0,
            Label::new(
                size,
                messages.paused,
                Color::new(1.0, 1.0, 0.0),
                HorizontalAlign::Center,
            )
            .no_action(),
        )
        .add(0, 0, AnyKey::new(()));

    dialog_widget(None, container)
}
