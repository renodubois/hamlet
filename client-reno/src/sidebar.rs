use gpui_kit::Render;
use gpui_kit::base::StyledExt;
use gpui_kit::*;
use hamlet_protocol::Channel;

pub struct Sidebar {
    channels: Entity<Vec<Channel>>,
    current_channel: Entity<Option<String>>,
}

impl Sidebar {
    pub fn new(channels: Entity<Vec<Channel>>, current_channel: Entity<Option<String>>) -> Self {
        Sidebar {
            channels,
            current_channel,
        }
    }
}

impl Render for Sidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current_channel = self.current_channel.read(cx);
        div().children(self.channels.read(cx).iter().map(|item| {
            let elem = div().child(item.name.clone());
            if let Some(id) = current_channel
                && *id == item.id
            {
                // this needs to be actual styling at some point
                elem.debug_green()
            } else {
                elem
            }
        }))
    }
}
