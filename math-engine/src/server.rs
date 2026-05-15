use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
};
use axum_extra::extract::Multipart;
use futures_core::stream::Stream;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::convert::Infallible;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

use crate::ast::PipelineOutput;
use crate::parser::parse;
use crate::pipeline;

#[derive(Clone)]
pub struct AppState {
    pub start_time: chrono::DateTime<chrono::Utc>,
}

pub fn router() -> Router {
    let state = AppState {
        start_time: chrono::Utc::now(),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/health", get(health))
        .route("/", get(root))
        .route("/parse", post(parse_text))
        .route("/pipeline/run", post(run_pipeline))
        .route("/pipeline/image", post(run_image_pipeline))
        .route("/pipeline/stream", post(run_pipeline_stream))
        .layer(cors)
        .with_state(Arc::new(state))
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
    uptime_secs: i64,
}

async fn health(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let uptime = (chrono::Utc::now() - state.start_time).num_seconds();
    Json(HealthResponse {
        status: "ok".into(),
        service: "math-engine".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        uptime_secs: uptime,
    })
}

#[derive(Serialize)]
struct RootResponse {
    name: String,
    engine: String,
    modes: Vec<&'static str>,
    domains: Vec<&'static str>,
    endpoints: Vec<&'static str>,
}

async fn root() -> Json<RootResponse> {
    Json(RootResponse {
        name: "Math Engine".into(),
        engine: "parse → classify → verify → generate → compose".into(),
        modes: vec!["explain", "tutor", "check"],
        domains: vec!["math", "layout", "typography", "design"],
        endpoints: vec![
            "POST /parse              — parse input to AST",
            "POST /pipeline/run       — full pipeline (dual output)",
            "POST /pipeline/image     — upload image for pipeline",
            "POST /pipeline/stream    — SSE streaming pipeline",
            "GET  /health             — health check",
        ],
    })
}

// ── Parse ──────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct ParseRequest {
    input: String,
}

#[derive(Serialize)]
struct ParseResponse {
    context: crate::ast::AstContext,
}

async fn parse_text(Json(req): Json<ParseRequest>) -> Json<ParseResponse> {
    let ctx = parse(&req.input);
    info!(input_format = ?ctx.input_format, "parsed input");
    Json(ParseResponse { context: ctx })
}

// ── Pipeline /run ──────────────────────────────────────────────────

#[derive(Deserialize)]
struct PipelineRequest {
    input: String,
}

async fn run_pipeline(
    Json(req): Json<PipelineRequest>,
) -> Result<Json<PipelineOutput>, (StatusCode, String)> {
    match pipeline::run(&req.input).await {
        Ok(output) => {
            info!("pipeline complete — {} steps", output.step_by_step.len());
            Ok(Json(output))
        }
        Err(e) => Err((StatusCode::UNPROCESSABLE_ENTITY, e.to_string())),
    }
}

// ── Pipeline /image ────────────────────────────────────────────────

async fn run_image_pipeline(
    mut multipart: Multipart,
) -> Result<Json<PipelineOutput>, (StatusCode, String)> {
    let mut bytes: Vec<u8> = vec![];
    let mut filename: Option<String> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("file").to_string();
        if let Some(fname) = field.file_name() {
            filename = Some(fname.to_string());
        }
        bytes = field.bytes().await.map_err(|e| {
            (StatusCode::BAD_REQUEST, format!("failed to read field {name}: {e}"))
        })?.to_vec();
    }

    if bytes.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "no file data received".into()));
    }

    info!(
        filename = filename.as_deref().unwrap_or("unknown"),
        size = bytes.len(),
        "image upload received"
    );

    match pipeline::run_image(&bytes, filename.as_deref()).await {
        Ok(output) => {
            info!("image pipeline complete — {} steps", output.step_by_step.len());
            Ok(Json(output))
        }
        Err(e) => Err((StatusCode::UNPROCESSABLE_ENTITY, e.to_string())),
    }
}

// ── Pipeline /stream (SSE) ─────────────────────────────────────────

#[derive(Deserialize)]
struct StreamRequest {
    input: String,
}

fn pipeline_stream(
    input: String,
) -> impl Stream<Item = Result<Event, Infallible>> {
    async_stream::stream! {
        // Stage 1: Parse
        let ctx = parse(&input);
        let stage1 = serde_json::json!({
            "stage": "parse",
            "input_format": ctx.input_format,
            "raw": ctx.raw,
        });
        yield Ok(Event::default().json_data(stage1).unwrap_or_default());

        // Stage 2: Classify
        let class = crate::classify::classify(&ctx);
        let stage2 = serde_json::json!({
            "stage": "classify",
            "problem_type": class.problem_type,
            "difficulty": class.difficulty,
            "tools": class.tools,
        });
        yield Ok(Event::default().json_data(stage2).unwrap_or_default());

        // Stage 3: Verify
        let ctx = match crate::verify::verify(ctx) {
            Ok(c) => c,
            Err(e) => {
                yield Ok(Event::default()
                    .json_data(serde_json::json!({"stage": "error", "message": e.to_string()}))
                    .unwrap_or_default());
                return;
            }
        };
        let ver_status = match &ctx.root {
            crate::ast::Node::Math(m) => m.proof.as_ref().map(|p| serde_json::json!({
                "verified": p.verified,
                "errors": p.errors,
            })),
            _ => None,
        };
        yield Ok(Event::default()
            .json_data(serde_json::json!({
                "stage": "verify",
                "proof": ver_status,
            }))
            .unwrap_or_default());

        // Stage 4: Generate (DSPy)
        let dspy_steps = match crate::generate::generate(&ctx).await {
            Ok(steps) => {
                for step in &steps {
                    yield Ok(Event::default()
                        .json_data(serde_json::json!({
                            "stage": "step",
                            "data": step,
                        }))
                        .unwrap_or_default());
                }
                steps
            }
            Err(e) => {
                yield Ok(Event::default()
                    .json_data(serde_json::json!({"stage": "generate_error", "message": e.to_string()}))
                    .unwrap_or_default());
                vec![]
            }
        };

        // Stage 5: Compose final output
        let output = crate::compose::compose(&ctx, &class, dspy_steps);
        yield Ok(Event::default()
            .json_data(serde_json::json!({
                "stage": "complete",
                "data": output,
            }))
            .unwrap_or_default());
    }
}

async fn run_pipeline_stream(
    Json(req): Json<StreamRequest>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    info!(input = %req.input, "SSE pipeline stream started");
    Sse::new(pipeline_stream(req.input))
        .keep_alive(KeepAlive::default())
}
