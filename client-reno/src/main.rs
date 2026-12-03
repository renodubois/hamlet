use std::collections::HashMap;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;
use hamlet_protocol::{Channel, Message};

use crate::api::Api;
use crate::channel_view::ChannelView;
use crate::login::{Login, LoginSubmitted};
use crate::sidebar::Sidebar;
use crate::tokio_bridge::Tokio;

mod api;
mod channel_view;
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
    messages: Entity<HashMap<String, Vec<Message>>>,
    current_channel: Entity<Option<String>>,

    // Child entities
    sidebar: Option<Entity<Sidebar>>,
    channel_view: Option<Entity<ChannelView>>,
}

impl Hamlet {
    fn new(cx: &mut Context<Self>, api: Api) -> Self {
        let request_api = api.clone();
        let get_channel_request = Tokio::spawn(cx, async move { request_api.get_channels().await });

        cx.spawn(async move |this, cx| match get_channel_request.await {
            Ok(res) => match res {
                Ok(channels) => this.update(cx, |this, cx| {
                    match &channels.items.first() {
                        Some(first_chan) => this.current_channel.update(cx, |this, cx| {
                            *this = Some(first_chan.id.clone());
                            cx.notify();
                        }),
                        None => panic!("No first channel found - unexpected"),
                    };
                    for chan in &channels.items {
                        let request_api = this.api.clone();
                        let channel_id = chan.id.clone();
                        // TODO(reno): making a second clone here feels not great, but it's the best way I can think to avoid borrow problems right now
                        let another_id = chan.id.clone();
                        let get_channel_messages_request = Tokio::spawn(cx, async move {
                            request_api.clone().get_channel_messages(channel_id).await
                        });
                        cx.spawn(async |this, cx| match get_channel_messages_request.await {
                            Ok(res) => match res {
                                Ok(messages) => this.update(cx, |this, cx| {
                                    this.messages.update(cx, |this, _cx| {
                                        // TODO(reno): this always overwrites, maybe not ideal?
                                        this.insert(another_id, messages.items.clone())
                                    })
                                }),
                                Err(err) => panic!("error decoding messages: {:?}", err),
                            },
                            Err(err) => panic!("error during message request: {:?}", err),
                        })
                        .detach();
                    }

                    let channels_entity = cx.new(|_| channels.items);
                    this.channels = Some(channels_entity.clone());

                    this.channel_view = Some(cx.new(|_cx| {
                        ChannelView::new(this.messages.clone(), "371962312816890".to_string())
                    }));

                    this.sidebar =
                        Some(cx.new(|_cx| {
                            Sidebar::new(channels_entity, this.current_channel.clone())
                        }));

                    cx.notify();
                }),
                Err(err) => panic!("error during channel retrieval: {:?}", err),
            },
            Err(err) => panic!("error executing: {:?}", err),
        })
        .detach();

        let messages = cx.new(|_cx| HashMap::new());

        Hamlet {
            api,
            channels: None,
            messages,
            current_channel: cx.new(|_cx| None),
            sidebar: None,
            channel_view: None,
        }
    }
}

impl Render for Hamlet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(sidebar) = &self.sidebar {
            let mut elem = div()
                .child(sidebar.clone())
                .child("Hello hamlet!")
                .child(format!(
                    "active channel: {:?}",
                    self.current_channel.read(cx)
                ));

            if let Some(channel_view) = self.channel_view.clone() {
                elem = elem.child(channel_view);
            }

            elem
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
