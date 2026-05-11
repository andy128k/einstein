use crate::storage::{MAX_SCORES, Scores};
use crate::util::time::sec_to_str;
use futures::channel::mpsc::{Sender, channel};
use futures::stream::StreamExt;
use gtk::{glib, prelude::*};
use std::cell::RefCell;

fn send(sender: &mut Sender<()>) {
    if let Err(error) = sender.try_send(()) {
        eprintln!("Failed to send into a channel.\n{}", error);
    }
}

pub async fn show_scores_dialog(
    parent: gtk::Window,
    scores: &Scores,
    new_entry: Option<usize>,
) -> String {
    let (sender, mut receiver) = channel::<()>(0);

    let close = gtk::Button::builder()
        .label(if new_entry.is_some() { "Save" } else { "Close" })
        .build();
    close.add_css_class("suggested-action");
    close.connect_clicked({
        let sender = RefCell::new(sender.clone());
        move |_| send(&mut sender.borrow_mut())
    });

    let header = gtk::HeaderBar::builder().show_title_buttons(false).build();
    header.pack_end(&close);

    let dlg = gtk::Window::builder()
        .modal(true)
        .transient_for(&parent)
        .title("Top scores")
        .width_request(400)
        .resizable(false)
        .titlebar(&header)
        .build();

    let grid = gtk::Grid::builder()
        .column_homogeneous(false)
        .row_homogeneous(true)
        .column_spacing(10)
        .row_spacing(10)
        .margin_top(30)
        .margin_bottom(30)
        .margin_start(30)
        .margin_end(30)
        .build();
    dlg.set_child(Some(&grid));

    let mut name_editor = None;
    for i in 0..MAX_SCORES {
        let num = gtk::Label::builder()
            .label(&format!("{}.", i + 1))
            .valign(gtk::Align::Center)
            .halign(gtk::Align::End)
            .build();
        grid.attach(&num, 0, i as i32, 1, 1);

        if let Some(score) = scores.0.get(i) {
            if new_entry == Some(i) {
                let name = gtk::Entry::builder()
                    .halign(gtk::Align::Start)
                    .text(&score.name)
                    .hexpand(true)
                    .build();
                grid.attach(&name, 1, i as i32, 1, 1);
                name_editor = Some(name);
            } else {
                let name = gtk::Label::builder()
                    .label(&score.name)
                    .valign(gtk::Align::Center)
                    .halign(gtk::Align::Start)
                    .hexpand(true)
                    .build();
                grid.attach(&name, 1, i as i32, 1, 1);
            }

            let score = gtk::Label::builder()
                .label(&sec_to_str(score.score))
                .valign(gtk::Align::Center)
                .halign(gtk::Align::End)
                .build();
            grid.attach(&score, 2, i as i32, 1, 1);
        }
    }

    dlg.present();
    dlg.connect_close_request({
        let sender = RefCell::new(sender.clone());
        move |_| {
            send(&mut sender.borrow_mut());
            glib::Propagation::Proceed
        }
    });

    receiver.next().await;

    dlg.close();
    name_editor
        .as_ref()
        .map_or_else(String::new, |e| e.text().into())
}
