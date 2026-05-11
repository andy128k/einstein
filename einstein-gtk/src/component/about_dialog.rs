use adw::prelude::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn about(parent: &gtk::Window) {
    let dlg = adw::AboutDialog::builder()
        .developer_name("Andrey Kutejko")
        .copyright("Copyright 2018-2026, Andrey Kutejko")
        .application_icon("einstein-puzzle")
        .application_name("Einstein's puzzle")
        .version(VERSION)
        .website("https://github.com/andy128k/einstein")
        .build();
    dlg.present(Some(parent));
}
