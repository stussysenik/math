use serde::{Deserialize, Serialize};

/// Universal AST node — one tree for math, layout, typography, design.
/// Adding a new domain means adding a variant, not changing the engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "domain")]
pub enum Node {
    #[serde(rename = "math")]
    Math(MathNode),
    #[serde(rename = "layout")]
    Layout(LayoutNode),
    #[serde(rename = "typography")]
    Typography(TypoNode),
    #[serde(rename = "design")]
    Design(DesignNode),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MathNode {
    pub kind: MathKind,
    pub value: Option<String>,
    pub latex: Option<String>,
    pub children: Vec<Node>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof: Option<ProofState>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MathKind {
    Expression,
    Fraction,
    Sqrt,
    Integral,
    Sum,
    Product,
    Limit,
    Equation,
    Number,
    Variable,
    Operator,
    Greek,
    Subscript,
    Superscript,
    Matrix,
    Delimiter,
    TextExpression,
    Word,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutNode {
    pub kind: LayoutKind,
    pub properties: serde_json::Value,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutKind {
    Grid,
    Stack,
    Spacer,
    Container,
    Text,
    Image,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypoNode {
    pub kind: TypoKind,
    pub value: Option<String>,
    pub properties: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypoKind {
    Scale,
    Font,
    Weight,
    Size,
    Leading,
    Pair,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignNode {
    pub kind: DesignKind,
    pub value: Option<String>,
    pub token: Option<String>,
    pub properties: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesignKind {
    Color,
    Spacing,
    Shadow,
    Radius,
    Token,
}

/// Proof state carried on math nodes through the pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProofState {
    pub verified: bool,
    pub theorem_name: Option<String>,
    pub lean_code: Option<String>,
    pub errors: Vec<String>,
}

/// Wraps everything that flows through the pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AstContext {
    pub id: String,
    pub input_format: InputFormat,
    pub root: Node,
    pub raw: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_meta: Option<ImageMeta>,
}

/// Metadata extracted from uploaded images.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageMeta {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub size_bytes: u64,
}

/// A single step in the learning-oriented output.
/// Each step teaches — not just computes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub index: u32,
    pub text: String,
    pub tool: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub definitions: Vec<Definition>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub theorems: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graph_url: Option<String>,
}

/// A mathematical definition referenced in a step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Definition {
    pub term: String,
    pub meaning: String,
}

/// Dual output: fast answer + step-by-step learning walkthrough.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineOutput {
    pub fast: FastAnswer,
    pub step_by_step: Vec<Step>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub graphs: Vec<GraphEmbed>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FastAnswer {
    pub answer: String,
    pub verified: Option<bool>,
    pub tools_used: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graph_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEmbed {
    pub tool: String, // "desmos" | "geogebra"
    pub state: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputFormat {
    Latex,
    Text,
    ImageOcr,
    PdfExtract,
}
