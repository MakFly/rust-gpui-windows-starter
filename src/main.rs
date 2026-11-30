use gpui::{
    Application, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};

struct StarterView;

impl Render for StarterView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x172025))
            .text_color(rgb(0xf2f6f4))
            .text_xl()
            .child("GPUI is running")
    }
}

fn main() {
    Application::new().run(|cx| {
        let bounds = Bounds::centered(None, size(px(480.0), px(280.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| StarterView),
        )
        .expect("could not open the GPUI window");
        cx.activate(true);
    });
}
