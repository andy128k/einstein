use gtk::graphene;

pub trait RectExt {
    fn relative(&self) -> (graphene::Point, graphene::Rect);
}

impl RectExt for graphene::Rect {
    fn relative(&self) -> (graphene::Point, graphene::Rect) {
        let normalized = self.normalize_r();
        (
            normalized.top_left(),
            graphene::Rect::new(0.0, 0.0, normalized.width(), normalized.height()),
        )
    }
}
