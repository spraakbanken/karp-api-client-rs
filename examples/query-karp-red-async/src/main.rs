use karp_red_api_client::client::Client;
use karp_red_api_client::dsl;
use karp_red_api_client::search::QueryOptions;

#[tokio::main]
async fn main() {
    let client = Client::new();

    let q = dsl::Equals {
        field: "baseform".into(),
        value: "agha".into(),
    } | dsl::Equals {
        field: "baseform".into(),
        value: "agin".into(),
    };

    let Ok(response) = client
        .search()
        .query(
            "schlyter,soederwall,soederwall-supp",
            QueryOptions { q, size: Some(25) },
        )
        .await
    else {
        todo!()
    };
    dbg!(&response);
    // println!("Hello, world!");
}
