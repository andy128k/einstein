use iced::widget::{button, column, component, image, image::Handle, Component};
use iced::{Alignment, Element, Length, Renderer};
use once_cell::sync::Lazy;

// use crate::cell::RefCell;
// use crate::error::*;
// use crate::resources::manager::Resource;
// use crate::resources::messages::Messages;
// use crate::storage::*;
// use crate::ui::common::{HorizontalAlign, Size};
// use crate::ui::component::about_dialog::create_about_dialog;
// use crate::ui::component::dialog::*;
// use crate::ui::component::game::{new_game_widget, GamePrivate};
// use crate::ui::component::help_dialog::new_help_dialog;
// use crate::ui::component::load_dialog::new_load_game_dialog;
// use crate::ui::component::options_dialog::new_options_dialog;
// use crate::ui::component::topscores_dialog::create_topscores_dialog;
// use crate::ui::context::MainLoopQuit;
// use crate::ui::layout::grid::GridBuilder;
// use crate::ui::widget::common::*;
// use crate::ui::widget::container::Container;
// use crate::ui::widget::label::*;
// use crate::ui::widget::menu_button::*;
// use crate::ui::widget::widget::*;
// use sdl2::keyboard::Keycode;
// use sdl2::pixels::Color;
// use std::rc::Rc;

#[derive(Debug, Clone, Copy)]
pub enum MainMenuMessage {
    NewGame,
    LoadGame,
    ShowScores,
    Help,
    Options,
    About,
    Exit,
}

pub struct MainMenu {}

static MENU_BG: Lazy<Handle> = Lazy::new(|| Handle::from_memory(include_bytes!("./nova.bmp")));

impl Component<MainMenuMessage, Renderer> for MainMenu {
    type State = ();
    type Event = MainMenuMessage;

    fn update(&mut self, _state: &mut Self::State, event: Self::Event) -> Option<MainMenuMessage> {
        Some(event)
    }

