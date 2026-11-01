use std::collections::HashMap;

use gpui_kit::SharedString;
use hamlet_protocol::AuthResponse;

pub struct Api {
    url: SharedString,
    access_token: SharedString,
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

    // TODO(reno): not sure these string types are right...
    pub fn new(url: SharedString, access_token: String) -> Self {
        Api {
            url,
            access_token: access_token.into(),
        }
    }
}
