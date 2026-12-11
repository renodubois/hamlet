use gpui::{AppContext, Context, Entity, Styled, Window};
use gpui_kit::{
    ParentElement, Render,
    base::input::{InputEvent, InputState},
    component::{Sizable, input::Input},
    div,
};

pub struct Composer {
    message_state: Entity<InputState>,
}

impl Composer {
    pub fn new(message_state: Entity<InputState>) -> Self {
        Composer { message_state }
    }
}

impl Render for Composer {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        div()
            .w_full()
            .p_2()
            .child(Input::new(&self.message_state).w_full().large().p_3())
    }
}
