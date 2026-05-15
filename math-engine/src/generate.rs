use crate::ast::{AstContext, Step};
use crate::pipeline::PipelineError;
use serde::{Deserialize, Serialize};

const DSPY_KERNEL_URL: &str = "http://localhost:8000/kernel/run/text";
const CORRECTION_RETRIES: usize = 3;

#[derive(Debug, Serialize)]
struct DspyRequest {
    input: String,
    raw: String,
    input_format: String,
    mode: String,
    previous_errors: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct DspyResponse {
    #[serde(default)]
    explanation: Option<String>,
    #[serde(default)]
    steps: Option<Vec<DspyStep>>,
    #[serde(default)]
    result: Option<String>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DspyStep {
    #[serde(default)]
    index: u32,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    tool: Option<String>,
    #[serde(default)]
    operation: Option<String>,
    #[serde(default)]
    result: Option<String>,
}

/// Generate solutions via DSPy Python kernel with correction loop.
/// Calls POST /kernel/run/text, feeds Lean errors back for retry (k=3).
pub async fn generate(ctx: &AstContext) -> Result<Vec<Step>, PipelineError> {
    let mut all_errors: Vec<String> = vec![];
    let mut best_steps: Vec<Step> = vec![];

    for attempt in 0..CORRECTION_RETRIES {
        let request = DspyRequest {
            input: ctx.raw.clone(),
            raw: ctx.raw.clone(),
            input_format: format!("{:?}", ctx.input_format).to_lowercase(),
            mode: "tutor".into(),
            previous_errors: all_errors.clone(),
        };

        match call_dspy(&request).await {
            Ok(response) => {
                let steps = parse_dspy_response(&response, attempt as u32);
                if !steps.is_empty() {
                    best_steps = steps;
                }

                // If no errors from previous verification, we're done
                if all_errors.is_empty() {
                    break;
                }

                // On retry, clear errors — they've been fed back
                all_errors.clear();
                break;
            }
            Err(e) => {
                all_errors.push(format!("DSPy error (attempt {attempt}): {e}"));
            }
        }
    }

    if best_steps.is_empty() && all_errors.is_empty() {
        // Graceful degradation: produce a placeholder step when DSPy is unavailable
        best_steps.push(Step {
            index: 0,
            text: "DSPy kernel unavailable — running in local-only mode. Install the Python kernel for full generation.".into(),
            tool: "system".into(),
            operation: Some("notice".into()),
            result: Some("kernel_unavailable".into()),
            definitions: vec![],
            theorems: vec![],
            verified: Some(false),
            graph_url: None,
        });
    }

    Ok(best_steps)
}

async fn call_dspy(request: &DspyRequest) -> Result<DspyResponse, PipelineError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| PipelineError::Generate(format!("client build error: {e}")))?;

    let resp = client
        .post(DSPY_KERNEL_URL)
        .json(request)
        .send()
        .await
        .map_err(|e| PipelineError::Generate(format!("DSPy kernel unreachable at {DSPY_KERNEL_URL}: {e}")))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| PipelineError::Generate(format!("response read error: {e}")))?;

    if !status.is_success() {
        return Err(PipelineError::Generate(format!(
            "DSPy kernel returned {status}: {body}",
        )));
    }

    serde_json::from_str::<DspyResponse>(&body)
        .map_err(|e| PipelineError::Generate(format!("DSPy response parse error: {e}")))
}

fn parse_dspy_response(response: &DspyResponse, _attempt: u32) -> Vec<Step> {
    let mut steps = vec![];

    if let Some(ref explanation) = response.explanation {
        steps.push(Step {
            index: 0,
            text: explanation.clone(),
            tool: "dspy".into(),
            operation: Some("explain".into()),
            result: response.result.clone(),
            definitions: vec![],
            theorems: vec![],
            verified: Some(false),
            graph_url: None,
        });
    }

    if let Some(ref dspy_steps) = response.steps {
        for (i, s) in dspy_steps.iter().enumerate() {
            steps.push(Step {
                index: s.index.max(1 + i as u32),
                text: s.text.clone().unwrap_or_else(|| format!("Step {}", s.index)),
                tool: s.tool.clone().unwrap_or_else(|| "dspy".into()),
                operation: s.operation.clone(),
                result: s.result.clone(),
                definitions: vec![],
                theorems: vec![],
                verified: Some(false),
                graph_url: None,
            });
        }
    }

    if steps.is_empty() && response.result.is_some() {
        steps.push(Step {
            index: 0,
            text: format!("Result: {}", response.result.as_ref().unwrap()),
            tool: "dspy".into(),
            operation: Some("solve".into()),
            result: response.result.clone(),
            definitions: vec![],
            theorems: vec![],
            verified: Some(false),
            graph_url: None,
        });
    }

    steps
}

/// Feed Lean verification errors back to DSPy for correction.
/// Called from the pipeline when verification fails.
pub async fn generate_correction(
    ctx: &AstContext,
    errors: &[String],
) -> Result<Vec<Step>, PipelineError> {
    let request = serde_json::json!({
        "input": ctx.raw,
        "mode": "proof",
        "previous_errors": errors,
        "context": "Generate a corrected Lean 4 proof that addresses the type errors above."
    });

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| PipelineError::Generate(format!("client build error: {e}")))?;

    let resp = client
        .post(DSPY_KERNEL_URL)
        .json(&request)
        .send()
        .await
        .map_err(|e| PipelineError::Generate(format!("DSPy kernel unreachable: {e}")))?;

    let body = resp.text().await.map_err(|e| {
        PipelineError::Generate(format!("response read error: {e}"))
    })?;

    let response: DspyResponse = serde_json::from_str(&body)
        .map_err(|e| PipelineError::Generate(format!("parse error: {e}")))?;

    Ok(parse_dspy_response(&response, 99))
}
