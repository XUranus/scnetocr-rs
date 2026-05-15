//! HTTP client for the SCNet OCR API.

use crate::error::{Result, ScnetOcrError};
use crate::types::{OcrResponse, OcrType};
use reqwest::multipart;
use std::path::Path;
use std::time::Duration;

/// Default request timeout in seconds.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

const API_ENDPOINT: &str = "https://api.scnet.cn/api/llm/v1/ocr/recognize";

/// Client for the SCNet OCR API.
///
/// Wraps a [`reqwest::Client`] and the API key needed for authentication.
///
/// # Example
///
/// ```rust,no_run
/// use scnetocr::{OcrClient, OcrType};
///
/// #[tokio::main]
/// async fn main() -> Result<(), scnetocr::ScnetOcrError> {
///     let client = OcrClient::new("sk-your-api-key");
///     let result = client.recognize("/path/to/image.png", OcrType::General).await?;
///     println!("{:#?}", result);
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone)]
pub struct OcrClient {
    /// Bearer token for API authentication.
    api_key: String,
    /// Shared HTTP client.
    http: reqwest::Client,
    /// Per-request timeout applied to the HTTP call.
    timeout: Duration,
}

impl OcrClient {
    /// Creates a new OCR client with the given API key.
    ///
    /// # Panics
    ///
    /// Does **not** panic. However, requests will fail with
    /// [`ScnetOcrError::MissingApiKey`] if the key is empty at call time.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            http: reqwest::Client::new(),
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Creates a new OCR client with a custom request timeout.
    pub fn with_timeout(api_key: impl Into<String>, timeout: Duration) -> Self {
        Self {
            api_key: api_key.into(),
            http: reqwest::Client::new(),
            timeout,
        }
    }

    /// Creates a new OCR client with a custom [`reqwest::Client`].
    ///
    /// Useful when you need to configure timeouts, proxies, custom TLS, etc.
    pub fn with_http_client(api_key: impl Into<String>, http: reqwest::Client) -> Self {
        Self {
            api_key: api_key.into(),
            http,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Performs OCR recognition on a local image file.
    ///
    /// Reads the file from disk, uploads it to the SCNet API, and returns
    /// the structured recognition result.
    ///
    /// # Errors
    ///
    /// - [`ScnetOcrError::MissingApiKey`] if the API key is empty.
    /// - [`ScnetOcrError::FileError`] if the file cannot be read.
    /// - [`ScnetOcrError::Http`] if the HTTP request fails.
    /// - [`ScnetOcrError::ApiError`] if the server returns a non-2xx status.
    /// - [`ScnetOcrError::OcrApiError`] if the JSON body indicates failure.
    pub async fn recognize(
        &self,
        file_path: impl AsRef<Path>,
        ocr_type: OcrType,
    ) -> Result<OcrResponse> {
        let file_path = file_path.as_ref();
        let file_name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_string();

        let file_bytes =
            tokio::fs::read(file_path)
                .await
                .map_err(|e| ScnetOcrError::FileError {
                    path: file_path.display().to_string(),
                    reason: e.to_string(),
                })?;

        self.recognize_bytes(&file_name, file_bytes, ocr_type).await
    }

    /// Performs OCR recognition on raw image bytes.
    ///
    /// Use this when the image is already in memory (e.g. downloaded from a URL
    /// or generated programmatically).
    ///
    /// # Arguments
    ///
    /// * `file_name` — Suggested filename sent to the API (e.g. `"photo.jpg"`).
    /// * `data` — Raw image bytes.
    /// * `ocr_type` — The type of recognition to perform.
    pub async fn recognize_bytes(
        &self,
        file_name: &str,
        data: Vec<u8>,
        ocr_type: OcrType,
    ) -> Result<OcrResponse> {
        if self.api_key.is_empty() {
            return Err(ScnetOcrError::MissingApiKey);
        }

        let form = multipart::Form::new()
            .part(
                "file",
                multipart::Part::bytes(data)
                    .file_name(file_name.to_string())
                    .mime_str("application/octet-stream")
                    .map_err(ScnetOcrError::Http)?,
            )
            .text("ocrType", ocr_type.to_string());

        let resp = self
            .http
            .post(API_ENDPOINT)
            .bearer_auth(&self.api_key)
            .multipart(form)
            .timeout(self.timeout)
            .send()
            .await?;

        let status = resp.status();

        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(ScnetOcrError::ApiError {
                status_code: status.as_u16(),
                body,
            });
        }

        let body = resp.text().await?;
        let response: OcrResponse = serde_json::from_str(&body)
            .map_err(|e| ScnetOcrError::ParseError(format!("{e}: {body}")))?;

        // Check for business-level error code in the body
        let code_str = match &response.code {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        if code_str != "200" && code_str != "0" {
            return Err(ScnetOcrError::OcrApiError {
                code: code_str,
                message: response.msg.clone(),
            });
        }

        Ok(response)
    }
}
