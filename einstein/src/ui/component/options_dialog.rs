use crate::cell::RefCell;
use crate::resources::messages::Messages;
use crate::storage::Storage;
use crate::ui::common::{HorizontalAlign, Size};
use crate::ui::component::dialog::*;
use crate::ui::widget::container::Container;
use crate::ui::widget::label::*;
use crate::ui::widget::widget::*;
use einstein_visuals::palette::Color;
use sdl2::keyboard::Keycode;
use std::rc::Rc;

#[derive(Clone)]
pub struct Options {
    pub fullscreen: bool,
    pub volume: u32,
    volume_float: f32,
}

pub fn new_options_dialog(
    storage: &Storage,
    messages: &Messages,
) -> Container<DialogResult<Options>> {
    let theme = DialogTheme::Blue;

    let state = Rc::new(RefCell::new(Options {
        fullscreen: storage.fullscreen,
        volume: storage.volume,
        volume_float: storage.volume as f32 / 100_f32,
    }));

    let mut container = dialog_container(Size::new(300, 260), theme);

    container.push(
        0,
        5,
        Label::title(Size::new(300, 40), messages.options).no_action(),
    );
    container.push(15, 90, {
        let state2 = state.clone();
        dialog_checkbox(theme, state.borrow().fullscreen).flat_map_action(move |value, _| {
            state2.borrow_mut().fullscreen = *value;
            Ok(EventReaction::empty())
        })
    });
    container.push(
        50,
        90,
        Label::new(
            Size::new(300, 20),
            messages.fullscreen,
            Color::new(1.0, 1.0, 1.0),
            HorizontalAlign::Left,
        )
        .no_action(),
    );
    container.push(
        15,
        160,
        Label::new(
            Size::new(300, 20),
            messages.volume,
            Color::new(1.0, 1.0, 1.0),
            HorizontalAlign::Left,
        )
        .no_action(),
    );
    container.push(110, 162, {
        let state2 = state.clone();
        dialog_slider(theme, Size::new(160, 16), state.borrow().volume_float).flat_map_action(
            move |value, _| {
                state2.borrow_mut().volume = (*value * 100f32) as u32;
                state2.borrow_mut().volume_float = *value;
                Ok(EventReaction::empty())
            },
        )
    });
    container.push(65, 220, {
        let state2 = state.clone();
        DialogButton::new(
            Size::new(85, 25),
            theme,
            messages.ok,
            &[Keycode::Return],
            (),
        )
        .flat_map_action(move |_, _| {
            let s: Options = state2.borrow().clone();
            Ok(EventReaction::action(DialogResult::Ok(s)))
        })
    });
    container.push(
        155,
        220,
        DialogButton::new(
            Size::new(85, 25),
            theme,
            messages.cancel,
            &[Keycode::Escape],
            DialogResult::Cancel,
        ),
    );

    dialog_widget(None, container)
}
