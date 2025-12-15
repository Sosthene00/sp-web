use anyhow::Result;
use backend_blindbit_wasm::async_trait::async_trait;
use backend_blindbit_wasm::HttpClient;

/// Async HTTP client implementation using reqwest
#[derive(Clone)]
pub struct ReqwestClient {
    client: reqwest::Client,
}

impl ReqwestClient {
    pub fn new() -> Result<Self> {
        // WASM: Browser handles all connection management
        // TCP-specific options are not available
        let client = reqwest::Client::builder()
            .build()?;
        
        Ok(Self { client })
    }
}

#[async_trait(?Send)]
impl HttpClient for ReqwestClient {
    async fn get(&self, url: &str, query_params: &[(&str, String)]) -> Result<String> {
        let mut req = self.client.get(url);
        
        for (key, val) in query_params {
            req = req.query(&[(key, val)]);
        }
        
        let response = req.send().await?;
        let text = response.text().await?;
        Ok(text)
    }

    async fn post_json(&self, url: &str, json_body: &str) -> Result<String> {
        let response = self.client
            .post(url)
            .header("Content-Type", "application/json")
            .body(json_body.to_string())
            .send()
            .await?;
        
        let text = response.text().await?;
        Ok(text)
    }
}

