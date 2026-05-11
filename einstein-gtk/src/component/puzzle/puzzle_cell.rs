use crate::util::math::{div_ceil, sqrt_ceil};
use einstein_puzzle::rules::{Kind, Thing, Value, ValueSet};
use gtk::{gdk, glib, glib::clone, graphene, prelude::*, subclass::prelude::*};

struct Layout {
    count: u8,
    columns: u8,
    x_offset: f32,
    y_offset: f32,
    gap: f32,
    cell_width: f32,
    cell_height: f32,
}

impl Layout {
    fn new(count: u8, width: f32, height: f32) -> Self {
        let columns = sqrt_ceil(count);
        let rows = div_ceil(count, columns);

        const MARGIN: f32 = 4.0;
        const GAP: f32 = 2.0;
        let content_width = width - MARGIN * 2.0 - f32::from(columns - 1) * GAP;
        let content_height = height - MARGIN * 2.0 - f32::from(rows - 1) * GAP;

        let cell_width = content_width / f32::from(columns);
        let cell_height = cell_width;
        let y_offset = (content_height - f32::from(rows) * cell_height) / 2.0;

        Self {
            count,
            columns,
            x_offset: MARGIN,
            y_offset: MARGIN + y_offset,
            gap: GAP,
            cell_width,
            cell_height,
        }
    }

    fn rect(&self, value: Value) -> graphene::Rect {
        graphene::Rect::new(
            self.x_offset + f32::from(value.0 % self.columns) * (self.cell_width + self.gap),
            self.y_offset + f32::from(value.0 / self.columns) * (self.cell_height + self.gap),
            self.cell_width,
            self.cell_height,
        )
    }

    fn value_at_point(&self, p: &graphene::Point) -> Option<Value> {
        for i in 0..self.count {
            let value = Value(i);
            let r = self.rect(value);
            if r.contains_point(p) {
                return Some(value);
            }
        }
        None
    }
}

// public

#[derive(Clone, Copy, Debug)]
pub enum CellState {
    Solved(Value),
    Unsolved(ValueSet),
}

#[derive(Clone, Copy, Debug)]
pub enum CellAction {
    Set,
    Exclude,
}

const SIGNAL_CELL_CHANGED: &str = "cell-changed";

mod imp {
    use super::*;
    use crate::component::puzzle::draw::{draw_border, draw_rect, draw_tile};
    use einstein_visuals::palette::{ColorModifcation, PaletteColor, default_palette};
    use gtk::gdk::ffi::{GDK_BUTTON_PRIMARY, GDK_BUTTON_SECONDARY};
    use std::cell::Cell;
    use std::sync::OnceLock;

    pub struct PuzzleCell {
        pub puzzle_size: Cell<u8>,
        pub kind: Cell<Kind>,
        pub state: Cell<CellState>,
        pub paused: Cell<bool>,
        pub highlighted: Cell<Option<Value>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PuzzleCell {
        const NAME: &'static str = "PuzzleCell";
        type Type = super::PuzzleCell;
        type ParentType = gtk::Widget;

        fn new() -> Self {
            let puzzle_size = 1;
            Self {
                puzzle_size: Cell::new(puzzle_size),
                kind: Cell::new(Kind(0)),
                state: Cell::new(CellState::Unsolved(ValueSet::full(puzzle_size))),
                paused: Cell::new(false),
                highlighted: Cell::new(None),
            }
        }
    }

