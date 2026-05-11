use einstein_puzzle::rules::Thing;
use einstein_visuals::palette::{Color, ColorModifcation, PaletteColor, default_palette};
use gtk::{cairo, gdk, graphene, gsk, pango, prelude::*};

pub trait ContextExt {
    fn set_color(&self, color: &Color);
}

impl ContextExt for cairo::Context {
    #[inline]
    fn set_color(&self, color: &Color) {
        self.set_source_rgb(color.red as f64, color.green as f64, color.blue as f64);
    }
}

fn color_to_rgba(color: &Color) -> gdk::RGBA {
    gdk::RGBA::new(color.red, color.green, color.blue, 1.0)
}

pub fn draw_border(
    snapshot: &gtk::Snapshot,
    rect: &graphene::Rect,
    border_color: &Color,
    border_width: f32,
) {
    let border_color = color_to_rgba(border_color);
    let outline = gsk::RoundedRect::from_rect(*rect, 0.0);
    snapshot.append_border(
        &outline,
        &[border_width, border_width, border_width, border_width],
        &[border_color, border_color, border_color, border_color],
    );
}

pub fn draw_rect(
    snapshot: &gtk::Snapshot,
    rect: &graphene::Rect,
    fill_color: &Color,
    border_color: &Color,
) {
    snapshot.append_color(&color_to_rgba(fill_color), rect);
    draw_border(snapshot, rect, border_color, 1.0);
}

pub fn draw_tile(
    widget: &gtk::Widget,
    snapshot: &gtk::Snapshot,
    rect: &graphene::Rect,
    thing: Thing,
    fg_modification: ColorModifcation,
    bg_modification: ColorModifcation,
) {
    let bg_color = default_palette().get(PaletteColor::for_kind(thing.row), bg_modification);
    let stroke_color = default_palette().get(PaletteColor::Stroke, fg_modification);
    draw_rect(snapshot, rect, bg_color, stroke_color);
    centered_text(widget, snapshot, &thing.to_string(), rect, stroke_color);
}

pub fn centered_text(
    widget: &gtk::Widget,
    snapshot: &gtk::Snapshot,
    text: &str,
    rect: &graphene::Rect,
    color: &Color,
) {
    let width = rect.width() as i32;
    let height = rect.height() as i32;

    let pango_context = widget.pango_context();

    let mut font = pango::FontDescription::new();
    font.set_size(height * pango::SCALE / 2);

    let layout = pango::Layout::new(&pango_context);
    layout.set_text(text);
    layout.set_width(width * pango::SCALE);
    layout.set_height(height * pango::SCALE);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_font_description(Some(&font));

    let (_ink, logical) = layout.extents();

    snapshot.save();
    snapshot.translate(&graphene::Point::new(
        rect.x(),
        rect.y() + ((height - logical.height() / pango::SCALE) / 2) as f32,
    ));
    snapshot.append_layout(&layout, &color_to_rgba(color));
    snapshot.restore();
}

pub fn draw_double_arrow(
    cr: &cairo::Context,
    rect: &graphene::Rect,
    arrow_len: f32,
) -> Result<(), cairo::Error> {
    cr.set_line_width(3.0);
    cr.set_line_join(cairo::LineJoin::Miter);

    let left = f64::from(rect.x() + rect.width() * 0.05);
    let right = f64::from(rect.x() + rect.width() * 0.95);
    let y = f64::from(rect.y() + rect.height() / 2.0);

    cr.move_to(left, y);
    cr.line_to(right, y);
    cr.stroke()?;

    let arrow_angle = 0.5;
    let ax = f64::from(arrow_len * f32::cos(arrow_angle));
    let ay = f64::from(arrow_len * f32::sin(arrow_angle));

    cr.move_to(left + ax, y - ay);
    cr.line_to(left, y);
    cr.line_to(left + ax, y + ay);
    cr.stroke()?;

    cr.move_to(right - ax, y - ay);
    cr.line_to(right, y);
    cr.line_to(right - ax, y + ay);
    cr.stroke()?;

    Ok(())
}
