use std::collections::HashMap;

use gpui_kit::Render;
use gpui_kit::*;
use hamlet_protocol::{Channel, Message};

pub struct ChannelView {
    messages: Entity<HashMap<String, Vec<Message>>>,
    channel_id: String,
}

impl ChannelView {
    pub fn new(messages: Entity<HashMap<String, Vec<Message>>>, channel_id: String) -> Self {
        ChannelView {
            messages,
            channel_id,
        }
    }
}

impl Render for ChannelView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all_messages = self.messages.read(cx);
        if let Some(chan_messages) = all_messages.get(&self.channel_id) {
            div().children(chan_messages.iter().map(|item| {
                div().child(format!(
                    "{} ({}): {}",
                    item.author.display_name,
                    item.created_at,
                    item.text.clone()
                ))
            }))
        } else {
            div().child("No messages for channel")
        }
    }
}
