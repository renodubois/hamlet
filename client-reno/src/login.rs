use gpui_kit::component::{
    button::{Button, ButtonVariants},
    form::{field, v_form},
    input::{Input, InputState},
    *,
};
use gpui_kit::*;

pub struct Login {
    server_url_state: Entity<InputState>,
    username_state: Entity<InputState>,
    password_state: Entity<InputState>,
}

pub struct LoginSubmitted {
    pub server_url: SharedString,
    pub username: SharedString,
    pub password: SharedString,
}

impl Login {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Login {
            server_url_state: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Server URL")
                    .default_value("http://127.0.0.1:8081")
            }),
            username_state: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Username")
                    .default_value("baipas")
            }),
            password_state: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Password")
                    .masked(true)
                    .default_value("password")
            }),
        }
    }

    // TODO(reno): Pressing 'enter' while in one of the form fields should submit the form
    fn submit(&mut self, cx: &mut Context<Self>) {
        let server_url = self.server_url_state.read(cx).value();
        let username = self.username_state.read(cx).value();
        let password = self.password_state.read(cx).value();

        if server_url.is_empty() || username.is_empty() || password.is_empty() {
            // TODO(reno): Actual form validation that shows in the GUI
            println!("Missing required fields");
            return;
        }

        // TODO(reno): Show a loading overlay as this fires
        cx.emit(LoginSubmitted {
            server_url,
            username,
            password,
        });
    }
}

impl EventEmitter<LoginSubmitted> for Login {}

impl Render for Login {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_form()
            .p_5()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            .child(
                field()
                    .label("Server URL")
                    .child(Input::new(&self.server_url_state))
                    .required(true),
            )
            .child(
                field()
                    .label("Username")
                    .child(Input::new(&self.username_state))
                    .required(true),
            )
            .child(
                field()
                    .label("Password")
                    .child(Input::new(&self.password_state))
                    .required(true),
            )
            .footer(
                Button::new("submit")
                    .primary()
                    .label("Login")
                    .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
            )
    }
}
