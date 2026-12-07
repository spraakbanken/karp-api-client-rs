use std::io;

use karp_red_api_client::client::Client;

use crate::core;
use crate::options;

impl core::Command for options::Query {
    async fn execute(self) {
        let Self { resources } = self;
        let client = Client::new();

        let resp = client.search().query(&resources).await.unwrap();
        // dbg!(&resp);
        let mut out = io::stdout();

        serde_json::to_writer(&mut out, &resp).unwrap();
    }
}
