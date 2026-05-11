pub async fn show_victory_dialog(parent: &gtk::Window) {
    if let Err(error) = gtk::AlertDialog::builder()
        .modal(true)
        .message("Congratulations! You have solved the puzzle.")
        .buttons(["Ok"])
        .default_button(0)
        .cancel_button(0)
        .build()
        .choose_future(Some(parent))
        .await
    {
        eprintln!("Failed to inform about victory.\n{}", error);
    }
}