    fn view(&self, _state: &Self::State) -> Element<'_, Self::Event, Renderer> {
        column![
            // image(MENU_BG.clone()),
            button("New Game").on_press(MainMenuMessage::NewGame),
            button("Load Game").on_press(MainMenuMessage::LoadGame),
            button("Show Scores").on_press(MainMenuMessage::ShowScores),
            button("Help").on_press(MainMenuMessage::Help),
            button("Options").on_press(MainMenuMessage::Options),
            button("About").on_press(MainMenuMessage::About),
            button("Exit").on_press(MainMenuMessage::Exit),
        ]
        .padding(20)
        .spacing(10)
        .align_items(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

pub fn main_menu() -> Element<'static, MainMenuMessage> {
    component(MainMenu {})
}

/*
const MENU_BG: Resource = resource!("./nova.bmp");

pub fn make_menu(
    messages: &'static Messages,
    storage: Rc<RefCell<Storage>>,
) -> Result<Container<MainLoopQuit>> {
    let new_game_trigger = Rc::new(RefCell::new(None));
    let load_game_trigger = Rc::new(RefCell::new(None));
    let show_scores_trigger = Rc::new(RefCell::new(None));
    let show_help_trigger = Rc::new(RefCell::new(None));
    let show_opts_trigger = Rc::new(RefCell::new(None));
    let show_about_trigger = Rc::new(RefCell::new(None));

    let mut container =
        Container::<MainLoopQuit>::modal(Size::new(800, 600), Background::Image(&MENU_BG, None));

    container.push(
        0,
        30,
        Label::title(Size::new(800, 30), messages.einstein_flowix).no_action(),
    );

    container.push(
        0,
        60,
        Label::new(
            Size::new(800, 30),
            "http://games.flowix.com",
            Color::RGB(255, 255, 0),
            HorizontalAlign::Center,
        )
        .no_action(),
    );

    container.push(550, 340, {
        let new_game_trigger2 = new_game_trigger.clone();
        let load_game_trigger2 = load_game_trigger.clone();
        let show_scores_trigger2 = show_scores_trigger.clone();
        let show_help_trigger2 = show_help_trigger.clone();
        let show_opts_trigger2 = show_opts_trigger.clone();
        let show_about_trigger2 = show_about_trigger.clone();
        GridBuilder::new(Container::container(Size::new(220, 210), None, None), 1, 7)
            .add(
                0,
                0,
                new_menu_button(
                    Size::new(220, 30),
                    messages.new_game,
                    &[],
                    MainMenuAction::NewGame,
                ),
            )
            .add(
                0,
                1,
                new_menu_button(
                    Size::new(220, 30),
                    messages.load_game,
                    &[],
                    MainMenuAction::LoadGame,
                ),
            )
            .add(
                0,
                2,
                new_menu_button(
                    Size::new(220, 30),
                    messages.top_scores,
                    &[],
                    MainMenuAction::ShowScores,
                ),
            )
            .add(
                0,
                3,
                new_menu_button(
                    Size::new(220, 30),
                    messages.rules,
                    &[],
                    MainMenuAction::Help,
                ),
            )
            .add(
                0,
                4,
                new_menu_button(
                    Size::new(220, 30),
                    messages.options,
                    &[],
                    MainMenuAction::Options,
                ),
            )
            .add(
                0,
                5,
                new_menu_button(
                    Size::new(220, 30),
                    messages.about,
                    &[],
                    MainMenuAction::About,
                ),
            )
            .add(
                0,
                6,
                new_menu_button(
                    Size::new(220, 30),
                    messages.exit,
                    &[Keycode::Escape],
                    MainMenuAction::Exit,
                ),
            )
            .build()
            .flat_map_action(move |menu_action, _| match menu_action {
                MainMenuAction::NewGame => {
                    let game = GamePrivate::new().unwrap();
                    *new_game_trigger2.borrow_mut() = Some(game);
                    Ok(EventReaction::empty())
                }
                MainMenuAction::LoadGame => {
                    *load_game_trigger2.borrow_mut() = Some(());
                    Ok(EventReaction::empty())
                }
                MainMenuAction::ShowScores => {
                    *show_scores_trigger2.borrow_mut() = Some(());
                    Ok(EventReaction::empty())
                }
                MainMenuAction::Help => {
                    *show_help_trigger2.borrow_mut() = Some(());
                    Ok(EventReaction::empty())
                }
                MainMenuAction::Options => {
                    *show_opts_trigger2.borrow_mut() = Some(());
                    Ok(EventReaction::empty())
                }
                MainMenuAction::About => {
                    *show_about_trigger2.borrow_mut() = Some(());
                    Ok(EventReaction::empty())
                }
                MainMenuAction::Exit => Ok(EventReaction::action(MainLoopQuit)),
            })
    });

    container.push(0, 0, {
        let storage2 = storage.clone();
        cond_dialog(&new_game_trigger, move |game| {
            game.borrow_mut().start();
            new_game_widget(storage2.clone(), game.clone(), messages)
        })
        .no_action()
    });

    container.push(0, 0, {
        let storage2 = storage.clone();
        let new_game_trigger2 = new_game_trigger.clone();
        cond_dialog(&load_game_trigger, move |_| {
            new_load_game_dialog(&storage2.borrow().saved_games, messages)
        })
        .flat_map_action(move |result, _| {
            match *result {
                DialogResult::Ok(ref game_data) => {
                    let game = Rc::new(RefCell::new(game_data.clone()));
                    game.borrow_mut().hinted = true;
                    *new_game_trigger2.borrow_mut() = Some(game);
                }
                DialogResult::Cancel => {}
            }
            Ok(EventReaction::empty())
        })
    });

    container.push(0, 0, {
        let storage2 = storage.clone();
        cond_dialog(&show_scores_trigger, move |_| {
            create_topscores_dialog(&storage2.borrow().scores, messages, None)
        })
        .no_action()
    });

    container.push(
        0,
        0,
        cond_dialog(&show_help_trigger, move |_| new_help_dialog(messages)).no_action(),
    );

    container.push(0, 0, {
        let storage1 = storage.clone();
        let storage2 = storage.clone();
        cond_dialog(&show_opts_trigger, move |_| {
            new_options_dialog(&storage1.borrow(), messages)
        })
        .flat_map_action(move |result, context| {
            match *result {
                DialogResult::Ok(ref options) => {
                    storage2.borrow_mut().fullscreen = options.fullscreen;
                    storage2.borrow_mut().volume = options.volume;
                    // screen->setMode(VideoMode(800, 600, 24, options.fullscreen));
                    context.audio().set_volume(options.volume);
                }
                DialogResult::Cancel => {}
            }
            Ok(EventReaction::empty())
        })
    });

    container.push(
        0,
        0,
        cond_dialog(&show_about_trigger, move |_| create_about_dialog(messages)).no_action(),
    );

    Ok(container)
}
*/
