use crate::ast::{AstContext, Definition, FastAnswer, GraphEmbed, Node, PipelineOutput, Step};
use crate::classify::Classification;
use crate::desmos;

const CORRECTION_LOOP_MAX: usize = 3;

/// Compose the dual output: fast answer + step-by-step walkthrough.
pub fn compose(
    ctx: &AstContext,
    classification: &Classification,
    dspy_steps: Vec<Step>,
) -> PipelineOutput {
    let fast_answer = build_fast(ctx, classification);
    let (mut steps, graphs) = build_step_by_step(ctx, classification, dspy_steps);

    let main_graph = if graphs.is_empty() {
        if let Node::Math(root) = &ctx.root {
            desmos::generate_desmos(root).or_else(|| desmos::desmos_graph_for_step(0, &ctx.raw))
        } else {
            None
        }
    } else {
        None
    };

    let mut all_graphs = graphs;
    if let Some(g) = main_graph {
        all_graphs.push(g);
    }

    if let Some(ref fast_graph) = fast_answer.graph_url {
        if all_graphs.is_empty() {
            all_graphs.push(GraphEmbed {
                tool: "desmos".into(),
                state: serde_json::json!({"url": fast_graph}),
                screenshot_url: None,
            });
        }
    }

    // Attach graph URLs to relevant steps
    attach_graphs_to_steps(&mut steps, &all_graphs);

    PipelineOutput {
        fast: fast_answer,
        step_by_step: steps,
        graphs: all_graphs,
    }
}

fn build_fast(ctx: &AstContext, class: &Classification) -> FastAnswer {
    let tools_used = class.tools.clone();
    let verified = extract_verification_status(ctx);
    let graph_url = if let Node::Math(root) = &ctx.root {
        desmos::generate_desmos(root).map(|g| {
            serde_json::to_string(&g.state)
                .unwrap_or_else(|_| String::new())
        })
    } else {
        None
    };

    let answer = match &ctx.raw {
        raw if raw.is_empty() => "No input provided".into(),
        raw if raw.starts_with("[Image:") => "Image received — awaiting text extraction".into(),
        raw => format!("Problem received: {raw}"),
    };

    FastAnswer {
        answer,
        verified,
        tools_used,
        graph_url,
    }
}

fn extract_verification_status(ctx: &AstContext) -> Option<bool> {
    match &ctx.root {
        Node::Math(m) => m.proof.as_ref().map(|p| p.verified),
        _ => None,
    }
}

fn build_step_by_step(
    ctx: &AstContext,
    classification: &Classification,
    dspy_steps: Vec<Step>,
) -> (Vec<Step>, Vec<GraphEmbed>) {
    let mut steps = vec![];
    let mut graphs = vec![];

    // Step 0: Classification
    steps.push(crate::classify::classification_step(classification));

    // Step 1: Input parsing info
    steps.push(Step {
        index: 1,
        text: format!(
            "Parsed input as {:?} format — {} characters",
            ctx.input_format,
            ctx.raw.len()
        ),
        tool: "parser".into(),
        operation: Some("parse".into()),
        result: Some(format!("{:?}", ctx.input_format)),
        definitions: vec![],
        theorems: vec![],
        verified: Some(false),
        graph_url: None,
    });

    // Step 2: Graph generation
    if let Node::Math(root) = &ctx.root {
        if let Some(g) = desmos::generate_desmos(root) {
            steps.push(Step {
                index: 2,
                text: "Generated interactive Desmos graph".into(),
                tool: "desmos".into(),
                operation: Some("graph".into()),
                result: Some("Desmos calculator state".into()),
                definitions: vec![],
                theorems: vec![],
                verified: Some(false),
                graph_url: Some(embed_state_to_url(&g.state)),
            });
            graphs.push(g);
        }
    }

    // Step 3: Verification status
    if let Node::Math(root) = &ctx.root {
        if let Some(ref proof) = root.proof {
            let status = if proof.verified {
                "Lean 4 verification passed — theorem is type-correct".into()
            } else if proof.errors.is_empty() {
                "Lean 4 verification: the statement is well-typed".into()
            } else {
                format!("Lean 4 verification: {} errors found", proof.errors.len())
            };
            steps.push(Step {
                index: 2 + steps.len() as u32 - 2,
                text: status,
                tool: "lean".into(),
                operation: Some("proof_check".into()),
                result: Some(if proof.verified {
                    "verified".into()
                } else {
                    "unverified".into()
                }),
                definitions: vec![Definition {
                    term: "Lean 4".into(),
                    meaning: "A proof assistant and programming language where every theorem is machine-checked.".into(),
                }],
                theorems: proof
                    .theorem_name
                    .iter()
                    .map(|n| n.clone())
                    .collect(),
                verified: Some(proof.verified),
                graph_url: None,
            });
        }
    }

    // Append DSPy-generated steps (renumbered)
    let offset = steps.len() as u32;
    for (i, mut step) in dspy_steps.into_iter().enumerate() {
        step.index = offset + i as u32;
        steps.push(step);
    }

    (steps, graphs)
}

fn attach_graphs_to_steps(steps: &mut [Step], graphs: &[GraphEmbed]) {
    if graphs.is_empty() {
        return;
    }

    if let Some(g) = graphs.first() {
        for step in steps.iter_mut() {
            if step.tool == "desmos" && step.graph_url.is_none() {
                step.graph_url = Some(embed_state_to_url(&g.state));
            }
        }
    }
}

fn embed_state_to_url(state: &serde_json::Value) -> String {
    let encoded = super::desmos::urlencoding(
        &serde_json::to_string(state).unwrap_or_default(),
    );
    format!("https://www.desmos.com/calculator?state={encoded}")
}

/// Format parsed steps into learning-oriented definitions.
pub fn make_definition(term: &str, meaning: &str) -> Definition {
    Definition {
        term: term.into(),
        meaning: meaning.into(),
    }
}

/// Build canonical step for a tool operation.
pub fn tool_step(
    index: u32,
    tool: &str,
    operation: &str,
    result: &str,
    verified: bool,
) -> Step {
    Step {
        index,
        text: format!("{tool}: {operation} → {result}"),
        tool: tool.into(),
        operation: Some(operation.into()),
        result: Some(result.into()),
        definitions: vec![],
        theorems: vec![],
        verified: Some(verified),
        graph_url: None,
    }
}
