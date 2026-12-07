use itertools::Itertools;

use crate::client::Client;
use crate::dsl;
use crate::errors;
use crate::types;

#[derive(Clone, Debug)]
pub struct Search {
    client: Client,
}

#[derive(Debug, Clone)]
pub struct QueryOptions {
    pub q: dsl::Query,
    pub size: Option<usize>,
}

impl QueryOptions {
    fn to_query_string(&self) -> String {
        let mut query_string = String::new();
        match self.q {
            dsl::Query::Empty => {}
            dsl::Query::Or(ref queries) => {
                if query_string.is_empty() {
                    query_string = format!(
                        "?q=or({})",
                        queries.iter().map(ToString::to_string).join("||")
                    );
                } else {
                    query_string = format!(
                        "{query_string}&q=or({})",
                        queries.iter().map(ToString::to_string).join("||")
                    );
                }
            }
        }
        if let Some(size) = self.size {
            if query_string.is_empty() {
                query_string = format!("?size={size}");
            } else {
                query_string = format!("{query_string}&size={size}");
            }
        }
        query_string
    }
}

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            q: dsl::Query::Empty,
            size: None,
        }
    }
}
impl Search {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    #[tracing::instrument]
    pub async fn query(
        &self,
        resources: &str,
        options: QueryOptions,
    ) -> Result<types::SearchQuery, errors::Error> {
        let query_string = options.to_query_string();
        let req = self.client.client.request(
            reqwest::Method::GET,
            format!(
                "{}/query/{}{}",
                self.client.base_url, resources, query_string
            ),
        );
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                errors::Error::from_serde_error(
                    format_serde_error::SerdeError::new(text, err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(errors::Error::Server { body: text, status })
        }
    }
}