    impl ObjectImpl for PuzzleCell {
        fn constructed(&self) {
            self.parent_constructed();

            let obj = self.obj();

            obj.set_layout_manager(Some(gtk::BinLayout::new()));
            obj.set_focusable(true);

            let motion_controller = gtk::EventControllerMotion::new();
            motion_controller.connect_enter(clone!(
                #[weak]
                obj,
                move |_, x, y| obj.on_mouse_move(x, y)
            ));
            motion_controller.connect_motion(clone!(
                #[weak]
                obj,
                move |_, x, y| obj.on_mouse_move(x, y)
            ));
            motion_controller.connect_leave(clone!(
                #[weak]
                obj,
                move |_| obj.on_mouse_leave()
            ));
            obj.add_controller(motion_controller);

            let key_controller = gtk::EventControllerKey::new();
            key_controller.connect_key_pressed(clone!(
                #[weak]
                obj,
                #[upgrade_or]
                glib::Propagation::Proceed,
                move |_, key, keycode, modifier| obj.on_key_pressed(key, keycode, modifier)
            ));
            obj.add_controller(key_controller);

            let primary_click_controller = gtk::GestureClick::builder()
                .button(GDK_BUTTON_PRIMARY as u32)
                .build();
            primary_click_controller.connect_pressed(clone!(
                #[weak]
                obj,
                move |_, _n, x, y| obj.on_mouse_button_press(GDK_BUTTON_PRIMARY, x, y)
            ));
            obj.add_controller(primary_click_controller);

            let secondary_click_controller = gtk::GestureClick::builder()
                .button(GDK_BUTTON_SECONDARY as u32)
                .build();
            secondary_click_controller.connect_pressed(clone!(
                #[weak]
                obj,
                move |_, _n, x, y| obj.on_mouse_button_press(GDK_BUTTON_SECONDARY, x, y)
            ));
            obj.add_controller(secondary_click_controller);

            let focus_controller = gtk::EventControllerFocus::new();
            focus_controller.connect_enter(|controller| {
                if let Some(widget) = controller.widget() {
                    widget.queue_draw();
                }
            });
            focus_controller.connect_leave(|controller| {
                if let Some(widget) = controller.widget() {
                    widget.queue_draw();
                }
            });
            obj.add_controller(focus_controller);
        }

        fn signals() -> &'static [glib::subclass::Signal] {
            static SIGNALS: OnceLock<Vec<glib::subclass::Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    glib::subclass::Signal::builder(SIGNAL_CELL_CHANGED)
                        .param_types([bool::static_type(), u8::static_type()])
                        .build(),
                ]
            })
        }
    }

    impl WidgetImpl for PuzzleCell {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, _orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            if for_size == -1 {
                (100, -1, -1, -1)
            } else {
                (for_size, for_size, -1, -1)
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let width = widget.width() as f32;
            let height = widget.height() as f32;

            let bounds = graphene::Rect::new(0.0, 0.0, width, height);
            let palette = default_palette();

            let border_color = palette.get(PaletteColor::Border, ColorModifcation::Normal);

            if self.paused.get() {
                let kind = widget.kind();
                draw_rect(
                    snapshot,
                    &bounds,
                    palette.get(PaletteColor::for_kind(kind), ColorModifcation::Faded),
                    border_color,
                );
                return;
            }

            match self.state.get() {
                CellState::Solved(value) => {
                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &bounds,
                        Thing {
                            row: self.kind.get(),
                            value,
                        },
                        ColorModifcation::Normal,
                        ColorModifcation::Normal,
                    );
                }
                CellState::Unsolved(values) => {
                    draw_rect(
                        snapshot,
                        &bounds,
                        palette.get(PaletteColor::Background, ColorModifcation::Normal),
                        border_color,
                    );

                    let layout = Layout::new(self.puzzle_size.get(), width, height);
                    for value in values.iter() {
                        let choice_rect = layout.rect(value);
                        let thing = Thing {
                            row: self.kind.get(),
                            value,
                        };

                        let background_transform = if self.highlighted.get() == Some(value) {
                            ColorModifcation::Faded
                        } else {
                            ColorModifcation::Normal
                        };

                        draw_tile(
                            widget.upcast_ref(),
                            snapshot,
                            &choice_rect,
                            thing,
                            ColorModifcation::Normal,
                            background_transform,
                        );
                    }
                }
            }

            if widget.has_focus() {
                let selection_color =
                    palette.get(PaletteColor::Selection, ColorModifcation::Normal);
                draw_border(snapshot, &bounds, selection_color, 3.0);
            }
        }
    }
}

glib::wrapper! {
    pub struct PuzzleCell(ObjectSubclass<imp::PuzzleCell>)
        @extends gtk::Widget,
        @implements gtk::ConstraintTarget, gtk::Buildable, gtk::Accessible;
}

impl Default for PuzzleCell {
    fn default() -> Self {
        glib::Object::builder().build()
    }
}

impl PuzzleCell {
    pub fn kind(&self) -> Kind {
        self.imp().kind.get()
    }

    pub fn set_kind(&self, kind: Kind) {
        self.imp().kind.set(kind);
        self.queue_draw();
    }

    pub fn puzzle_size(&self) -> u8 {
        self.imp().puzzle_size.get()
    }

