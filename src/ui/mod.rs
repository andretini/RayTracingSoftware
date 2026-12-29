use crate::objects::sphere::Sphere;
use crate::raytracer::RayTracerCommand;
use crate::vec3::{Point, Vec3};
use shrimp_core::common::color::Color;
use shrimp_core::ui::layouts::flexible::{FlexDirection, Justify};
use shrimp_core::ui::widgets::box_widget::BoxWidget;
use shrimp_core::ui::widgets::button_widget::ButtonWidget;
use shrimp_core::ui::widgets::text_widget::TextWidget;
use shrimp_core::ui::widgets::{CustomWidget, WidgetCtx};
use std::cell::RefCell;
use std::rc::Rc;
use shrimp_core::ui::layouts::ParentData;

pub fn ui(ctx: &mut WidgetCtx, commands: Rc<RefCell<Vec<RayTracerCommand>>>) {
    BoxWidget::new()
        .size(200.0, 900.0)
        .color(Color::new_rgb(0.5, 0.5, 0.5))
        .padding(10.0)
        .radius(10.0)
        .direction(FlexDirection::Column)
        .justify(Justify::Start)
        .gap(30.0)
        .with_children(ctx, |ctx| {
            AddSphereWidget::new(ctx, commands.clone()).mount(ctx);
        });
}

pub struct AddSphereWidget {
    pub pos: Vec3,
    pub radius: f32,

    pub commands: Rc<RefCell<Vec<RayTracerCommand>>>,
}

impl AddSphereWidget {
    pub fn new(ctx: &mut WidgetCtx, commands: Rc<RefCell<Vec<RayTracerCommand>>>) -> Self {
        Self {
            pos: Vec3::ZERO,
            radius: 0.0,

            commands,
        }
    }
}

impl CustomWidget for AddSphereWidget {
    fn on_mount(&mut self, ctx: &mut WidgetCtx<'_>) {
        TextWidget::new("Add Sphere").mount(ctx);

        TextWidget::new("X: ").mount(ctx);
        BoxWidget::new()
            .direction(FlexDirection::Row)
            .height(50.0)
            .radius(20.0)
            .fill_width()
            .color(Color::new_rgb(0.3, 0.4, 0.8))
            .with_children(ctx, |ctx| {
                let text = ButtonWidget::new(self.pos.x.to_string()).color(Color::new_rgb(0.3, 0.4, 0.3))
                    .parent_data(ParentData::Flex{grow: 1.0, shrink: 0.0})
                    .mount(ctx);

                ButtonWidget::new("+").color(Color::new_rgb(0.3, 0.4, 0.3)).fill_width()
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.pos.x += 0.1;

                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.pos.x);
                        }
                    }))
                    .parent_data(ParentData::Flex{grow: 1.0, shrink: 0.0})
                    .mount(ctx);

                ButtonWidget::new("-").color(Color::new_rgb(0.3, 0.4, 0.3))
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.pos.x -= 0.1;

                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.pos.x);
                        }
                    }))
                    .parent_data(ParentData::Flex{grow: 1.0, shrink: 0.0})
                    .mount(ctx);
            });

        TextWidget::new("Y: ").mount(ctx);
        BoxWidget::new()
            .direction(FlexDirection::Row)
            .height(50.0)
            .radius(20.0)
            .fill_width()
            .color(Color::new_rgb(0.3, 0.4, 0.8))
            .with_children(ctx, |ctx| {
                let text = ButtonWidget::new(self.pos.y.to_string()).color(Color::new_rgb(0.3, 0.4, 0.3)).mount(ctx);

                ButtonWidget::new("+").color(Color::new_rgb(0.3, 0.4, 0.3))
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.pos.y += 0.1;

                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.pos.y);
                        }
                    }))
                    .mount(ctx);

                ButtonWidget::new("-").color(Color::new_rgb(0.3, 0.4, 0.3))
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.pos.y -= 0.1;

                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.pos.y);
                        }
                    }))
                    .mount(ctx);
            });

        TextWidget::new("Z: ").mount(ctx);
        BoxWidget::new()
            .direction(FlexDirection::Row)
            .height(50.0)
            .radius(20.0)
            .fill_width()
            .color(Color::new_rgb(0.3, 0.4, 0.8))
            .with_children(ctx, |ctx| {
                let text = ButtonWidget::new(self.pos.z.to_string()).color(Color::new_rgb(0.3, 0.4, 0.3)).mount(ctx);

                ButtonWidget::new("+").color(Color::new_rgb(0.3, 0.4, 0.3))
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.pos.z += 0.1;

                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.pos.z);
                        }
                    }))
                    .mount(ctx);

                ButtonWidget::new("-").color(Color::new_rgb(0.3, 0.4, 0.3))
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.pos.z -= 0.1;

                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.pos.z);
                        }
                    }))
                    .mount(ctx);
            });

        TextWidget::new("radius: ").mount(ctx);
        BoxWidget::new()
            .direction(FlexDirection::Row)
            .height(50.0)
            .radius(20.0)
            .fill_width()
            .color(Color::new_rgb(0.3, 0.4, 0.8))
            .with_children(ctx, |ctx| {
                let text = ButtonWidget::new(self.radius.to_string()).color(Color::new_rgb(0.3, 0.4, 0.3)).mount(ctx);

                ButtonWidget::new("+").color(Color::new_rgb(0.3, 0.4, 0.3))
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.radius += 0.1;

                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.radius);
                        }
                    }))
                    .mount(ctx);


                ButtonWidget::new("-").color(Color::new_rgb(0.3, 0.4, 0.3))
                    .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                        w.radius -= 0.1;
                        if let Some(mut t) = text.get_mut(ctx) {
                            t.text = format!("{:.2}", w.radius);
                        }
                    }))
                    .mount(ctx);
            });

        let commands = self.commands.clone();
        ButtonWidget::new("Add")
            .height(60.0)
            .fill_width()
            .color(Color::new_rgb(0.3, 0.4, 0.5))
            .radius(5.0)
            .on_click(ctx.listener(move |w: &mut AddSphereWidget, b, ctx| {
                commands
                    .borrow_mut()
                    .push(RayTracerCommand::add_object(Sphere::new(
                        w.pos,
                        w.radius as f64,
                    )));
            })).mount(ctx);
    }
}
