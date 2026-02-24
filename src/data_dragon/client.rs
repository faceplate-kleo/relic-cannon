use crate::data_dragon::error::DataDragonError;
use reqwest::get;
use serde_json::{Map, Value};

pub struct Client {
    base_url: String,
}

impl Client {
    pub fn new() -> Self {
        Self {
            base_url: "https://ddragon.leagueoflegends.com/".to_string(),
        }
    }

    pub fn endpoint(&self, target: &str) -> String {
        // TODO hate this
        let mut full_url = self.base_url.clone();
        if !full_url.ends_with("/") {
            full_url.push('/');
        }
        full_url.push_str(target);
        full_url
    }

    // TODO stupid way to do this

    pub async fn cdn(&self, target: &str) -> Result<Value, DataDragonError> {
        self.get_with_prefix("cdn", target).await
    }

    pub async fn api(&self, target: &str) -> Result<Value, DataDragonError> {
        self.get_with_prefix("api", target).await
    }

    async fn get_with_prefix(&self, prefix: &str, target: &str) -> Result<Value, DataDragonError> {
        let body = get(self.endpoint(&format!("{}/{}", prefix, target)))
            .await?
            .text()
            .await?;
        Ok(serde_json::from_str(&body)?)
    }
}
