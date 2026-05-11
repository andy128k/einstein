use super::draw::{ContextExt, draw_double_arrow, draw_rect, draw_tile};
use crate::util::rect::RectExt;
use einstein_puzzle::rules::Rule;
use einstein_visuals::palette::{ColorModifcation, PaletteColor, default_palette};
use gtk::{cairo, gdk, glib, glib::clone, graphene, prelude::*, subclass::prelude::*};
use std::cell::Cell;
use std::f64::consts::PI;

#[derive(Clone, Copy)]
struct RuleLayoutProps {
    margin: f32,
    spacing: f32,
}

impl RuleLayoutProps {
    fn tile_size(&self, width: f32, height: f32) -> f32 {
        f32::min(
            height - self.margin * 2.0,
            (width - self.margin * 2.0 - self.spacing * 2.0) / 3.0,
        )
    }

    fn tile1(&self, width: f32, height: f32) -> graphene::Rect {
        let tile_size = self.tile_size(width, height);
        graphene::Rect::new(
            self.margin,
            (height - tile_size) / 2.0,
            tile_size,
            tile_size,
        )
    }

    fn tile2(&self, width: f32, height: f32) -> graphene::Rect {
        let tile_size = self.tile_size(width, height);
        graphene::Rect::new(
            (width - tile_size) / 2.0,
            (height - tile_size) / 2.0,
            tile_size,
            tile_size,
        )
    }

    fn tile3(&self, width: f32, height: f32) -> graphene::Rect {
        let tile_size = self.tile_size(width, height);
        graphene::Rect::new(
            width - tile_size - self.margin,
            (height - tile_size) / 2.0,
            tile_size,
            tile_size,
        )
    }

    fn width_for_height(&self, height: f32) -> f32 {
        let tile_size = height - self.margin * 2.0;
        self.margin * 2.0 + tile_size * 3.0 + self.spacing * 2.0
    }

    fn height_for_width(&self, width: f32) -> f32 {
        let tile_size = (width - self.margin * 2.0 - self.spacing * 2.0) / 3.0;
        self.margin * 2.0 + tile_size
    }

    fn for_size(&self, width: f32, height: f32) -> RuleLayout {
        RuleLayout {
            tile_size: self.tile_size(width, height),
            tile1: self.tile1(width, height),
            tile2: self.tile2(width, height),
            tile3: self.tile3(width, height),
        }
    }
}

struct RuleLayout {
    tile_size: f32,
    tile1: graphene::Rect,
    tile2: graphene::Rect,
    tile3: graphene::Rect,
}

const LAYOUT: RuleLayoutProps = RuleLayoutProps {
    margin: 10.0,
    spacing: 5.0,
};

mod imp {
    use crate::component::puzzle::draw::draw_border;

    use super::*;

