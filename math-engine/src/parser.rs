use crate::ast::{AstContext, InputFormat, MathKind, MathNode, Node};
use uuid::Uuid;

/// Parse raw input into an AST context.
/// Auto-detects LaTeX vs plain text. Image/PDF stubbed for now.
pub fn parse(raw: &str) -> AstContext {
    let input_format = detect_format(raw);
    let root = match input_format {
        InputFormat::Latex => parse_latex(raw),
        InputFormat::Text => parse_text(raw),
        _ => parse_text(raw),
    };

    AstContext {
        id: Uuid::new_v4().to_string(),
        input_format,
        root,
        raw: raw.to_string(),
        errors: vec![],
        image_meta: None,
    }
}

fn detect_format(raw: &str) -> InputFormat {
    let stripped = raw.trim();
    let latex_indicators = [
        "\\frac", "\\int", "\\sum", "\\prod", "\\lim", "\\begin", "\\end",
        "\\alpha", "\\beta", "\\gamma", "\\delta", "\\theta", "\\pi",
        "\\sqrt", "\\vec", "\\hat", "\\bar", "^{", "_{", "$$", "$",
    ];
    if latex_indicators.iter().any(|&ind| stripped.contains(ind)) {
        InputFormat::Latex
    } else {
        InputFormat::Text
    }
}

fn strip_delimiters(raw: &str) -> &str {
    let s = raw.trim();
    for delim in ["$$", "$"] {
        if s.starts_with(delim) && s.ends_with(delim) && s.len() > delim.len() * 2 {
            return &s[delim.len()..s.len() - delim.len()];
        }
    }
    s
}

fn parse_latex(raw: &str) -> Node {
    let stripped = strip_delimiters(raw);
    let tokens = tokenize(stripped);
    let children: Vec<Node> = tokens.iter().map(|t| classify_token(t)).collect();

    let mut structure_hints: Vec<String> = vec![];
    for child in &children {
        if let Node::Math(m) = child {
            match m.kind {
                MathKind::Fraction | MathKind::Integral | MathKind::Sum
                | MathKind::Product | MathKind::Limit => {
                    structure_hints.push(format!("{:?}", m.kind));
                }
                MathKind::Greek => {
                    if let Some(ref v) = m.value {
                        structure_hints.push(format!("greek({v})"));
                    }
                }
                _ => {}
            }
        }
    }

    Node::Math(MathNode {
        kind: MathKind::Expression,
        value: Some(stripped.to_string()),
        latex: Some(stripped.to_string()),
        children,
        proof: None,
    })
}

fn parse_text(raw: &str) -> Node {
    let text = raw.trim();
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let children: Vec<Node> = tokens
        .iter()
        .map(|&t| {
            Node::Math(MathNode {
                kind: MathKind::Word,
                value: Some(t.to_string()),
                latex: Some(t.to_string()),
                children: vec![],
                proof: None,
            })
        })
        .collect();

    Node::Math(MathNode {
        kind: MathKind::TextExpression,
        value: Some(text.to_string()),
        latex: Some(text.to_string()),
        children,
        proof: None,
    })
}

fn tokenize(latex: &str) -> Vec<String> {
    let mut tokens = vec![];
    let chars: Vec<char> = latex.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        if c == '\\' {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            if i == start + 1 && i < chars.len() {
                tokens.push(format!("\\{}", chars[i]));
                i += 1;
            } else {
                tokens.push(chars[start..i].iter().collect());
            }
        } else if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            tokens.push(chars[start..i].iter().collect());
        } else if c.is_alphabetic() {
            tokens.push(c.to_string());
            i += 1;
        } else {
            tokens.push(c.to_string());
            i += 1;
        }
    }

    tokens
}

