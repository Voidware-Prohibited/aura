use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackendStatus {
    pub connected: bool,
    pub endpoint: String,
    pub message: String,
}

#[server(CheckBackendConnection, "/api")]
pub async fn check_backend_connection() -> Result<BackendStatus, ServerFnError> {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use std::time::{SystemTime, UNIX_EPOCH};

    type HmacSha256 = Hmac<Sha256>;

    let base_url = std::env::var("BACKEND_API_URL")
        .unwrap_or_else(|_| "http://localhost:8080".to_string());
    let secret = std::env::var("BACKEND_HMAC_SECRET")
        .map_err(|_| ServerFnError::new("BACKEND_HMAC_SECRET is not set"))?;

    let path = "/api/v1/health"; // Adjust to match your backend's route (e.g., "/health" or "/api/servers")
    let method = "GET";
    let body = "";

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .as_secs()
        .to_string();

    // Standard HMAC payload: "{timestamp}.{METHOD}.{path}.{body}"
    // (Adjust this format if your localhost:8080 middleware expects a specific string layout)
    let payload = format!("{timestamp}.{method}.{path}.{body}");

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| ServerFnError::new(format!("Invalid HMAC key: {e}")))?;
    mac.update(payload.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());

    let url = format!("{}{}", base_url.trim_end_matches('/'), path);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let res = client
        .get(&url)
        .header("X-Timestamp", &timestamp)
        .header("X-Signature", &signature)
        .send()
        .await;

    match res {
        Ok(resp) if resp.status().is_success() => Ok(BackendStatus {
            connected: true,
            endpoint: url,
            message: format!("Connected ({})", resp.status()),
        }),
        Ok(resp) => Ok(BackendStatus {
            connected: false,
            endpoint: url,
            message: format!("Rejected by backend ({})", resp.status()),
        }),
        Err(err) => Ok(BackendStatus {
            connected: false,
            endpoint: url,
            message: format!("Unreachable: {err}"),
        }),
    }
}
