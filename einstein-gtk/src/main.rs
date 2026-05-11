mod application;
mod component;
mod game_state;
mod main_window;
mod storage;
mod util;

use gtk::{glib, prelude::*};

fn main() -> glib::ExitCode {
    crate::application::create_app().run()
}
