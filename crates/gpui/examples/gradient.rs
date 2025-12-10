use gpui::{
    App, Application, Bounds, ColorSpace, Context, KeyBinding, Render, Window, WindowBounds,
    WindowOptions, actions, div, linear_color_stop, linear_gradient, prelude::*, px, rgb, size,
};

actions!(gradient, [Quit]);

struct GradientViewer {
    color_space: ColorSpace,
}

impl GradientViewer {
    fn new() -> Self {
        Self {
            color_space: ColorSpace::default(),
        }
    }
}

impl Render for GradientViewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let color_space = self.color_space;

        // #F3F4F6 color
        let gray_f3f4f6 = rgb(0xF3F4F6);

        div()
            .bg(gpui::white())
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .justify_between()
                    .items_center()
                    .child("Gradient Examples (Cmd+Q to quit)")
                    .child(
                        div().flex().gap_2().items_center().child(
                            div()
                                .id("method")
                                .flex()
                                .px_3()
                                .py_1()
                                .text_sm()
                                .bg(gpui::black())
                                .text_color(gpui::white())
                                .rounded_md()
                                .child(format!("{}", color_space))
                                .active(|this| this.opacity(0.8))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.color_space = match this.color_space {
                                        ColorSpace::Oklab => ColorSpace::Srgb,
                                        ColorSpace::Srgb => ColorSpace::Oklab,
                                    };
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            // Gradient 1: #F3F4F6 from 100% to 0% opacity (fade out effect)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .rounded_xl()
                            .border_1()
                            .border_color(rgb(0xE5E7EB))
                            .bg(linear_gradient(
                                180.,
                                linear_color_stop(gray_f3f4f6, 0.),
                                linear_color_stop(gpui::transparent_white(), 1.),
                            ))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child("#F3F4F6 → Transparent"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .rounded_xl()
                            .border_1()
                            .border_color(rgb(0xE5E7EB))
                            .bg(linear_gradient(
                                0.,
                                linear_color_stop(gray_f3f4f6, 0.),
                                linear_color_stop(gpui::transparent_white(), 1.),
                            ))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child("Transparent → #F3F4F6"),
                    ),
            )
            // Gradient 2: #CCC from 100% to 0% (top to bottom fade)
            .child(
                div()
                    .flex_1()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(0xE5E7EB))
                    .bg(linear_gradient(
                        180.,                                             // 180° = top to bottom
                        linear_color_stop(rgb(0xCCCCCC), 0.),             // Top: #CCC fully opaque
                        linear_color_stop(gpui::transparent_white(), 1.), // Bottom: fully transparent
                    ))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child("#CCC 100% → 0% (Top→Bottom)"),
            )
            // Gradient 3: Red to Blue (45 degrees)
            .child(
                div()
                    .flex_1()
                    .rounded_xl()
                    .bg(linear_gradient(
                        45.,
                        linear_color_stop(gpui::red(), 0.),
                        linear_color_stop(gpui::blue(), 1.),
                    )
                    .color_space(color_space))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(gpui::white())
                    .child("Red → Blue (45°)"),
            )
            // Gradient 3: Green to Yellow (horizontal)
            .child(
                div()
                    .flex_1()
                    .rounded_xl()
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(gpui::green(), 0.),
                        linear_color_stop(gpui::yellow(), 1.),
                    )
                    .color_space(color_space))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(gpui::white())
                    .child("Green → Yellow (90°)"),
            )
            // Gradient 4: Purple to Orange (vertical)
            .child(
                div()
                    .flex_1()
                    .rounded_xl()
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgb(0x8B5CF6), 0.), // Purple
                        linear_color_stop(rgb(0xF97316), 1.), // Orange
                    )
                    .color_space(color_space))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(gpui::white())
                    .child("Purple → Orange (180°)"),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);

        let bounds = Bounds::centered(None, size(px(600.), px(500.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                focus: true,
                ..Default::default()
            },
            |_, cx| cx.new(|_| GradientViewer::new()),
        )
        .unwrap();
        cx.activate(true);
    });
}
