use std::cell::RefCell;
use std::rc::Rc;
use shrimp_core::common::color::Color;
use shrimp_core::ui::widgets::{CustomWidget, WidgetCtx};
use shrimp_core::ui::widgets::box_widget::BoxWidget;
use shrimp_core::ui::widgets::text_widget::TextWidget;
use crate::objects::sphere::Sphere;
use crate::raytracer::RayTracerCommand;
use crate::vec3::Point;

pub fn ui(ctx: &mut WidgetCtx, commands: Rc<RefCell<Vec<RayTracerCommand>>>) {
    BoxWidget::new()
        .size(200.0, 900.0)
        .color(Color::new_rgb(0.5, 0.5, 0.5))
        .padding(10.0)
        .radius(10.0)
        .with_children(ctx, |ctx| {
            BoxWidget::new()
                .size(180.0, 50.0)
                .color(Color::new_rgb(0.3, 0.4, 0.8))
                .radius(20.0)
                .on_click(move |b, c| {
                    commands.borrow_mut().push(
                        RayTracerCommand::add_object(Sphere::new(Point::new(1.0, 0.0, -3.0), 2.0))
                    );
                })
                .with_children(ctx, |ctx| {
                    TextWidget::new("Teste").color(Color::new_rgb(0.9, 0.9, 0.9)).mount(ctx);
                });
        });
}
