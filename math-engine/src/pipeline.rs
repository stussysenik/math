use crate::ast::PipelineOutput;
use crate::classify;
use crate::compose;
use crate::generate;
use crate::parser::parse;
use crate::verify::verify;

/// Full pipeline: parse -> classify -> verify -> generate -> compose.
/// Returns dual output: fast answer + step-by-step walkthrough.
pub async fn run(raw: &str) -> Result<PipelineOutput, PipelineError> {
    let ctx = parse(raw);
    let class = classify::classify(&ctx);
    let ctx = verify(ctx)?;
    let dspy_steps = generate::generate(&ctx).await?;
    let output = compose::compose(&ctx, &class, dspy_steps);
    Ok(output)
}

/// Pipeline for image uploads: extract metadata -> parse -> classify -> verify -> generate -> compose.
pub async fn run_image(bytes: &[u8], filename: Option<&str>) -> Result<PipelineOutput, PipelineError> {
    let ctx = crate::extract::extract_from_image(bytes, filename).await;
    let class = classify::classify(&ctx);
    let ctx = verify(ctx)?;
    let dspy_steps = generate::generate(&ctx).await?;
    let output = compose::compose(&ctx, &class, dspy_steps);
    Ok(output)
}

/// Correction loop: when Lean verification fails, feed errors back to DSPy and retry.
/// Bounded at k=3 retries (CORRECTION_RETRIES in generate.rs).
pub async fn run_with_correction(raw: &str) -> Result<PipelineOutput, PipelineError> {
    let ctx = parse(raw);
    let class = classify::classify(&ctx);
    let ctx = verify(ctx)?;

    let dspy_steps = generate::generate(&ctx).await?;

    // Extract verification errors from the context
    let errors: Vec<String> = match &ctx.root {
        crate::ast::Node::Math(m) => m
            .proof
            .as_ref()
            .map(|p| p.errors.clone())
            .unwrap_or_default(),
        _ => vec![],
    };

    if !errors.is_empty() {
        // Try correction
        if let Ok(correction_steps) = generate::generate_correction(&ctx, &errors).await {
            let output = compose::compose(&ctx, &class, correction_steps);
            return Ok(output);
        }
    }

    let output = compose::compose(&ctx, &class, dspy_steps);
    Ok(output)
}

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("parse error: {0}")]
    Parse(String),
    #[error("verify error: {0}")]
    Verify(String),
    #[error("generate error: {0}")]
    Generate(String),
}
