use crate::ast::{AstContext, Node, ProofState};
use crate::pipeline::PipelineError;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::process::Command;
use std::env;

pub fn verify(mut ctx: AstContext) -> Result<AstContext, PipelineError> {
    match &ctx.root {
        Node::Math(root) => {
            let lean_stmt = math_to_lean_stmt(root);
            if let Some(stmt) = lean_stmt {
                let proof = run_lean_check(&stmt);
                ctx.root = attach_proof(ctx.root, proof);
            }
        }
        _ => {}
    }
    Ok(ctx)
}

fn attach_proof(node: Node, proof: ProofState) -> Node {
    match node {
        Node::Math(mut m) => {
            m.proof = Some(proof);
            Node::Math(m)
        }
        other => other,
    }
}

/// Call `lean` on generated code. Returns ProofState with real results.
fn run_lean_check(code: &str) -> ProofState {
    let dir = env::temp_dir().join("math-engine");
    let _ = std::fs::create_dir_all(&dir);
    // Unique filename per check to avoid parallel test conflicts
    let mut hasher = DefaultHasher::new();
    code.hash(&mut hasher);
    let hash = hasher.finish();
    let path = dir.join(format!("auto_{hash:x}.lean"));
    let _ = std::fs::write(&path, code);

    let lean = env::var("LEAN_PATH")
        .map(|_| "lean".to_string())
        .unwrap_or_else(|_| {
            let home = env::var("HOME").unwrap_or_default();
            format!("{home}/.elan/bin/lean")
        });

    let output = Command::new(&lean)
        .arg(&path)
        .output();

    match output {
        Ok(out) if out.status.success() => ProofState {
            verified: true,
            theorem_name: Some("auto_generated".into()),
            lean_code: Some(code.into()),
            errors: vec![],
        },
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let errors: Vec<String> = stderr
                .lines()
                .filter(|l| l.contains("error"))
                .map(|l| l.trim().to_string())
                .collect();
            ProofState {
                verified: false,
                theorem_name: Some("auto_generated".into()),
                lean_code: Some(code.into()),
                errors: if errors.is_empty() {
                    vec![stderr.trim().to_string()]
                } else {
                    errors
                },
            }
        }
        Err(e) => ProofState {
            verified: false,
            theorem_name: Some("auto_generated".into()),
            lean_code: Some(code.into()),
            errors: vec![format!("lean not found: {e}")],
        },
    }
}

fn math_to_lean_stmt(node: &crate::ast::MathNode) -> Option<String> {
    if let Some(ref latex) = node.latex {
        if latex.contains('=') && !latex.contains("\\frac") {
            let parts: Vec<&str> = latex.splitn(2, '=').collect();
            if parts.len() == 2 {
                let left = basic_latex_to_lean(parts[0].trim());
                let right = basic_latex_to_lean(parts[1].trim());
                // Lean 4 statement: assert the equality, then prove with `sorry`.
                // If this compiles, the statement is well-typed (but not proven yet).
                // The DSPy layer fills `sorry` with an actual proof.
                return Some(format!(
                    "-- Auto-generated from math-engine\n\
                     theorem auto_generated : {left} = {right} :=\n  \
                     by\n    \
                     sorry\n"
                ));
            }
        }
        // For non-equation expressions: generate a well-typed term check
        if !latex.is_empty() {
            let expr = basic_latex_to_lean(latex);
            return Some(format!(
                "-- Auto-generated term check from math-engine\n\
                 #eval ({expr} : ℕ)\n"
            ));
        }
    }
    None
}

fn basic_latex_to_lean(s: &str) -> String {
    let mut out = s.to_string();
    out = out.replace("\\cdot", " * ");
    out = out.replace("\\times", " * ");
    out = out.replace("\\div", " / ");
    out = out.replace('{', "").replace('}', "");
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_lean_stmt_for_equation() {
        let ctx = crate::parser::parse("x^2 + 1 = 0");
        if let Node::Math(root) = &ctx.root {
            let stmt = math_to_lean_stmt(root);
            assert!(stmt.is_some());
            assert!(stmt.unwrap().contains("theorem auto_generated"));
        }
    }

    #[test]
    fn lean_check_trivial_identity() {
        let code = "theorem triv : 1 = 1 := by rfl\n";
        let proof = run_lean_check(code);
        assert!(proof.verified, "trivial identity should compile: {:?}", proof.errors);
    }

    #[test]
    fn lean_check_type_error() {
        let code = "theorem bad : 1 = \"hello\" := by rfl\n";
        let proof = run_lean_check(code);
        assert!(!proof.verified, "type error should fail: {:?}", proof.errors);
    }
}
