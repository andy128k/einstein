use gtk::{glib, prelude::*};
use std::time::Duration;

pub fn scrolled<P: IsA<gtk::Widget>>(widget: &P) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .can_focus(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .has_frame(true)
        .hexpand(true)
        .vexpand(true)
        .child(widget)
        .build()
}

pub async fn pending() {
    glib::timeout_future(Duration::from_millis(1)).await;
}