    pub fn set_puzzle_size(&self, puzzle_size: u8) {
        self.imp().puzzle_size.set(puzzle_size);
        self.queue_draw();
    }

    pub fn state(&self) -> CellState {
        self.imp().state.get()
    }

    pub fn set_state(&self, state: CellState) {
        self.imp().state.set(state);
        self.queue_draw();
    }

    pub fn set_paused(&self, paused: bool) {
        self.imp().paused.set(paused);

        self.set_can_focus(!paused);
        self.queue_draw();
    }

    fn is_solved(&self) -> bool {
        matches!(self.imp().state.get(), CellState::Solved(..))
    }

    fn local_find_choice(&self, x: f32, y: f32) -> Option<Value> {
        if let CellState::Unsolved(values) = self.imp().state.get() {
            let layout = Layout::new(
                self.imp().puzzle_size.get(),
                self.width() as f32,
                self.height() as f32,
            );
            let value = layout.value_at_point(&graphene::Point::new(x, y))?;
            if values.contains(value) {
                return Some(value);
            }
        }
        None
    }

    fn on_mouse_move(&self, x: f64, y: f64) {
        if self.imp().paused.get() {
            return;
        }
        if self.is_solved() {
            self.imp().highlighted.set(None);
        } else {
            let highlighted = self.local_find_choice(x as f32, y as f32);
            self.imp().highlighted.set(highlighted);
        }
        self.queue_draw();
    }

    fn on_mouse_leave(&self) {
        self.imp().highlighted.set(None);
        self.queue_draw();
    }

    fn on_mouse_button_press(&self, button: i32, x: f64, y: f64) {
        if self.is_solved() || self.imp().paused.get() {
            return;
        }
        if let Some(value) = self.local_find_choice(x as f32, y as f32) {
            match button {
                1 /* left button */ => {
                    self.emit_cell_changed(CellAction::Set, value);
                }
                3 /* right button */ => {
                    self.emit_cell_changed(CellAction::Exclude, value);
                }
                _ => {}
            }
        }
    }

    fn on_key_pressed(
        &self,
        key: gdk::Key,
        _keycode: u32,
        modifier: gdk::ModifierType,
    ) -> glib::Propagation {
        if self.is_solved() || self.imp().paused.get() {
            return glib::Propagation::Proceed;
        }
        let value = match key {
            gdk::Key::_1 | gdk::Key::KP_1 => 0,
            gdk::Key::_2 | gdk::Key::KP_2 => 1,
            gdk::Key::_3 | gdk::Key::KP_3 => 2,
            gdk::Key::_4 | gdk::Key::KP_4 => 3,
            gdk::Key::_5 | gdk::Key::KP_5 => 4,
            gdk::Key::_6 | gdk::Key::KP_6 => 5,
            gdk::Key::_7 | gdk::Key::KP_7 => 6,
            gdk::Key::_8 | gdk::Key::KP_8 => 7,
            gdk::Key::_9 | gdk::Key::KP_9 => 8,
            gdk::Key::_0 | gdk::Key::KP_0 => 9,
            _ => return glib::Propagation::Proceed,
        };

        if let CellState::Unsolved(values) = self.imp().state.get() {
            if value < self.imp().puzzle_size.get() {
                let value = Value(value);
                if values.contains(value) {
                    if modifier.contains(gdk::ModifierType::CONTROL_MASK) {
                        self.emit_cell_changed(CellAction::Exclude, value);
                    } else {
                        self.emit_cell_changed(CellAction::Set, value);
                    }
                    return glib::Propagation::Stop;
                }
            }
        }

        glib::Propagation::Proceed
    }

    fn emit_cell_changed(&self, action: CellAction, value: Value) {
        let action: bool = match action {
            CellAction::Set => true,
            CellAction::Exclude => false,
        };
        self.emit_by_name::<()>(SIGNAL_CELL_CHANGED, &[&action, &value.0]);
    }

    pub fn connect_cell_changed<F>(&self, f: F) -> glib::signal::SignalHandlerId
    where
        F: Fn(&Self, CellAction, Value) + 'static,
    {
        self.connect_closure(
            SIGNAL_CELL_CHANGED,
            false,
            glib::closure_local!(move |self_: &Self, action: bool, value: u8| (f)(
                self_,
                match action {
                    true => CellAction::Set,
                    false => CellAction::Exclude,
                },
                Value(value),
            )),
        )
    }
}
