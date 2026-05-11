use crate::component::about_dialog::about;
use crate::component::scores_dialog::show_scores_dialog;
use crate::main_window::MainWindow;
use crate::storage;
use gtk::{gio, glib, glib::clone, prelude::*};
use std::cell::RefCell;
use std::rc::Rc;

pub fn create_app() -> adw::Application {
    let storage = Rc::new(RefCell::new(storage::Storage::load().unwrap_or_default()));

    let app = adw::Application::new(
        Some("dev.andy128k.EinsteinPuzzle"),
        gio::ApplicationFlags::default(),
    );

    gio::resources_register_include!("icons.gresource").expect("icons are registered");

    app.connect_activate(clone!(
        #[strong]
        storage,
        move |app| {
            let window = MainWindow::new(app.upcast_ref(), &storage);
            window.present();
        }
    ));
    app.connect_shutdown(clone!(
        #[strong]
        storage,
        move |_app| {
            if let Err(err) = storage.borrow_mut().save() {
                eprintln!("{}", err);
            }
        }
    ));

    let scores_action = gio::SimpleAction::new("scores", None);
    scores_action.connect_activate(clone!(
        #[weak]
        app,
        #[strong]
        storage,
        move |_, _| {
            let storage = storage.clone();
            glib::spawn_future_local(async move {
                if let Some(window) = app.active_window() {
                    show_scores_dialog(window, &storage.borrow().scores, None).await;
                }
            });
        }
    ));
    app.add_action(&scores_action);

    let about_action = gio::SimpleAction::new("about", None);
    about_action.connect_activate(clone!(
        #[weak]
        app,
        move |_, _| {
            if let Some(window) = app.active_window() {
                about(&window);
            }
        }
    ));
    app.add_action(&about_action);

    app
}
