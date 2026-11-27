# math

An Axum pipeline that answers with Lean-checked proofs, not guesses.

**Reviewed 2026-11-27** · 2026-05-02 → 2026-08-20 · 4 commits

- **What it is** — Rust HTTP engine with parse, classify, verify, generate and compose stages
- **Focus** — Math AIs that return confident answers nobody can check
- **Learning outcome** — Query by text, LaTeX, image or PDF and get a fast answer plus a stepped, graphed derivation
- **Innovation** — `verified: true` comes only from a Lean 4 subprocess; a DSPy/NIM loop retries up to k=3 against that same gate
- **Build** — 110 days, 4 commits

## Screenshots / evidence

No captured visual surface — Rust HTTP service; no screenshots committed

## Run

```bash
cd math-engine && cargo build --release
cd math-engine && cargo run --release
curl http://localhost:3001/health
curl -X POST http://localhost:3001/pipeline/run -H 'Content-Type: application/json' -d '{"input": "x^2 + 2x + 1 = 0"}'
```

## Details

Proved theorems persist in SurrealDB; `/pipeline/stream` emits SSE stage events. SymPy covers algebra and calculus, GeoGebra and Desmos supply graphs.
