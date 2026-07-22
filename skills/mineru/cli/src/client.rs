use anyhow::{Context, Result};
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde_json::Value;
use std::env;
use std::path::Path;
use std::time::Duration;

pub struct MinerUClient {
    client: Client,
    token: Option<String>,
}

impl MinerUClient {
    pub fn new() -> Result<Self> {
        let token = env::var("MINERU_API_TOKEN").ok();
        let client = Client::builder().timeout(Duration::from_secs(60)).build()?;
        Ok(Self { client, token })
    }

    pub fn require_token(&self) -> Result<&str> {
        self.token.as_deref().ok_or_else(|| {
            anyhow::anyhow!("MINERU_API_TOKEN env var not set (required for Precision API)")
        })
    }

    fn auth_headers(&self) -> Result<HeaderMap> {
        let token = self.require_token()?;
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}"))?,
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        Ok(headers)
    }

    // --- v4 Precision API ---

    pub fn extract_url(&self, body: &Value) -> Result<Value> {
        let headers = self.auth_headers()?;
        let resp = self
            .client
            .post("https://mineru.net/api/v4/extract/task")
            .headers(headers)
            .json(body)
            .send()?;
        Self::parse_response(resp)
    }

    pub fn extract_batch_urls(&self, body: &Value) -> Result<Value> {
        let headers = self.auth_headers()?;
        let resp = self
            .client
            .post("https://mineru.net/api/v4/extract/task/batch")
            .headers(headers)
            .json(body)
            .send()?;
        Self::parse_response(resp)
    }

    pub fn upload_batch(&self, body: &Value) -> Result<Value> {
        let headers = self.auth_headers()?;
        let resp = self
            .client
            .post("https://mineru.net/api/v4/file-urls/batch")
            .headers(headers)
            .json(body)
            .send()?;
        Self::parse_response(resp)
    }

    pub fn get_task(&self, task_id: &str) -> Result<Value> {
        let headers = self.auth_headers()?;
        let resp = self
            .client
            .get(format!("https://mineru.net/api/v4/extract/task/{task_id}"))
            .headers(headers)
            .send()?;
        Self::parse_response(resp)
    }

    pub fn get_batch(&self, batch_id: &str) -> Result<Value> {
        let headers = self.auth_headers()?;
        let resp = self
            .client
            .get(format!(
                "https://mineru.net/api/v4/extract-results/batch/{batch_id}"
            ))
            .headers(headers)
            .send()?;
        Self::parse_response(resp)
    }

    // --- v1 Agent Lightweight API (no token) ---

    pub fn agent_parse_url(&self, body: &Value) -> Result<Value> {
        let resp = self
            .client
            .post("https://mineru.net/api/v1/agent/parse/url")
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .send()?;
        Self::parse_response(resp)
    }

    pub fn agent_parse_file(&self, body: &Value) -> Result<Value> {
        let resp = self
            .client
            .post("https://mineru.net/api/v1/agent/parse/file")
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .send()?;
        Self::parse_response(resp)
    }

    pub fn agent_status(&self, task_id: &str) -> Result<Value> {
        let resp = self
            .client
            .get(format!("https://mineru.net/api/v1/agent/parse/{task_id}"))
            .send()?;
        Self::parse_response(resp)
    }

    // --- File operations ---

    pub fn upload_file(&self, url: &str, path: &Path) -> Result<()> {
        let data = std::fs::read(path)
            .with_context(|| format!("Failed to read file: {}", path.display()))?;
        let resp = self
            .client
            .put(url)
            .body(data)
            .send()
            .map_err(|_| anyhow::anyhow!("File upload request failed"))?;
        let status = resp.status();
        if !status.is_success() {
            anyhow::bail!("File upload failed: HTTP {status}");
        }
        Ok(())
    }

    pub fn download_bytes(&self, url: &str) -> Result<Vec<u8>> {
        let resp = self
            .client
            .get(url)
            .send()
            .map_err(|_| anyhow::anyhow!("Download request failed"))?;
        let status = resp.status();
        if !status.is_success() {
            anyhow::bail!("Download failed: HTTP {status}");
        }
        let bytes = resp
            .bytes()
            .map_err(|_| anyhow::anyhow!("Download body read failed"))?;
        Ok(bytes.to_vec())
    }

    fn parse_response(resp: reqwest::blocking::Response) -> Result<Value> {
        let status = resp.status();
        let body: Value = resp.json().context("Invalid JSON from MinerU")?;
        let code = body.get("code").and_then(Value::as_i64);
        if !status.is_success() || code.is_some_and(|code| code != 0) {
            let msg = body["msg"].as_str().unwrap_or("unknown error");
            anyhow::bail!(
                "MinerU API error (HTTP {status}, code {}): {msg}",
                code.unwrap_or(-1)
            );
        }
        Ok(body)
    }
}
