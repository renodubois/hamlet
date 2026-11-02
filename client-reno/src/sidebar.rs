use gpui_kit::Render;
use gpui_kit::*;
use hamlet_protocol::Channel;

pub struct Sidebar {
    channels: Entity<Vec<Channel>>,
}

impl Sidebar {
    pub fn new(channels: Entity<Vec<Channel>>) -> Self {
        Sidebar { channels }
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().children(
            self.channels
                .read(cx)
                .iter()
                .map(|item| div().child(item.name.clone())),
        )
    }
}
