#[derive(Clone, Copy)]
pub enum FailureChoice {
    StartNew,
    TryAgain,
    Cancel,
}

pub async fn show_failure_dialog(parent: &gtk::Window) -> FailureChoice {
    match gtk::AlertDialog::builder()
        .modal(true)
        .message("You lose")
        .buttons(["New game", "Try again", "Exit"])
        .default_button(1)
        .cancel_button(2)
        .build()
        .choose_future(Some(parent))
        .await
    {
        Ok(0) => FailureChoice::StartNew,
        Ok(1) => FailureChoice::TryAgain,
        Ok(_) => FailureChoice::Cancel,
        Err(error) => {
            eprintln!(
                "Failed to inform defeat and ask what to do next. Falling back to a new game option.\n{}",
                error
            );
            FailureChoice::StartNew
        }
    }
}
