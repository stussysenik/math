# Math Engine

A universal mathematical engine that doesn't guess — it verifies. Every output carries a machine-checked proof via Lean 4.

**Past attempts that led here:**
1. [math_reader](https://github.com/stussysenik/math_reader) — OCR pipeline
2. [phoenix-math-stream](https://github.com/stussysenik/phoenix-math-stream) — Elixir streaming
3. [zig-elixir-math-katex](https://github.com/stussysenik/zig-elixir-math-katex) — Zig + Elixir + KaTeX
4. [math-chat](https://github.com/stussysenik/math-chat) — Chat-based math
5. [math-explainer-redwood](https://github.com/stussysenik/math-explainer-redwood) — RedwoodJS explainer

## Why This Exists

Every math AI today is an LLM-wrapper that guesses answers without proof. The user cannot know if `x=3` is correct or hallucinated. This engine closes that gap:

- **Verify**: Every solution is compiled by Lean 4. `verified: true` only when Lean accepts it.
- **Explain**: Full step-by-step walkthrough with definitions, theorem references, and embedded graphs.
- **Accumulate**: Proved theorems persist in SurrealDB. The system gets stronger with every use.
- **Multi-modal**: Text, LaTeX, image (OCR), PDF — one pipeline, any format.

## Architecture

```
User (web/cli) → POST /pipeline/run → ┌─ parse ── classify ── verify ── generate ── compose ─┐ → Dual Output
                                       │    ↑           ↑          ↑          ↑                │   { fast, step_by_step, graphs }
                                       │ LaTeX/Text   Lean 4    DSPy+NIM  Desmos/GeoGebra       │
                                       └───────────────────────────────────────────────────────┘
```

### Pipeline Stages

| Stage | Module | What It Does |
|-------|--------|-------------|
| **parse** | `parser.rs` | Text/LaTeX → typed AST. Auto-detects format. |
| **classify** | `classify.rs` | AST → ProblemType (Algebra, Calculus, DiffEq, etc.) |
| **verify** | `verify.rs` | Compiles theorem via Lean 4 subprocess. Returns ProofState. |
| **generate** | `generate.rs` | HTTP bridge to DSPy Python kernel (localhost:8000). Correction loop (k=3). |
| **compose** | `compose.rs` | Builds dual output: fast answer + step-by-step with graphs. |

### Tool Arsenal

| Problem Type | Primary Tool | Always Includes |
|-------------|-------------|----------------|
| Algebra, Equations | SymPy `solve()` | Desmos graph |
| Calculus, Integration | SymPy `integrate()` | Desmos graph |
| Differential Equations | SymPy `dsolve()` | Desmos graph |
| Linear Algebra | SymPy + Octave `eig()` | Desmos graph |
| Geometry | GeoGebra applet | Desmos graph |
| General Knowledge | Wolfram Alpha API | — |
| Proofs, Theorems | DSPy/NIM → Lean 4 | — |

### Competitive Edge

| System | Solves | Verifies | Visual | Multi-modal | Accumulates |
|--------|--------|----------|--------|-------------|-------------|
| Wolfram Alpha | ✓ | ✗ | limited | ✗ | ✗ |
| Symbolab | ✓ | ✗ | ✗ | partial | ✗ |
| Photomath | ✓ | ✗ | ✗ | image→math | ✗ |
| ChatGPT/o1 | ✓ | ✗ | ✗ | ✓ | ✗ |
| **This Engine** | **✓** | **✓ Lean 4** | **✓ Desmos+GeoGebra** | **✓ text+image+PDF** | **✓ SurrealDB** |

## Quick Start

### Prerequisites

- **Rust** 1.93+ (`rustup`)
- **Lean 4** (`elan` toolchain) — for theorem verification
- **Python kernel** (optional) — for DSPy/LLM generation at `localhost:8000`
- **Node.js** 22+ — for semantic-release tooling

### Install

```bash
# Clone and enter
git clone <repo-url> math && cd math

# Install Lean 4 (if not already)
curl -sSf https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh | sh

# Build the engine
cd math-engine && cargo build --release

# Install release tooling
cd .. && npm install
```

### Run

```bash
# Start the engine (port 3001)
cd math-engine && cargo run --release

# Health check
curl http://localhost:3001/health
# → { "status": "ok", "service": "math-engine", "version": "0.1.0" }

# Parse LaTeX
curl -X POST http://localhost:3001/parse -H 'Content-Type: application/json' -d '{"input": "\\frac{a}{b}"}'

# Full pipeline (dual output)
curl -X POST http://localhost:3001/pipeline/run -H 'Content-Type: application/json' -d '{"input": "x^2 + 2x + 1 = 0"}'

# Upload image
curl -X POST http://localhost:3001/pipeline/image -F "file=@problem.png"

# Stream progressive results via SSE
curl -X POST http://localhost:3001/pipeline/stream -H 'Content-Type: application/json' -d '{"input": "x^2 + 2x + 1 = 0"}'
```

### API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/health` | Health check with uptime |
| `GET` | `/` | Service info and available endpoints |
| `POST` | `/parse` | `{ input }` → parsed AST |
| `POST` | `/pipeline/run` | `{ input }` → `{ fast, step_by_step, graphs }` |
| `POST` | `/pipeline/image` | `multipart/form-data` file upload → full pipeline output |
| `POST` | `/pipeline/stream` | `{ input }` → SSE stream: parse → classify → verify → step events → complete |

### Example Response

```json
{
  "fast": {
    "answer": "x = -1",
    "verified": true,
    "tools_used": ["sympy", "desmos", "dspy", "lean"],
    "graph_url": "https://www.desmos.com/calculator?state=..."
  },
  "step_by_step": [
    {
      "index": 0,
      "text": "Classified as Algebraic equation (basic) — routing to: sympy, desmos, dspy, lean",
      "tool": "classify",
      "verified": false
    },
    {
      "index": 1,
      "text": "Parsed input as text format — 16 characters",
      "tool": "parser"
    },
    {
      "index": 2,
      "text": "Generated interactive Desmos graph",
      "tool": "desmos",
      "graph_url": "https://www.desmos.com/calculator?state=..."
    }
  ],
  "graphs": [
    {
      "tool": "desmos",
      "state": { "version": 11, "expressions": { "list": [...] } }
    }
  ]
}
```

## Project Structure

```
math/
├── math-engine/           # Rust binary — the engine
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs        # Entry point (tokio + axum)
│       ├── ast.rs         # Universal AST types (Node, Step, PipelineOutput)
│       ├── parser.rs      # LaTeX/text tokenizer → AST
│       ├── classify.rs    # Problem type classification
│       ├── verify.rs      # Lean 4 subprocess verification
│       ├── generate.rs    # DSPy HTTP bridge + correction loop
│       ├── desmos.rs      # Desmos/GeoGebra graph generation
│       ├── extract.rs     # Image metadata extraction (PNG, JPEG, GIF, WebP)
│       ├── compose.rs     # Dual output (fast + step-by-step)
│       ├── pipeline.rs    # Pipeline orchestration
│       └── server.rs      # Axum HTTP server (routes, SSE)
├── openspec/              # OpenSpec design artifacts
│   └── changes/math-engine-core/
│       ├── proposal.md    # Why and what
│       ├── design.md      # C4 diagrams, decisions, competitive analysis
│       ├── tasks.md       # 30 implementation tasks
│       └── specs/         # 8 capability specs
├── .github/workflows/     # CI/CD
│   └── release.yml        # Semantic release workflow
├── .husky/                # Git hooks
│   └── commit-msg         # Commitlint (conventional commits)
├── package.json           # Semantic-release + commitlint tooling
└── README.md
```

## Development

### Conventional Commits

This project uses [semantic-release](https://semantic-release.gitbook.io/) with [conventional commits](https://www.conventionalcommits.org/):

```
feat: add image pipeline endpoint
fix: correct JPEG dimension extraction
docs: update API reference
chore: upgrade dependencies
```

Husky enforces this via `commitlint` on every commit.

### Running Tests

```bash
cd math-engine && cargo test
```

### Lean 4 Setup

The engine requires `lean` on your PATH (installed via `elan`). On first run, the verify step will:
1. Write a `.lean` file to `$TMPDIR/math-engine/`
2. Invoke `lean` on it
3. Parse the result into `ProofState`

Without Lean, verification returns `unavailable` gracefully.

### DSPy Python Kernel

The generation step calls `POST http://localhost:8000/kernel/run/text`. When unavailable, the engine gracefully degrades with a "kernel unavailable" notice.

## Priorities (from OpenSpec)

| Priority | Feature | Status |
|----------|---------|--------|
| 1 | Image pipeline (`/pipeline/image`) | ✓ |
| 2 | Step-by-step with definitions | ✓ |
| 3 | DSPy bridge + correction loop | ✓ |
| 4 | Desmos graph generation | ✓ |
| 5 | Theorem store (SurrealDB) | todo |
| 6 | Frontend integration | todo |
| 7 | Lean static FFI | todo |

## License

MIT
