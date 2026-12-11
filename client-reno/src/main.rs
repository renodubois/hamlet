use std::collections::HashMap;

use ::gpui::App;
use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::*;
use hamlet_protocol::{Channel, Message};

use crate::api::Api;
use crate::channel_view::ChannelView;
use crate::composer::Composer;
use crate::login::{Login, LoginSubmitted};
use crate::sidebar::Sidebar;
use crate::tokio_bridge::Tokio;

mod api;
mod channel_message;
mod channel_view;
mod composer;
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
        let login_subscription =
            cx.subscribe_in(&login, window, HamletWrapper::handle_login_submitted);
        HamletWrapper {
            login,
            _login_subscription: login_subscription,
            hamlet: None,
        }
    }

    fn handle_login_submitted(
        _this: &mut HamletWrapper,
        _login: &Entity<Login>,
        submitted: &LoginSubmitted,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let username = submitted.username.clone();
        let password = submitted.password.clone();
        let server_url = submitted.server_url.clone();
        let login_url = server_url.clone();

        let request = Tokio::spawn(cx, async move {
            api::Api::login(&login_url, &username, &password).await
        });

        cx.spawn_in(window, async move |this, cx| match request.await {
            Ok(Some(res)) => {
                let _ = this.update_in(cx, |this, window, cx| {
                    let api = Api::new(server_url.clone(), res.access_token);
                    this.hamlet = Some(cx.new(|cx| Hamlet::new(window, cx, api)));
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
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut wrapper = div().h_full();
        if let Some(hamlet) = self.hamlet.clone() {
            wrapper = wrapper.child(hamlet.clone());
        } else {
            wrapper = wrapper.child(self.login.clone());
        }

        wrapper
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
    composer: Entity<Composer>,
}

impl Hamlet {
    fn new(window: &mut Window, cx: &mut Context<Self>, api: Api) -> Self {
        let request_api = api.clone();
        let get_channel_request = Tokio::spawn(cx, async move { request_api.get_channels().await });

        cx.spawn_in(window, async move |this, cx| {
            match get_channel_request.await {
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
                            ChannelView::new(this.messages.clone(), this.current_channel.clone())
                        }));

                        this.sidebar = Some(cx.new(|_cx| {
                            Sidebar::new(channels_entity, this.current_channel.clone())
                        }));

                        cx.notify();
                    }),
                    Err(err) => panic!("error during channel retrieval: {:?}", err),
                },
                Err(err) => panic!("error executing: {:?}", err),
            }
        })
        .detach();

        let messages = cx.new(|_cx| HashMap::new());

        let message_state = cx.new(|cx| InputState::new(window, cx));

        cx.subscribe_in(&message_state, window);

        Hamlet {
            api,
            channels: None,
            messages,
            current_channel: cx.new(|_cx| None),
            sidebar: None,
            channel_view: None,
            composer: cx.new(|cx| Composer::new(message_state)),
        }
    }

    fn handle_send_message(
        this: &mut Hamlet,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let request = Tokio::spawn(cx, async move {
            this.api
                .send_message(
                    this.current_channel.read(cx).unwrap(),
                    &input.read(cx).value(),
                )
                .await
        });

        cx.spawn_in(window, async move |this, cx| match request.await {
            Ok(Ok(res)) => {
                println!("message sent!")
            }
            Ok(Err(err)) => panic!("message request failed: {}", err),
            Err(err) => panic!("message req failed: {}", err),
        })
        .detach();
        println!("Form got submitted!");
    }
}

impl Render for Hamlet {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(sidebar) = &self.sidebar {
            let mut elem = div()
                .child(div().child(sidebar.clone()).min_w(relative(0.1)))
                .h_full();

            let mut main = div().flex().flex_col().size_full();

            if let Some(channel_view) = self.channel_view.clone() {
                main = main.child(div().child(channel_view).flex_1());
            }

            main = main.child(self.composer.clone());
            elem = elem.child(main);

            elem.flex()
        } else {
            div().child("Loading...")
        }
    }
}

fn setup_devtools(cx: &mut App) {
    gpui_devtools::init(cx);
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        gpui_kit::init(cx);
        tokio_bridge::init(cx);
        setup_devtools(cx);

        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| HamletWrapper::new(window, cx))
        })
        .expect("Failed to open window");
    });
}
