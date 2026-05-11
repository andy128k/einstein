use crate::component::failure_dialog::{FailureChoice, show_failure_dialog};
use crate::component::puzzle::puzzle_widget::CellAction;
use crate::component::rules::puzzle_rules_model;
use crate::component::scores_dialog::show_scores_dialog;
use crate::component::victory_dialog::show_victory_dialog;
use crate::game_state::GameState;
use crate::storage::*;
use crate::util::time::sec_to_str;
use crate::util::ui::pending;
use adw::{prelude::*, subclass::prelude::*};
use einstein_puzzle::puzzle::{Puzzle, PuzzleState};
use einstein_puzzle::rules::{Kind, PuzzleSize, Value};
use gtk::{gio, glib};
use rand::rng;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

mod imp {
    use super::*;
    use crate::component::puzzle::puzzle_widget::PuzzleWidget;
    use crate::component::rules::rule_factory;
    use crate::game_state::GameState;
    use crate::util::ui::scrolled;
    use einstein_puzzle::puzzle::Puzzle;
    use gtk::glib::clone;
    use std::cell::{Cell, OnceCell, RefCell};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    #[derive(Default)]
    pub struct MainWindow {
        pub puzzle: RefCell<Puzzle>,
        pub state: Cell<GameState>,
        pub started: Cell<Option<Instant>>,
        pub played_before_pause: Cell<Duration>,

        pub storage: OnceCell<Rc<RefCell<Storage>>>,

        pub puzzle_widget: PuzzleWidget,
        pub rules: gtk::GridView,

        pub timer_label: gtk::Label,
        pub pause_button: gtk::Button,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MainWindow {
        const NAME: &'static str = "MainWindow";
        type Type = super::MainWindow;
        type ParentType = adw::ApplicationWindow;

        fn new() -> Self {
            let timer_label = gtk::Label::builder()
                .label("00:00")
                .halign(gtk::Align::Center)
                .build();

            let pause_button = gtk::Button::builder()
                .icon_name("pause-symbolic")
                .action_name("pause-game")
                .build();
            Self {
                timer_label,
                pause_button,
                ..Default::default()
            }
        }

        fn class_init(klass: &mut Self::Class) {
            klass.install_action("new-game", None, |obj, _, _| obj.new_game());
            klass.install_action("pause-game", None, |obj, _, _| obj.pause_game());
        }
    }

    impl ObjectImpl for MainWindow {
        fn constructed(&self) {
            self.parent_constructed();

            let win = self.obj();

            win.set_width_request(800);
            win.set_height_request(600);
            win.set_title(Some("Einstein's puzzle"));

            let content = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .build();
            win.set_content(Some(&content));

            let headerbar = adw::HeaderBar::new();
            headerbar.pack_end(&menu_button());
            headerbar.pack_end(&self.pause_button);
            {
                let timer_container = gtk::Box::builder()
                    .orientation(gtk::Orientation::Horizontal)
                    .spacing(6)
                    .build();

                let timer_image = gtk::Image::builder()
                    .icon_name("time-symbolic")
                    .icon_size(gtk::IconSize::Normal)
                    .build();
                timer_container.append(&timer_image);

                timer_container.append(&self.timer_label);

                headerbar.pack_end(&timer_container);
            };
            content.append(&headerbar);

            let container = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .spacing(20)
                .margin_top(20)
                .margin_bottom(20)
                .margin_start(20)
                .margin_end(20)
                .build();
            content.append(&container);

            self.puzzle_widget.connect_puzzle_changed(clone!(
                #[weak]
                win,
                move |_, action, col, kind, value| {
                    glib::spawn_future_local(async move {
                        win.player_action(action, col, kind, value).await
                    });
                }
            ));
            self.puzzle_widget.set_hexpand(true);
            self.puzzle_widget.set_vexpand(true);
            container.append(&self.puzzle_widget);

            self.rules
                .set_hscroll_policy(gtk::ScrollablePolicy::Natural);
            self.rules
                .set_vscroll_policy(gtk::ScrollablePolicy::Natural);
            self.rules.set_factory(Some(&rule_factory()));
            self.rules.set_max_columns(4);

            container.append(&scrolled(&self.rules));

            glib::timeout_add_local(
                Duration::from_millis(500),
                clone!(
                    #[weak]
                    win,
                    #[upgrade_or]
                    glib::ControlFlow::Break,
                    move || {
                        win.on_timer();
                        glib::ControlFlow::Continue
                    }
                ),
            );

            let state = GameState::started(false);
            self.state.set(state);

            let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_ratio(
                adw::BreakpointConditionRatioType::MinAspectRatio,
                1,
                1,
            ));
            breakpoint.connect_apply(clone!(
                #[weak]
                container,
                move |_| container.set_orientation(gtk::Orientation::Horizontal)
            ));
            breakpoint.connect_unapply(clone!(
                #[weak]
                container,
                move |_| container.set_orientation(gtk::Orientation::Vertical)
            ));
            win.add_breakpoint(breakpoint);
        }
    }

