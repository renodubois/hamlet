use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;
use hamlet_protocol::Channel;

use crate::api::Api;
use crate::login::{Login, LoginSubmitted};
use crate::sidebar::Sidebar;
use crate::tokio_bridge::Tokio;

mod api;
mod login;
mod sidebar;
mod tokio_bridge;

struct HamletWrapper {
    login: Entity<Login>,
    _login_subscription: Subscription,

    hamlet: Option<Entity<Hamlet>>,
}

impl HamletWrapper {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let login = cx.new(|cx| Login::new(window, cx));
        let login_subscription = cx.subscribe(&login, HamletWrapper::handle_login_submitted);
        HamletWrapper {
            login,
            _login_subscription: login_subscription,
            hamlet: None,
        }
    }

    fn handle_login_submitted(
        _this: &mut HamletWrapper,
        _login: Entity<Login>,
        submitted: &LoginSubmitted,
        cx: &mut Context<'_, Self>,
    ) {
        let username = submitted.username.clone();
        let password = submitted.password.clone();
        let server_url = submitted.server_url.clone();
        let login_url = server_url.clone();

        let request = Tokio::spawn(cx, async move {
            api::Api::login(&login_url, &username, &password).await
        });

        cx.spawn(async move |this, cx| match request.await {
            Ok(Some(res)) => {
                let _ = this.update(cx, |this, cx| {
                    let api = Api::new(server_url.clone(), res.access_token);
                    this.hamlet = Some(cx.new(|cx| Hamlet::new(cx, api)));
                    cx.notify();
                });
            }
            Ok(None) => panic!("login failed."),
            Err(err) => panic!("login request failed: {}", err),
        })
        .detach();
        println!("Form got submitted!");
    }
}

impl Render for HamletWrapper {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(hamlet) = self.hamlet.clone() {
            div().child(hamlet.clone())
        } else {
            div().child(self.login.clone())
        }
    }
}

// The `Hamlet` struct contains most of the functionality of the app once you're logged in.
struct Hamlet {
    api: Api,

    // Data
    channels: Option<Entity<Vec<Channel>>>,

    // Child entities
    sidebar: Option<Entity<Sidebar>>,
}

impl Hamlet {
    fn new(cx: &mut Context<Self>, api: Api) -> Self {
        let request_api = api.clone();
        let request = Tokio::spawn(cx, async move { request_api.get_channels().await });
        cx.spawn(async |this, cx| match request.await {
            Ok(res) => match res {
                Ok(channels) => this.update(cx, |this, cx| {
                    let channels_entity = cx.new(|_| channels.items);
                    this.channels = Some(channels_entity.clone());

                    this.sidebar = Some(cx.new(|_cx| Sidebar::new(channels_entity)));

                    cx.notify();
                }),
                Err(err) => panic!("error during channel retrieval: {:?}", err),
            },
            Err(err) => panic!("error executing: {:?}", err),
        })
        .detach();

        Hamlet {
            api,
            channels: None,
            sidebar: None,
        }
    }
}

impl Render for Hamlet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(sidebar) = &self.sidebar {
            div().child(sidebar.clone()).child("Hello hamlet!")
        } else {
            div().child("Loading...")
        }
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        gpui_kit::init(cx);
        tokio_bridge::init(cx);

        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| HamletWrapper::new(window, cx))
        })
        .expect("Failed to open window");
    });
}
