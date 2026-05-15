## Why

Every math AI today is an LLM-wrapper: it guesses answers without proof. The user cannot know if `x=3` is correct or hallucinated. This applies equally to layout engines, typography calculators, and design token generators — they all compute without guarantees. We need a **universal pipeline where every output carries a machine-checked proof**, generalizable across domains by swapping grammars and theorem libraries.

## What Changes

- **Multi-modal input**: text, LaTeX, images (OCR → AST), PDFs — one pipeline, any format
- **Universal AST**: single `Node` enum spanning math, layout, typography, design — adding a domain means adding a variant, not changing the engine
- **Lean 4 verification**: every mathematical claim is compiled by Lean; `verified: true` only when Lean accepts it (no `sorry`)
- **DSPy generation**: typed LLM prompts generate candidate solutions; Lean feedback drives correction loops; NVIDIA NIM as primary inference backend via existing Python kernel
- **Theorem database (SurrealDB)**: proved theorems accumulate as a graph — future queries retrieve and reuse existing proofs
- **Pure functional pipeline**: `parse >>= classify >>= route >>= verify >>= generate >>= compose` — stateless, composable, testable
- **Single binary**: Rust host, Lean 4 statically linked (crush PR pattern), SurrealDB embedded, axum HTTP server
- **Math tool arsenal**: SymPy (symbolic algebra/calculus), Desmos (interactive graphs), GeoGebra (geometry), Wolfram Alpha API (computational knowledge), GNU Octave (numerical methods) — each as a routable backend
- **Dual output**: every response offers (1) fastest/best solution and (2) full first-principles step-by-step explanation with embedded graphs
- **NVIDIA NIM inference**: existing DSPy setup with `meta/llama-3.1-70b-instruct` as default, swappable to any NIM model

## Capabilities

### New Capabilities
- `universal-parser`: Multi-format input (text, LaTeX, image, PDF) → typed AST. Auto-detects format. Grammar-agnostic design enables tree-sitter grammars for layout, typography, CSS, etc.
- `lean-verification`: AST → Lean 4 theorem → compile check → `ProofState { verified, errors, lean_code }`. Well-typed-but-unproven (`sorry`) counts as unverified. Only machine-checked proofs pass.
- `dspy-generation`: Parsed AST → DSPy ChainOfThought via NVIDIA NIM (HTTP to Python kernel) → candidate solution/proof → fed back to Lean. Correction loop: Lean errors → DSPy retry (k=3).
- `theorem-store`: Proved theorems persisted in SurrealDB with dependency edges. Vector search for relevant theorems. The graph grows multiplicatively — each proof strengthens future capabilities.
- `multi-modal-input`: Image upload → OCR (vision LLM or Tesseract) → extracted math/layout → AST. PDF upload → text extraction → AST. Same pipeline handles all.
- `pipeline-api`: HTTP/WebSocket/SSE API exposing the full pipeline with progressive streaming.
- `tool-bridge`: Smart routing of problems to the right computational backend — SymPy for symbolic algebra/calculus/ODEs, Desmos for interactive graphs, GeoGebra for geometry constructions, Wolfram Alpha for computational knowledge, GNU Octave for numerical methods. Every solution includes embedded graph URLs.
- `dual-output`: Every response contains `fast` (the direct verified answer) and `step_by_step` (first-principles explanation with each step annotated by which tool produced it, Lean verification status per step, and embedded Desmos/GeoGebra graph URLs).

### Modified Capabilities
_None — this is a greenfield engine spec._

## Impact

- **Code**: New Rust crate `math-engine/` (747 LOC scaffolded), new Lean 4 project `lean/` (Lake + Mathlib), existing Python kernel (`/Users/s3nik/Downloads/math/kernel/`) consumed as DSPy service
- **Dependencies**: axum, tokio, serde, surrealdb, tree-sitter, Lean 4.29.1 (static link), reqwest (DSPy bridge), SymPy (Python), Desmos API (JS embed), Wolfram Alpha API (REST), GeoGebra Apps API (JS embed)
- **Existing system**: Python FastAPI kernel remains as DSPy backend with NVIDIA NIM; XState machines and React frontend consume this engine's API; Desmos/GeoGebra embeds rendered in the web frontend
- **Breaking**: None — the engine exposes a new API; existing `/kernel/run/text` endpoints are unchanged