    impl WidgetImpl for MainWindow {}
    impl WindowImpl for MainWindow {}
    impl ApplicationWindowImpl for MainWindow {}
    impl AdwApplicationWindowImpl for MainWindow {}
}

glib::wrapper! {
    pub struct MainWindow(ObjectSubclass<imp::MainWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, gio::ActionMap, adw::ApplicationWindow,
        @implements gtk::ConstraintTarget, gtk::Buildable, gtk::Accessible, gtk::ShortcutManager, gtk::Root, gtk::Native, gio::ActionGroup;
}

impl MainWindow {
    pub fn new(app: &gtk::Application, storage: &Rc<RefCell<Storage>>) -> Self {
        let win = glib::Object::builder::<MainWindow>()
            .property("application", app)
            .build();
        win.imp()
            .storage
            .set(storage.clone())
            .expect("MainWindow initialized");
        win.new_game();
        win
    }

    fn update(&self) {
        let puzzle = self.imp().puzzle.borrow();
        let paused = matches!(self.imp().state.get(), GameState::Paused { .. });

        let puzzle_widget = &self.imp().puzzle_widget;
        puzzle_widget.update(&puzzle);
        puzzle_widget.set_paused(paused);

        let rules = &self.imp().rules;
        rules.set_model(Some(&gtk::NoSelection::new(Some(puzzle_rules_model(
            &puzzle, paused,
        )))));

        self.imp().pause_button.set_icon_name(if paused {
            "start-symbolic"
        } else {
            "pause-symbolic"
        });
    }

    fn new_game(&self) {
        let size = PuzzleSize::default();
        let mut rng = rng();
        *self.imp().puzzle.borrow_mut() = Puzzle::new(size, &mut rng);
        self.imp().state.set(GameState::started(false));
        self.update();
    }

    fn restart_game(&self) {
        self.imp().puzzle.borrow_mut().restart();
        self.imp().state.set(GameState::started(true));
        self.update();
    }

    fn pause_game(&self) {
        self.imp().state.set(self.imp().state.get().toggle());
        self.update();
    }

    fn on_timer(&self) {
        let duration = self.imp().state.get().get_current_duration();
        let s = sec_to_str(duration.as_secs() as u32);
        self.imp().timer_label.set_text(&s);
    }

    fn apply_action(&self, action: CellAction, col: u8, kind: Kind, value: Value) -> PuzzleState {
        let mut puzzle = self.imp().puzzle.borrow_mut();
        match action {
            CellAction::Set => puzzle.set(col, kind, value),
            CellAction::Exclude => puzzle.exclude(col, kind, value),
        }
        self.imp().puzzle_widget.update(&puzzle);

        puzzle.state()
    }

    async fn player_action(&self, action: CellAction, col: u8, kind: Kind, value: Value) {
        let puzzle_state = self.apply_action(action, col, kind, value);

        match puzzle_state {
            PuzzleState::Failed => {
                self.on_failure().await;
            }
            PuzzleState::Solved => {
                let time = self.imp().state.get().get_current_duration();
                let hinted = self.imp().state.get().hinted();
                self.on_victory(time, hinted).await;
            }
            PuzzleState::NotSolved => {}
        }
    }

    async fn on_victory(&self, duration: Duration, hinted: bool) {
        let Some(window) = self.root().and_downcast() else {
            return;
        };

        if hinted {
            show_victory_dialog(&window).await;
        } else {
            let name = self
                .imp()
                .storage
                .get()
                .unwrap()
                .borrow()
                .last_name
                .as_deref()
                .unwrap_or("anonymous")
                .to_string();
            let place = self
                .imp()
                .storage
                .get()
                .unwrap()
                .borrow_mut()
                .scores
                .add_score_entry(Score {
                    name,
                    score: duration.as_secs() as u32,
                });
            if let Some(place) = place {
                let winner_name = show_scores_dialog(
                    window,
                    &self.imp().storage.get().unwrap().borrow().scores,
                    Some(place),
                )
                .await;
                self.imp().storage.get().unwrap().borrow_mut().last_name =
                    Some(winner_name.to_string());
                self.imp().storage.get().unwrap().borrow_mut().scores.0[place].name = winner_name;
            } else {
                show_victory_dialog(&window).await;
            }
        }

        pending().await;

        self.new_game();
    }

    async fn on_failure(&self) {
        let Some(window) = self.root().and_downcast() else {
            return;
        };
        match show_failure_dialog(&window).await {
            FailureChoice::StartNew => self.new_game(),
            FailureChoice::TryAgain => self.restart_game(),
            FailureChoice::Cancel => self.close(),
        }
    }
}

fn menu_button() -> gtk::Widget {
    let menu = gio::Menu::new();
    menu.append(Some("New game"), Some("new-game"));
    menu.append(Some("Top scores"), Some("app.scores"));
    menu.append(Some("About"), Some("app.about"));

    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .build();

    menu_button.upcast()
}
