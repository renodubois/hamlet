use gpui_kit::Render;
use gpui_kit::base::StyledExt;
use gpui_kit::component::button::Button;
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
        let selected = self.current_channel.read(cx);
        div().children(self.channels.read(cx).iter().map(|item| {
            let channel_id = item.id.clone();
            let current_channel = self.current_channel.clone();
            // todo(reno): I don't quite fully understand as_deref
            let is_selected = selected.as_deref() == Some(channel_id.as_str());
            let elem = Button::new(format!("chan-{}", item.id.clone()))
                .label(item.name.clone())
                .on_click(move |_event, _window, app| {
                    // note(reno): write does `cx.notify` also. i'm surprised that app is a valid context here!
                    current_channel.write(app, Some(channel_id.clone()));
                });
            if is_selected {
                // this needs to be actual styling at some point
                elem.debug_green()
            } else {
                elem
            }
        }))
    }
}
