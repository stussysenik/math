use crate::ast::{AstContext, MathKind, MathNode, Node, Step};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProblemType {
    Arithmetic,
    Algebra,
    LinearAlgebra,
    Calculus,
    DiffEq,
    ComplexAnalysis,
    RealAnalysis,
    GraphTheory,
    Topology,
    AbstractAlgebra,
    NumberTheory,
    Probability,
    Statistics,
    Optimization,
    NumericalMethods,
    Geometry,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Classification {
    pub problem_type: ProblemType,
    pub difficulty: String,
    pub description: String,
    pub tools: Vec<String>,
}

/// Classify the AST into a problem type and produce the first step.
pub fn classify(ctx: &AstContext) -> Classification {
    let mut class = match &ctx.input_format {
        crate::ast::InputFormat::ImageOcr | crate::ast::InputFormat::PdfExtract => Classification {
            problem_type: ProblemType::Unknown,
            difficulty: "unknown".into(),
            description: "Multimodal input — awaiting text extraction".into(),
            tools: vec!["vision".into()],
        },
        _ => Classification {
            problem_type: ProblemType::Unknown,
            difficulty: "basic".into(),
            description: String::new(),
            tools: vec![],
        },
    };

    if let Node::Math(root) = &ctx.root {
        class = classify_math_node(root);
    }

    class
}

fn classify_math_node(node: &MathNode) -> Classification {
    let hints = collect_hints(node);
    let pt = infer_type(&hints);

    let description = match &pt {
        ProblemType::Algebra => "Algebraic equation or expression".into(),
        ProblemType::Calculus => "Calculus — integration or differentiation".into(),
        ProblemType::DiffEq => "Differential equation".into(),
        ProblemType::LinearAlgebra => "Linear algebra — matrices or vectors".into(),
        ProblemType::Geometry => "Geometric construction or measurement".into(),
        ProblemType::Arithmetic => "Arithmetic computation".into(),
        _ => "General mathematical problem".into(),
    };

    let tools = match &pt {
        ProblemType::Algebra | ProblemType::Calculus | ProblemType::DiffEq | ProblemType::LinearAlgebra => {
            vec!["sympy".into(), "desmos".into(), "dspy".into(), "lean".into()]
        }
        ProblemType::Geometry => {
            vec!["desmos".into(), "geogebra".into(), "dspy".into()]
        }
        ProblemType::Arithmetic => {
            vec!["sympy".into(), "desmos".into()]
        }
        _ => {
            vec!["dspy".into(), "lean".into(), "desmos".into()]
        }
    };

    let difficulty = {
        let h: Vec<&str> = hints.iter().map(|s| s.as_str()).collect();
        if h.contains(&"integral") || h.contains(&"derivative") || h.contains(&"differential") {
            "intermediate"
        } else if h.contains(&"matrix") || h.contains(&"eigenvalue") {
            "intermediate"
        } else {
            "basic"
        }
    };

    Classification {
        problem_type: pt,
        difficulty: difficulty.into(),
        description,
        tools,
    }
}

fn collect_hints(node: &MathNode) -> Vec<String> {
    let mut hints = vec![];

    if let Some(ref raw) = node.latex {
        let lower = raw.to_lowercase();
        if lower.contains("\\frac") { hints.push("fraction".into()); }
        if lower.contains("\\int") { hints.push("integral".into()); }
        if lower.contains("\\sum") { hints.push("sum".into()); }
        if lower.contains("\\prod") { hints.push("product".into()); }
        if lower.contains("\\lim") { hints.push("limit".into()); }
        if lower.contains("\\sqrt") { hints.push("sqrt".into()); }
        if lower.contains('=') { hints.push("equation".into()); }
        if lower.contains("dx") || lower.contains("dy") { hints.push("differential".into()); }
        if lower.contains("\\frac{d") || lower.contains("derivative") { hints.push("derivative".into()); }
        if lower.contains("matrix") || lower.contains("\\begin{pmatrix}") || lower.contains("\\begin{bmatrix}") {
            hints.push("matrix".into());
        }
        if lower.contains("eigenvalue") || lower.contains("eigenvector") {
            hints.push("eigenvalue".into());
        }
        if lower.contains("sin") || lower.contains("cos") || lower.contains("tan") || lower.contains("theta") {
            hints.push("trigonometry".into());
        }
        if lower.contains("triangle") || lower.contains("circle") || lower.contains("angle") {
            hints.push("geometry".into());
        }
        if lower.bytes().all(|b| b.is_ascii_digit() || b == b'+' || b == b'-' || b == b'*' || b == b'/' || b == b' ' || b == b'.') {
            hints.push("arithmetic".into());
        }
    }

    for child in &node.children {
        if let Node::Math(m) = child {
            match m.kind {
                MathKind::Integral => hints.push("integral".into()),
                MathKind::Sum => hints.push("sum".into()),
                MathKind::Product => hints.push("product".into()),
                MathKind::Limit => hints.push("limit".into()),
                MathKind::Sqrt => hints.push("sqrt".into()),
                MathKind::Fraction => hints.push("fraction".into()),
                MathKind::Matrix => hints.push("matrix".into()),
                _ => {}
            }
        }
    }

    hints
}

fn infer_type(hints: &[String]) -> ProblemType {
    let has = |s: &str| hints.iter().any(|h| h.as_str() == s);

    if has("integral") || has("derivative") || has("differential") || has("limit") {
        if has("differential") || has("derivative") {
            ProblemType::DiffEq
        } else {
            ProblemType::Calculus
        }
    } else if has("matrix") || has("eigenvalue") {
        ProblemType::LinearAlgebra
    } else if has("geometry") || has("trigonometry") {
        ProblemType::Geometry
    } else if has("arithmetic") {
        ProblemType::Arithmetic
    } else if has("equation") {
        ProblemType::Algebra
    } else {
        ProblemType::Unknown
    }
}

/// Build Step 0 from classification.
pub fn classification_step(class: &Classification) -> Step {
    Step {
        index: 0,
        text: format!(
            "Classified as {} ({}) — routing to: {}",
            class.description,
            class.difficulty,
            class.tools.join(", ")
        ),
        tool: "classify".into(),
        operation: Some("problem_classification".into()),
        result: Some(format!("{:?}", class.problem_type)),
        definitions: vec![],
        theorems: vec![],
        verified: Some(false),
        graph_url: None,
    }
}
