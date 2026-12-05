use gpui_kit::{IntoElement, ParentElement, RenderOnce, Styled, base::StyledExt, div};
use hamlet_protocol::Message;

#[derive(IntoElement)]
pub struct ChannelMessage {
    message: Message,
}

impl ChannelMessage {
    pub fn new(message: Message) -> Self {
        Self { message }
    }
}

impl RenderOnce for ChannelMessage {
    fn render(
        self,
        _window: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::App,
    ) -> impl gpui_kit::prelude::IntoElement {
        div().flex().flex_row().children([
            div()
                .min_w_48()
                .debug_green()
                .child(self.message.author.display_name),
            // div().child(self.message.created_at.to_string()),
            div().child(self.message.text.clone()),
        ])
    }
}
