use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct SceneMessage {
    #[serde(rename = "FileName")]
    file_name: String,
    #[serde(rename = "Contents")]
    contents: String,
}

#[derive(Deserialize, Debug)]
struct ServerResponse {
    ok: bool,
    file: Option<String>,
    error: Option<String>,
}

/// Send a scene message to the local Python scene file server.
///
/// - `name`: scene file name (without or with .txt; server will ensure .txt)
/// - `contents`: the text contents of the scene file
///
/// Uses POST JSON to http://127.0.0.1:8765/ by default. Override URL with the
/// SCENE_SERVER_URL environment variable if needed (e.g. http://127.0.0.1:8765).
pub async fn send_scene_message_to_server(
    name: String,
    contents: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let client = reqwest::Client::new();

    // Default to local server; allow override via env var.
    let url =
        std::env::var("SCENE_SERVER_URL").unwrap_or_else(|_| "http://127.0.0.1:8765/".to_string());

    let payload = SceneMessage {
        file_name: name,
        contents,
    };

    let resp = client.post(url).json(&payload).send().await?;
    let status = resp.status();

    // Try to parse structured response; if it fails, synthesize an error.
    let parsed: ServerResponse = match resp.json().await {
        Ok(v) => v,
        Err(e) => {
            return Err(format!(
                "Failed to parse server JSON response (status {}): {}",
                status, e
            )
            .into());
        }
    };

    if status.is_success() && parsed.ok {
        Ok(())
    } else {
        let msg = parsed
            .error
            .unwrap_or_else(|| "Unknown error returned from server".to_string());
        Err(format!("Server error (status {}): {}", status, msg).into())
    }
}
