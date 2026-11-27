use gpui_kit::*;

struct Hola;

impl Render for Hola {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(rgb(0x121915)).text_color(rgb(0xffffff)).child("Todo")
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        let _ = gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hola));
    });
}
