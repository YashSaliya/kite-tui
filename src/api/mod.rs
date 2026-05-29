pub mod auth;
pub mod market;
pub mod portfolio;
pub mod ticker;

use anyhow::{Context, Result};
use reqwest::{Client, Response};
use serde::{de::DeserializeOwned, Deserialize};
use tracing::debug;

const KITE_BASE_URL: &str = "https://api.kite.trade";
const KITE_VERSION: &str = "3";

/// Wrapper for standard Kite Connect API responses
#[derive(Debug, Deserialize)]
pub struct KiteResponse<T> {
    pub status: String,
    pub data: Option<T>,
    pub message: Option<String>,
    pub error_type: Option<String>,
}

/// Central HTTP client for all Kite Connect REST API calls
#[derive(Debug, Clone)]
pub struct KiteClient {
    client: Client,
    pub api_key: String,
    pub access_token: Option<String>,
}

impl KiteClient {
    pub fn new(api_key: String) -> Result<Self> {
        let client = Client::builder()
            .user_agent("kite-tui/0.1")
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            client,
            api_key,
            access_token: None,
        })
    }

    pub fn set_access_token(&mut self, token: String) {
        self.access_token = Some(token);
    }

    pub fn has_access_token(&self) -> bool {
        self.access_token.is_some()
    }

    /// Build the Authorization header value
    fn auth_header(&self) -> String {
        format!(
            "token {}:{}",
            self.api_key,
            self.access_token.as_deref().unwrap_or("")
        )
    }

    /// GET request to the Kite API, returns deserialized data
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", KITE_BASE_URL, path);
        debug!("GET {}", url);

        let response = self
            .client
            .get(&url)
            .header("X-Kite-Version", KITE_VERSION)
            .header("Authorization", self.auth_header())
            .send()
            .await
            .with_context(|| format!("HTTP GET failed for {}", url))?;

        Self::parse_response(response).await
    }

    /// POST with form-encoded body
    pub async fn post_form<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<T> {
        let url = format!("{}{}", KITE_BASE_URL, path);
        debug!("POST {}", url);

        let response = self
            .client
            .post(&url)
            .header("X-Kite-Version", KITE_VERSION)
            .form(params)
            .send()
            .await
            .with_context(|| format!("HTTP POST failed for {}", url))?;

        Self::parse_response(response).await
    }

    /// DELETE request
    pub async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", KITE_BASE_URL, path);
        debug!("DELETE {}", url);

        let response = self
            .client
            .delete(&url)
            .header("X-Kite-Version", KITE_VERSION)
            .header("Authorization", self.auth_header())
            .send()
            .await
            .with_context(|| format!("HTTP DELETE failed for {}", url))?;

        Self::parse_response(response).await
    }

    async fn parse_response<T: DeserializeOwned>(response: Response) -> Result<T> {
        let status = response.status();
        let body = response.text().await.context("Failed to read response body")?;

        debug!("Response status: {}, body: {}", status, &body[..body.len().min(500)]);

        let kite_resp: KiteResponse<T> = serde_json::from_str(&body)
            .with_context(|| format!("Failed to parse Kite response: {}", &body[..body.len().min(500)]))?;

        if kite_resp.status == "success" {
            kite_resp
                .data
                .context("Kite response had no data field")
        } else {
            anyhow::bail!(
                "Kite API error [{}]: {}",
                kite_resp.error_type.as_deref().unwrap_or("unknown"),
                kite_resp.message.as_deref().unwrap_or("unknown error")
            )
        }
    }
}
