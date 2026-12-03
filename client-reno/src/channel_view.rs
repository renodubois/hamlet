use std::collections::HashMap;

use gpui_kit::Render;
use gpui_kit::*;
use hamlet_protocol::{Channel, Message};

pub struct ChannelView {
    messages: Entity<HashMap<String, Vec<Message>>>,
    current_channel: Entity<Option<String>>,
}

impl ChannelView {
    pub fn new(
        messages: Entity<HashMap<String, Vec<Message>>>,
        current_channel: Entity<Option<String>>,
    ) -> Self {
        ChannelView {
            messages,
            current_channel,
        }
    }
}

impl Render for ChannelView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all_messages = self.messages.read(cx);
        let current_channel = self.current_channel.read(cx);
        if let Some(chan) = current_channel
            && let Some(chan_messages) = all_messages.get(chan)
        {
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