fn classify_token(token: &str) -> Node {
    if token.starts_with('\\') {
        let kind = classify_latex_command(token);
        return Node::Math(MathNode {
            kind,
            value: Some(token.to_string()),
            latex: Some(token.to_string()),
            children: vec![],
            proof: None,
        });
    }

    if let Ok(_n) = token.parse::<f64>() {
        return Node::Math(MathNode {
            kind: MathKind::Number,
            value: Some(token.to_string()),
            latex: Some(token.to_string()),
            children: vec![],
            proof: None,
        });
    }

    if token.len() == 1 && token.chars().next().unwrap().is_alphabetic() {
        return Node::Math(MathNode {
            kind: MathKind::Variable,
            value: Some(token.to_string()),
            latex: Some(token.to_string()),
            children: vec![],
            proof: None,
        });
    }

    let kind = match token {
        "+" | "-" | "*" | "/" | "=" | "<" | ">" | "!" => MathKind::Operator,
        "^" => MathKind::Superscript,
        "_" => MathKind::Subscript,
        "{" | "}" | "(" | ")" | "[" | "]" => MathKind::Delimiter,
        _ => MathKind::Unknown,
    };

    Node::Math(MathNode {
        kind,
        value: Some(token.to_string()),
        latex: Some(token.to_string()),
        children: vec![],
        proof: None,
    })
}

fn classify_latex_command(cmd: &str) -> MathKind {
    match cmd {
        "\\frac" => MathKind::Fraction,
        "\\sqrt" => MathKind::Sqrt,
        "\\int" => MathKind::Integral,
        "\\sum" => MathKind::Sum,
        "\\prod" => MathKind::Product,
        "\\lim" => MathKind::Limit,
        "\\infty" => MathKind::Unknown,
        c if c.starts_with("\\alpha")
            || c.starts_with("\\beta")
            || c.starts_with("\\gamma")
            || c.starts_with("\\delta")
            || c.starts_with("\\epsilon")
            || c.starts_with("\\theta")
            || c.starts_with("\\lambda")
            || c.starts_with("\\mu")
            || c.starts_with("\\pi")
            || c.starts_with("\\sigma")
            || c.starts_with("\\phi")
            || c.starts_with("\\omega") =>
        {
            MathKind::Greek
        }
        "\\cdot" | "\\times" | "\\div" | "\\pm" | "\\leq" | "\\geq" | "\\neq"
        | "\\approx" | "\\equiv" => MathKind::Operator,
        "\\begin" | "\\end" => MathKind::Delimiter,
        "\\vec" | "\\hat" | "\\bar" => MathKind::Unknown,
        _ => MathKind::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_latex_frac() {
        assert_eq!(detect_format("\\frac{a}{b}"), InputFormat::Latex);
    }

    #[test]
    fn detect_plain_text() {
        assert_eq!(detect_format("hello world"), InputFormat::Text);
    }

    #[test]
    fn parse_frac_expression() {
        let ctx = parse("\\frac{a}{b}");
        assert_eq!(ctx.input_format, InputFormat::Latex);
        if let Node::Math(root) = &ctx.root {
            assert_eq!(root.kind, MathKind::Expression);
            assert!(root.children.len() >= 3); // \frac, a, b
        } else {
            panic!("Expected Math node");
        }
    }

    #[test]
    fn parse_quadratic() {
        let ctx = parse("x^2 + 2x + 1 = 0");
        assert_eq!(ctx.input_format, InputFormat::Text);
        if let Node::Math(root) = &ctx.root {
            assert_eq!(root.kind, MathKind::TextExpression);
        } else {
            panic!("Expected Math node");
        }
    }

    #[test]
    fn tokenize_frac() {
        let tokens = tokenize("\\frac{a}{b}");
        assert!(tokens.contains(&"\\frac".to_string()));
        assert!(tokens.contains(&"a".to_string()));
        assert!(tokens.contains(&"b".to_string()));
    }

    #[test]
    fn strip_dollar_delimiters() {
        assert_eq!(strip_delimiters("$x^2$"), "x^2");
        assert_eq!(strip_delimiters("$$\\frac{a}{b}$$"), "\\frac{a}{b}");
    }
}
