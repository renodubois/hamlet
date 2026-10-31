use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;

use crate::login::Login;

mod login;

struct Hamlet {
    login: Entity<Login>
}

impl Hamlet {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Hamlet { login: cx.new(|cx| Login::new(window, cx)) }
    }
}

impl Render for Hamlet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(self.login.clone())
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);

            open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| Hamlet::new(window, cx))
            })
            .expect("Failed to open window");
        });
}
