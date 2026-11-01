use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;

use crate::login::{Login, LoginSubmitted};
use crate::tokio_bridge::Tokio;

mod api;
mod login;
mod tokio_bridge;

struct Hamlet {
    login: Entity<Login>,
    _login_subscription: Subscription,
}

impl Hamlet {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let login = cx.new(|cx| Login::new(window, cx));
        let login_subscription = cx.subscribe(&login, Hamlet::handle_login_submitted);
        Hamlet {
            login,
            _login_subscription: login_subscription,
        }
    }

    fn handle_login_submitted(
        _this: &mut Hamlet,
        _login: Entity<Login>,
        submitted: &LoginSubmitted,
        cx: &mut Context<'_, Self>,
    ) {
        let username = submitted.username.clone();
        let password = submitted.password.clone();
        let server_url = submitted.server_url.clone();

        Tokio::spawn(cx, async move {
            api::Api::login(&server_url, &username, &password).await
        })
        .detach();
        println!("Form got submitted!");
    }
}

impl Render for Hamlet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child(self.login.clone())
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        gpui_kit::init(cx);
        tokio_bridge::init(cx);

        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Hamlet::new(window, cx))
        })
        .expect("Failed to open window");
    });
}
