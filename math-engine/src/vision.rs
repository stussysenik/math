use crate::pipeline::PipelineError;
use base64::Engine;
use serde::{Deserialize, Serialize};

const DEFAULT_VISION_MODEL: &str = "meta/llama-3.2-90b-vision-instruct";
const NIM_CHAT_URL: &str = "https://integrate.api.nvidia.com/v1/chat/completions";

#[derive(Debug, Serialize)]
struct NimRequest {
    model: String,
    messages: Vec<NimMessage>,
    max_tokens: u32,
    temperature: f32,
}

#[derive(Debug, Serialize)]
struct NimMessage {
    role: String,
    content: Vec<NimContent>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
enum NimContent {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image_url")]
    ImageUrl { image_url: NimImageUrl },
}

#[derive(Debug, Serialize)]
struct NimImageUrl {
    url: String,
}

#[derive(Debug, Deserialize)]
struct NimResponse {
    choices: Vec<NimChoice>,
}

#[derive(Debug, Deserialize)]
struct NimChoice {
    message: NimResponseMessage,
}

#[derive(Debug, Deserialize)]
struct NimResponseMessage {
    content: String,
}

/// Extract LaTeX from image bytes using NVIDIA NIM multi-modal vision model.
/// Returns the extracted LaTeX string, or an error if the API call fails.
pub async fn extract_latex_from_image(
    bytes: &[u8],
    mime_type: &str,
    api_key: &str,
) -> Result<String, PipelineError> {
    let model = std::env::var("VISION_MODEL")
        .unwrap_or_else(|_| DEFAULT_VISION_MODEL.to_string());

    let base64_image = base64::engine::general_purpose::STANDARD.encode(bytes);
    let data_url = format!("data:{mime_type};base64,{base64_image}");

    let request = NimRequest {
        model,
        messages: vec![NimMessage {
            role: "user".to_string(),
            content: vec![
                NimContent::Text {
                    text: "Extract the mathematical expression or problem from this image. Return ONLY the LaTeX code, nothing else. If there's no math, return the text as plain text.".to_string(),
                },
                NimContent::ImageUrl {
                    image_url: NimImageUrl { url: data_url },
                },
            ],
        }],
        max_tokens: 1024,
        temperature: 0.1,
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| PipelineError::Generate(format!("vision client build error: {e}")))?;

    let resp = client
        .post(NIM_CHAT_URL)
        .header("Authorization", format!("Bearer {api_key}"))
        .json(&request)
        .send()
        .await
        .map_err(|e| PipelineError::Generate(format!("NVIDIA NIM vision API unreachable: {e}")))?;

    let status = resp.status();
    let body = resp.text().await.map_err(|e| {
        PipelineError::Generate(format!("vision response read error: {e}"))
    })?;

    if !status.is_success() {
        return Err(PipelineError::Generate(format!(
            "NVIDIA NIM vision returned {status}: {body}"
        )));
    }

    let response: NimResponse = serde_json::from_str(&body).map_err(|e| {
        PipelineError::Generate(format!("vision response parse error: {e}"))
    })?;

    let latex = response
        .choices
        .first()
        .map(|c| c.message.content.trim().to_string())
        .unwrap_or_default();

    Ok(latex)
}

/// Determine the MIME type from an image format string.
pub fn format_to_mime(format: &str) -> &str {
    match format {
        "png" => "image/png",
        "jpeg" | "jpg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_to_mime_maps_correctly() {
        assert_eq!(format_to_mime("png"), "image/png");
        assert_eq!(format_to_mime("jpeg"), "image/jpeg");
        assert_eq!(format_to_mime("gif"), "image/gif");
        assert_eq!(format_to_mime("webp"), "image/webp");
        assert_eq!(format_to_mime("unknown"), "application/octet-stream");
    }

    #[tokio::test]
    #[ignore = "requires NVIDIA_NIM_API_KEY and network"]
    async fn vision_extracts_latex_from_image() {
        let api_key = std::env::var("NVIDIA_NIM_API_KEY")
            .expect("NVIDIA_NIM_API_KEY not set");
        let bytes = std::fs::read("/tmp/math_test.png")
            .expect("test image not found at /tmp/math_test.png");

        let result = extract_latex_from_image(&bytes, "image/png", &api_key).await;

        match result {
            Ok(latex) => {
                println!("Extracted LaTeX: {latex}");
                assert!(!latex.is_empty(), "should extract non-empty text");
            }
            Err(e) => {
                panic!("vision extraction failed: {e}");
            }
        }
    }
}
