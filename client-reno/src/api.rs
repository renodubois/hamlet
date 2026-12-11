use std::collections::HashMap;

use gpui_kit::SharedString;
use hamlet_protocol::{AuthResponse, ChannelList, History, Message};
use reqwest::{
    Client,
    header::{HeaderMap, HeaderValue},
};

#[derive(Clone)]
pub struct Api {
    url: SharedString,
    client: Client,
}

impl Api {
    // TODO(reno): I should really make this return a `Result` and handle the errors further up
    // the chain instead of just panicking.
    pub async fn login(url: &str, username: &str, password: &str) -> Option<AuthResponse> {
        // make the request to the server
        let client = reqwest::Client::new();
        let mut body = HashMap::new();
        body.insert("username", username);
        body.insert("password", password);

        match client
            .post(format!("{}/api/v1/auth/login", url))
            .json(&body)
            .send()
            .await
        {
            Ok(res) => {
                println!("login worked! {:?}", res);
                match res.json::<AuthResponse>().await {
                    Ok(body) => Some(body),
                    Err(err) => panic!("failure deserializing json body: {}", err),
                }
            }
            Err(err) => panic!("failure logging in: {}", err),
        }
    }

    pub fn new(url: SharedString, access_token: String) -> Self {
        // TODO(reno): need to clean up the unwraps in this function
        let bearer_token =
            HeaderValue::from_str(format!("Bearer {}", access_token).as_str()).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert("Authorization", bearer_token);
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .unwrap();

        Api { client, url }
    }

    pub async fn get_channels(&self) -> Result<ChannelList, reqwest::Error> {
        self.client
            .get(format!("{}/api/v1/channels", self.url))
            .send()
            .await?
            .json::<ChannelList>()
            .await
    }

    pub async fn get_channel_messages(
        &self,
        channel_id: String,
    ) -> Result<History, reqwest::Error> {
        let mut history = self
            .client
            .get(format!(
                "{}/api/v1/channels/{}/messages",
                self.url, channel_id
            ))
            .send()
            .await?
            .json::<History>()
            .await?;

        // TODO(reno): probably makes more sense for the backend to return this reversed instead
        history.items.reverse();

        Ok(history)
    }

    pub async fn send_message(
        &self,
        channel_id: String,
        message: &str,
    ) -> Result<Message, reqwest::Error> {
        let mut body = HashMap::new();
        body.insert("text", message);

        self.client
            .post(format!(
                "{}/api/v1/channels/{}/messages",
                self.url, channel_id
            ))
            .json(&body)
            .send()
            .await?
            .json::<Message>()
            .await
    }
}
