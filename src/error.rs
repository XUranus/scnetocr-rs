//! Error types for the SCNet OCR client.

/// All errors that can occur when using the SCNet OCR API.
#[derive(Debug, thiserror::Error)]
pub enum ScnetOcrError {
    /// The HTTP request to the API failed (network error, DNS failure, timeout, etc.).
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// The API returned a non-success status code (e.g. 401, 403, 429, 500).
    #[error("API returned status {status_code}: {body}")]
    ApiError {
        /// HTTP status code returned by the server.
        status_code: u16,
        /// Raw response body (may be JSON or plain text).
        body: String,
    },

    /// The API returned a response that could not be parsed as JSON.
    #[error("Failed to parse API response: {0}")]
    ParseError(String),

    /// The specified file could not be read from the local filesystem.
    #[error("File read error for '{path}': {reason}")]
    FileError {
        /// Path of the file that could not be read.
        path: String,
        /// Reason for the failure.
        reason: String,
    },

    /// The API key is empty or missing.
    #[error("API key is empty or not provided")]
    MissingApiKey,

    /// The API returned an error code in the response body.
    #[error("OCR API error — code: {code}, message: {message}")]
    OcrApiError {
        /// Error code returned in the JSON body.
        code: String,
        /// Error message returned in the JSON body.
        message: String,
    },
}

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, ScnetOcrError>;

impl ScnetOcrError {
    /// Returns `true` if this error is an authentication failure (HTTP 401 / 403).
    pub fn is_auth_error(&self) -> bool {
        matches!(
            self,
            ScnetOcrError::ApiError {
                status_code: 401 | 403,
                ..
            }
        )
    }

    /// Returns `true` if this error is a rate-limit response (HTTP 429).
    pub fn is_rate_limited(&self) -> bool {
        matches!(
            self,
            ScnetOcrError::ApiError {
                status_code: 429,
                ..
            }
        )
    }
}
