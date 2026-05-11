pub use super::puzzle_cell::CellAction;
use super::puzzle_cell::{CellState, PuzzleCell};
use einstein_puzzle::puzzle::Puzzle;
use einstein_puzzle::rules::{Kind, PuzzleSize, Value};
use gtk::{glib, glib::clone, prelude::*, subclass::prelude::*};
use std::cell::{Cell, RefCell};

const SIGNAL_PUZZLE_CHANGED: &str = "puzzle-changed";

mod imp {
    use std::sync::OnceLock;

    use super::*;

    pub struct PuzzleWidget {
        pub grid: gtk::Grid,
        pub size: Cell<Option<PuzzleSize>>,
        pub cells: RefCell<Vec<Vec<PuzzleCell>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PuzzleWidget {
        const NAME: &'static str = "PuzzleWidget";
        type Type = super::PuzzleWidget;
        type ParentType = gtk::Widget;

        fn new() -> Self {
            let grid = gtk::Grid::builder()
                .column_homogeneous(true)
                .row_homogeneous(true)
                .column_spacing(10)
                .row_spacing(10)
                .build();

            Self {
                grid,
                size: Default::default(),
                cells: Default::default(),
            }
        }
    }

    impl ObjectImpl for PuzzleWidget {
        fn constructed(&self) {
            self.parent_constructed();

            let obj = self.obj();
            obj.set_layout_manager(Some(gtk::BinLayout::new()));

            obj.set_width_request(500);
            obj.set_height_request(500);

            let frame = gtk::AspectFrame::builder()
                .obey_child(false)
                // .shadow_type(gtk::ShadowType::None)
                .ratio(1.0)
                .xalign(0.5)
                .yalign(0.0)
                .child(&self.grid)
                .build();

            frame.set_parent(&*obj);
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }

        fn signals() -> &'static [glib::subclass::Signal] {
            static SIGNALS: OnceLock<Vec<glib::subclass::Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    glib::subclass::Signal::builder(SIGNAL_PUZZLE_CHANGED)
                        .param_types([
                            bool::static_type(),
                            u8::static_type(),
                            u8::static_type(),
                            u8::static_type(),
                        ])
                        .build(),
                ]
            })
        }
    }

    impl WidgetImpl for PuzzleWidget {}
}

glib::wrapper! {
    pub struct PuzzleWidget(ObjectSubclass<imp::PuzzleWidget>)
        @extends gtk::Widget,
        @implements gtk::ConstraintTarget, gtk::Buildable, gtk::Accessible;
}

impl Default for PuzzleWidget {
    fn default() -> Self {
        glib::Object::builder().build()
    }
}

impl PuzzleWidget {
    fn size(&self) -> Option<PuzzleSize> {
        self.imp().size.get()
    }

    fn update_cells(&self, puzzle: &Puzzle) {
        let size = puzzle.size();
        let mut cells_grid = Vec::new();
        for (row_index, kind) in size.iter_kinds().enumerate() {
            let mut cells = Vec::new();
            for col in 0..size.values {
                let cell = PuzzleCell::default();
                cell.connect_cell_changed(clone!(
                    #[weak(rename_to = puzzle_widget)]
                    self,
                    move |_, action, value| {
                        puzzle_widget.emit_puzzle_changed(action, col, kind, value);
                    }
                ));

                self.imp()
                    .grid
                    .attach(&cell, col as i32, row_index as i32, 1, 1);
                cells.push(cell);
            }
            cells_grid.push(cells);
        }
        *self.imp().cells.borrow_mut() = cells_grid;
        self.imp().size.set(Some(puzzle.size()));
    }

    pub fn update(&self, puzzle: &Puzzle) {
        let size = puzzle.size();
        if self.size() != Some(size) {
            self.update_cells(puzzle);
        }

        for (row, kind) in size.iter_kinds().enumerate() {
            for col in 0..size.values {
                let cs = if let Some(defined) = puzzle.possibilities.get_defined(col, kind) {
                    CellState::Solved(defined)
                } else {
                    CellState::Unsolved(puzzle.possibilities.get_possible(col, kind))
                };
                let cell = &self.imp().cells.borrow()[row][usize::from(col)];
                cell.set_kind(kind);
                cell.set_puzzle_size(size.values);
                cell.set_state(cs);
            }
        }
    }

    pub fn set_paused(&self, paused: bool) {
        for row in self.imp().cells.borrow().iter() {
            for cell in row {
                cell.set_paused(paused);
            }
        }
    }

    fn emit_puzzle_changed(&self, action: CellAction, col: u8, kind: Kind, value: Value) {
        let action: bool = match action {
            CellAction::Set => true,
            CellAction::Exclude => false,
        };
        self.emit_by_name::<()>(SIGNAL_PUZZLE_CHANGED, &[&action, &col, &kind.0, &value.0]);
    }

    pub fn connect_puzzle_changed<F>(&self, f: F) -> glib::signal::SignalHandlerId
    where
        F: Fn(&Self, CellAction, u8, Kind, Value) + 'static,
    {
        self.connect_closure(
            SIGNAL_PUZZLE_CHANGED,
            false,
            glib::closure_local!(move |self_: &Self,
                                       action: bool,
                                       col: u8,
                                       kind: u8,
                                       value: u8| {
                (f)(
                    self_,
                    match action {
                        true => CellAction::Set,
                        false => CellAction::Exclude,
                    },
                    col,
                    Kind(kind),
                    Value(value),
                );
            }),
        )
    }
}
