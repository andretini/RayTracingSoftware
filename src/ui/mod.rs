use shrimp_core::common::color::Color;
use shrimp_core::ui::widgets::{CustomWidget, WidgetCtx};
use shrimp_core::ui::widgets::box_widget::BoxWidget;

pub fn ui(ctx: &mut WidgetCtx) {
    BoxWidget::new()
        .size(300.0, 800.0)
        .color(Color::BLUE)
        .on_click(|b, _ctx| {
            b.set_color(b.color.with_alpha(0.8));
            dbg!("clicked");
        })
        .mount(ctx);
}
