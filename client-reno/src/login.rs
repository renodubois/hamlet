use gpui_kit::component::{
    input::{Input, InputState},
    *,
};
use gpui_kit::*;

pub struct Login {
    username_state: Entity<InputState>,
    password_state: Entity<InputState>,
}

impl Login {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Login {
            username_state: cx.new(|cx| InputState::new(window, cx).placeholder("Username")),
            password_state: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Password")
                    .masked(true)
            }),
        }
    }
}

impl Render for Login {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .p_5()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            // TODO(reno): Labels
            .child(Input::new(&self.username_state))
            .child(Input::new(&self.password_state))
    }
}
