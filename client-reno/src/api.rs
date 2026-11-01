use std::collections::HashMap;

use hamlet_protocol::AuthResponse;

pub struct Api;

impl Api {
    pub async fn login(url: &str, username: &str, password: &str) {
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
                    Ok(body) => {
                        println!("login worked! {:?}", body.user);
                    },
                    Err(err) => panic!("failure deserializing json body: {}", err)
                }
            }
            Err(err) => panic!("failure logging in: {}", err),
        }

        // if it succeeds, we make a new API Client that holds the credentials
        // and we probably want some sort of indicator that we logged in -
    }
}
