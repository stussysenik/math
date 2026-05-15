use crate::ast::{GraphEmbed, MathNode};
use serde_json::{json, Value};

/// Generate Desmos calculator state JSON from a parsed expression.
/// Every math problem gets at least one Desmos graph.
pub fn generate_desmos(node: &MathNode) -> Option<GraphEmbed> {
    let expr = extract_expression(node)?;

    let mut expressions: Vec<Value> = vec![json!({
        "id": "graph1",
        "latex": expr,
        "color": "#2d70b3",
        "lineStyle": "SOLID"
    })];

    if expr.contains('=') {
        let parts: Vec<&str> = expr.splitn(2, '=').collect();
        if parts.len() == 2 {
            expressions.push(json!({
                "id": "lhs",
                "latex": parts[0].trim(),
                "color": "#c74440",
                "lineStyle": "DASHED"
            }));
            expressions.push(json!({
                "id": "rhs",
                "latex": parts[1].trim(),
                "color": "#2d70b3",
                "lineStyle": "DASHED"
            }));
        }
    }

    let state = json!({
        "version": 11,
        "randomSeed": "a1b2c3d4e5",
        "graph": {
            "viewport": {
                "xmin": -10,
                "xmax": 10,
                "ymin": -10,
                "ymax": 10
            }
        },
        "expressions": {
            "list": expressions
        }
    });

    let embed_url = format!(
        "https://www.desmos.com/calculator?state={}",
        urlencoding(&serde_json::to_string(&state).unwrap_or_default())
    );

    Some(GraphEmbed {
        tool: "desmos".into(),
        state,
        screenshot_url: Some(embed_url),
    })
}

/// Generate a Desmos graph for a specific step, like showing a discriminant.
pub fn desmos_graph_for_step(_step_index: u32, expression: &str) -> Option<GraphEmbed> {
    let state = json!({
        "version": 11,
        "randomSeed": "s1e2e3d4",
        "graph": {
            "viewport": { "xmin": -10, "xmax": 10, "ymin": -10, "ymax": 10 }
        },
        "expressions": {
            "list": [
                { "id": "main", "latex": expression, "color": "#2d70b3", "lineStyle": "SOLID" }
            ]
        }
    });

    Some(GraphEmbed {
        tool: "desmos".into(),
        state,
        screenshot_url: None,
    })
}

fn extract_expression(node: &MathNode) -> Option<String> {
    node.latex.clone().or_else(|| node.value.clone())
}

/// Generate a GeoGebra embed URL for geometry problems.
pub fn generate_geogebra(node: &MathNode) -> Option<GraphEmbed> {
    let expr = extract_expression(node)?;
    let encoded = urlencoding(&expr);

    let embed_url = format!("https://www.geogebra.org/classic?command={encoded}");

    Some(GraphEmbed {
        tool: "geogebra".into(),
        state: json!({ "url": embed_url, "input": expr }),
        screenshot_url: None,
    })
}

pub fn urlencoding(s: &str) -> String {
    let mut result = String::with_capacity(s.len() * 3);
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(byte as char);
            }
            b' ' => result.push('+'),
            _ => {
                result.push('%');
                result.push_str(&format!("{byte:02X}"));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{MathKind, MathNode, Node};

    #[test]
    fn generates_desmos_for_quadratic() {
        let node = MathNode {
            kind: MathKind::Expression,
            value: Some("x^2 + 2x + 1".into()),
            latex: Some("x^{2} + 2x + 1".into()),
            children: vec![],
            proof: None,
        };
        let graph = generate_desmos(&node);
        assert!(graph.is_some());
        assert_eq!(graph.unwrap().tool, "desmos");
    }

    #[test]
    fn generates_desmos_for_equation() {
        let node = MathNode {
            kind: MathKind::Equation,
            value: Some("x^2 + 2x + 1 = 0".into()),
            latex: Some("x^{2} + 2x + 1 = 0".into()),
            children: vec![],
            proof: None,
        };
        let graph = generate_desmos(&node);
        let g = graph.unwrap();
        let state = g.state;
        let list = state["expressions"]["list"].as_array().unwrap();
        assert!(list.len() >= 3); // main + lhs + rhs
    }
}