    #[derive(Default)]
    pub struct PuzzleRule {
        pub rule: Cell<Option<Rule>>,
        pub excluded: Cell<bool>,
        pub paused: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PuzzleRule {
        const NAME: &'static str = "PuzzleRule";
        type Type = super::PuzzleRule;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for PuzzleRule {
        fn constructed(&self) {
            self.parent_constructed();

            let obj = self.obj();
            obj.set_focusable(true);
            obj.set_width_request(200);

            let click_controller = gtk::GestureClick::builder().button(0).build();
            click_controller.connect_pressed(clone!(
                #[weak]
                obj,
                move |_controller, _n, _x, _y| {
                    obj.toggle_excluded();
                }
            ));
            obj.add_controller(click_controller);

            let key_controller = gtk::EventControllerKey::new();
            key_controller.connect_key_pressed(clone!(
                #[weak]
                obj,
                #[upgrade_or]
                glib::Propagation::Proceed,
                move |_controller, key, _keycode, _state| {
                    if key == gdk::Key::space {
                        obj.toggle_excluded();
                    }
                    glib::Propagation::Proceed
                }
            ));
            obj.add_controller(key_controller);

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
    }

    impl WidgetImpl for PuzzleRule {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            const MIN_HEIGHT: i32 = 35;
            match orientation {
                gtk::Orientation::Horizontal => {
                    let for_height = i32::max(for_size, MIN_HEIGHT);
                    let minimum_width = LAYOUT.width_for_height(for_height as f32) as i32;
                    (minimum_width, minimum_width, -1, -1)
                }
                gtk::Orientation::Vertical if for_size == -1 => (MIN_HEIGHT, -1, -1, -1),
                gtk::Orientation::Vertical => {
                    let minimum_height = LAYOUT.height_for_width(for_size as f32) as i32;
                    (minimum_height, minimum_height, -1, -1)
                }
                _ => (-1, -1, -1, -1),
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let width = widget.width() as f32;
            let height = widget.height() as f32;

            let bounds = graphene::Rect::new(0.0, 0.0, width, height);

            let layout = LAYOUT.for_size(width, height);
            let palette = default_palette();

            let rule = match (self.rule.get(), self.paused.get()) {
                (Some(rule), false) => rule,
                _ => {
                    let fill_color =
                        palette.get(PaletteColor::KindDefault, ColorModifcation::Faded);
                    let border_color = palette.get(PaletteColor::Stroke, ColorModifcation::Faded);
                    draw_rect(snapshot, &layout.tile1, fill_color, border_color);
                    draw_rect(snapshot, &layout.tile2, fill_color, border_color);
                    draw_rect(snapshot, &layout.tile3, fill_color, border_color);
                    return;
                }
            };

            let color_modification = if self.excluded.get() {
                ColorModifcation::Faded
            } else {
                ColorModifcation::Normal
            };

            match rule {
                Rule::Near(thing1, thing2) => {
                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile1,
                        thing1,
                        color_modification,
                        color_modification,
                    );

                    let (origin, arrow_rect) = layout.tile2.relative();
                    snapshot.save();
                    snapshot.translate(&origin);
                    let cr = snapshot.append_cairo(&arrow_rect);
                    cr.set_color(palette.get(PaletteColor::Near, color_modification));
                    draw_double_arrow(&cr, &arrow_rect, layout.tile_size / 5.0).unwrap();
                    drop(cr);
                    snapshot.restore();

                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile3,
                        thing2,
                        color_modification,
                        color_modification,
                    );
                }
                Rule::Direction(thing1, thing2) => {
                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile1,
                        thing1,
                        color_modification,
                        color_modification,
                    );

                    let (origin, dots_rect) = layout.tile2.relative();
                    snapshot.save();
                    snapshot.translate(&origin);
                    {
                        let cr = snapshot.append_cairo(&dots_rect);
                        cr.set_color(palette.get(PaletteColor::Direction, color_modification));

                        let radius = f64::from(layout.tile_size / 12.0);
                        let step = f64::from(layout.tile_size / 3.0);

                        cr.translate(
                            f64::from(dots_rect.width()) / 2.0,
                            f64::from(dots_rect.height()) / 2.0,
                        );

                        cr.arc(0.0, 0.0, radius, 0.0, 2.0 * PI);
                        cr.fill().unwrap();
                        cr.arc(-step, 0.0, radius, 0.0, 2.0 * PI);
                        cr.fill().unwrap();
                        cr.arc(step, 0.0, radius, 0.0, 2.0 * PI);
                        cr.fill().unwrap();
                    }
                    snapshot.restore();

                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile3,
                        thing2,
                        color_modification,
                        color_modification,
                    );
                }
                Rule::Under(thing1, thing2) => {
                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile1,
                        thing1,
                        color_modification,
                        color_modification,
                    );

                    let (origin, arrow_rect) = layout.tile2.relative();
                    snapshot.save();
                    snapshot.translate(&origin);
                    let cr = snapshot.append_cairo(&arrow_rect);
                    cr.rotate(std::f64::consts::FRAC_PI_2);
                    cr.translate(0.0, -arrow_rect.height() as f64);
                    cr.set_color(palette.get(PaletteColor::Under, color_modification));
                    draw_double_arrow(&cr, &arrow_rect, layout.tile_size / 5.0).unwrap();
                    drop(cr);
                    snapshot.restore();

                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile3,
                        thing2,
                        color_modification,
                        color_modification,
                    );
                }
                Rule::Between(thing1, thing2, thing3) => {
                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile1,
                        thing1,
                        color_modification,
                        color_modification,
                    );
                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile2,
                        thing2,
                        color_modification,
                        color_modification,
                    );
                    draw_tile(
                        widget.upcast_ref(),
                        snapshot,
                        &layout.tile3,
                        thing3,
                        color_modification,
                        color_modification,
                    );

                    snapshot.save();
                    let first_center = layout.tile1.center();
                    let third_center = layout.tile3.center();
                    let arrow_rect = graphene::Rect::new(
                        first_center.x(),
                        first_center.y() + layout.tile_size * 0.25,
                        third_center.x() - first_center.x(),
                        layout.tile_size * 0.2,
                    );
                    let (origin, arrow_rect) = arrow_rect.relative();
                    snapshot.translate(&origin);
                    let cr = snapshot.append_cairo(&arrow_rect);
                    cr.set_color(palette.get(PaletteColor::Between, color_modification));
                    draw_double_arrow(&cr, &arrow_rect, layout.tile_size / 5.0).unwrap();
                    drop(cr);
                    snapshot.restore();
                }
                Rule::Open(..) => {}
            }

            if self.excluded.get() {
                let cr = snapshot.append_cairo(&bounds);
                cr.set_color(palette.get(PaletteColor::Border, ColorModifcation::Normal));
                cr.set_line_cap(cairo::LineCap::Round);
                cr.set_line_width(3.0);
                cr.move_to(3.0, 3.0);
                cr.line_to(f64::from(width) - 3.0, f64::from(height) - 3.0);
                cr.move_to(f64::from(width) - 3.0, 3.0);
                cr.line_to(3.0, f64::from(height) - 3.0);
                cr.stroke().unwrap();
            }

            if widget.has_focus() {
                draw_border(
                    snapshot,
                    &bounds,
                    palette.get(PaletteColor::Selection, ColorModifcation::Normal),
                    2.0,
                );
            }
        }
    }
}

glib::wrapper! {
    pub struct PuzzleRule(ObjectSubclass<imp::PuzzleRule>)
        @extends gtk::Widget,
        @implements gtk::ConstraintTarget, gtk::Buildable, gtk::Accessible;
}

impl Default for PuzzleRule {
    fn default() -> Self {
        glib::Object::builder().build()
    }
}

impl PuzzleRule {
    pub fn new(rule: Rule) -> Self {
        let puzzle_rule = Self::default();
        puzzle_rule.set_rule(rule);
        puzzle_rule
    }

    pub fn set_rule(&self, rule: Rule) {
        self.imp().rule.set(Some(rule));
        self.queue_draw();
    }

    pub fn set_paused(&self, paused: bool) {
        self.imp().paused.set(paused);
        self.set_can_focus(!paused);
        self.queue_draw();
    }

    fn toggle_excluded(&self) {
        self.imp().excluded.set(!self.imp().excluded.get());
        self.queue_draw();
    }
}
