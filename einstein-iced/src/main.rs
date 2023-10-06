mod ui;

use iced::widget::{button, checkbox, column, container, pick_list, row, slider, text};
use iced::{Alignment, Command, Element, Length, Sandbox, Settings, Subscription};
use ui::component::menu::{main_menu, MainMenu, MainMenuMessage};

pub fn main() -> iced::Result {
    // let mut menu = make_menu(get_messages(), state.clone())?;
    // context.main_loop(&mut menu)?;

    Counter::run(Settings::default())
}

struct Counter {
    value: i32,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    IncrementPressed,
    DecrementPressed,
    MainMenu(MainMenuMessage),
}

impl Sandbox for Counter {
    type Message = Message;

    fn new() -> Self {
        Self { value: 0 }
    }

    fn title(&self) -> String {
        String::from("Counter - Iced")
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::IncrementPressed => {
                self.value += 1;
            }
            Message::DecrementPressed => {
                self.value -= 1;
            }
            Message::MainMenu(m) => {
                eprintln!("MENU {:?}", m);
                self.value += 10;
            }
        }
    }

    fn view(&self) -> Element<Message> {
        column![
            button("Increment").on_press(Message::IncrementPressed),
            text(self.value).size(50),
            button("Decrement").on_press(Message::DecrementPressed),
            main_menu().map(Message::MainMenu),
        ]
        .padding(20)
        .align_items(Alignment::Center)
        .into()
    }
}
