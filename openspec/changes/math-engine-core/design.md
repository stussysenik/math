## Context

The codebase has a working Python kernel (`/Users/s3nik/Downloads/math/`) built on DSPy + FastAPI with XState-driven React frontend. It handles math tutoring via LLM calls. The gap: no mathematical guarantees. Every output is an LLM's best guess. The Lean ecosystem has matured — MathCode demonstrates agent-driven proof generation, ArkLib shows Lean formalizing cryptographic protocols, and the crush PR proves a production algorithm can be ported to Lean, verified, and FFI-linked back into Rust.

We have a scaffolded Rust engine (`math-engine/`) at 747 LOC with working parser, Lean verification via subprocess, and axum HTTP server. The design extends this to a full multi-modal pipeline.

---

## Architecture (C4 Model)

### Level 1: System Context

```mermaid
graph TB
    U[👤 User<br/>web app / CLI / API]
    
    subgraph ME["🔷 Math Engine (single Rust binary)"]
        style ME fill:#1a1a2e,stroke:#e94560,color:#eee
    end
    
    LEAN[🔷 Lean 4<br/>proof checker<br/>subprocess / FFI]
    DSPY[🔷 DSPy Python Kernel<br/>LLM generation<br/>localhost:8000]
    SURREAL[🔷 SurrealDB<br/>theorem graph<br/>embedded]
    VISION[🔷 Vision LLM<br/>image reasoning<br/>GPT-4V / local]

    U -->|"HTTP / SSE / WS"| ME
    ME -->|"compile .lean"| LEAN
    ME -->|"HTTP generate"| DSPY
    ME -->|"query/store"| SURREAL
    ME -->|"OCR reason"| VISION
```

### Level 2: Container

```mermaid
graph TB
    subgraph BINARY["Single Binary (Rust + Lean)"]
        direction TB
        
        HTTP["axum HTTP Server<br/>port 3001<br/>CORS, SSE, WS"]
        
        subgraph PIPELINE["Pipeline (pure fn composition)"]
            PARSE["parse<br/>Input → AST"]
            CLASSIFY["classify<br/>AST → ProblemType"]
            RETRIEVE["retrieve<br/>ProblemType → Theorems"]
            GENERATE["generate<br/>AST + Theorems → Candidate"]
            VERIFY["verify<br/>Candidate → Lean → Result"]
            COMPOSE["compose<br/>Sub-results → FinalOutput"]
            
            PARSE --> CLASSIFY
            CLASSIFY --> RETRIEVE
            RETRIEVE --> GENERATE
            GENERATE --> VERIFY
            VERIFY -->|"k ≤ 3 retries"| GENERATE
            VERIFY --> COMPOSE
        end
        
        DB["SurrealDB (embedded)<br/>theorems · sessions · graph"]
        LEAN_RT["Lean Runtime (static .a)<br/>subprocess / embedded REPL"]
        
        HTTP --> PIPELINE
        PIPELINE --> DB
        PIPELINE --> LEAN_RT
    end
    
    PYTHON["DSPy Python Kernel<br/>FastAPI :8000"]
    
    PIPELINE -.->|"HTTP (generate step)"| PYTHON
```

### Level 3: Component — The Verify Loop

```mermaid
sequenceDiagram
    actor User
    participant Parse as parse()
    participant Classify as classify()
    participant Retrieve as retrieve()
    participant Generate as generate()
    participant Verify as verify()
    participant Lean as Lean 4
    
    User->>Parse: "∫₀^∞ e^(-x²) dx = √π/2"
    Parse->>Classify: AST { kind: Equation, domain: "math" }
    Classify->>Retrieve: ProblemType::DefiniteIntegral
    Retrieve->>Retrieve: SurrealDB vector search
    Retrieve->>Generate: [gaussian_integral, error_function, substitution]
    
    loop k ≤ 3
        Generate->>Generate: DSPy ChainOfThought<br/>with retrieved theorems
        Generate->>Verify: candidate proof block
        Verify->>Lean: lean --run temp.lean
        alt Lean accepts
            Lean-->>Verify: exit 0, no errors
            Verify->>User: verified: true ✓
        else Lean rejects
            Lean-->>Verify: type mismatch at line 12
            Verify->>Generate: retry with error diagnostics
        end
    end
    
    Verify->>User: best attempt + error log
```

### Level 3: Component — Hard Problem Decomposition

```mermaid
graph TB
    INPUT["Input:<br/>PDE / graph theorem / abstract algebra"]
    
    CLASSIFY["classify()<br/>What domain?<br/>algebra | analysis | topology | graph | ..."]
    
    DECOMPOSE["decompose()<br/>Tree of sub-goals<br/>MathCode pattern"]
    
    subgraph SUB1["Sub-goal 1"]
        R1["retrieve()"] --> G1["generate()"] --> V1["verify()"]
    end
    
    subgraph SUB2["Sub-goal 2"]
        R2["retrieve()"] --> G2["generate()"] --> V2["verify()"]
    end
    
    subgraph SUBN["Sub-goal N"]
        RN["retrieve()"] --> GN["generate()"] --> VN["verify()"]
    end
    
    STITCH["compose()<br/>Stitch sub-proofs<br/>Final Lean verification"]
    
    INPUT --> CLASSIFY
    CLASSIFY --> DECOMPOSE
    DECOMPOSE --> SUB1
    DECOMPOSE --> SUB2
    DECOMPOSE --> SUBN
    SUB1 --> STITCH
    SUB2 --> STITCH
    SUBN --> STITCH
    STITCH --> OUTPUT["Output:<br/>Verified theorem<br/>+ proof graph → SurrealDB"]
```

---

## Competitive Analysis: Why This Beats Everything on the Market

| System | Solves | Verifies | Visual | Generalizes | Accumulates | Multi-modal | Open |
|--------|--------|----------|--------|-------------|-------------|-------------|------|
| **Wolfram Alpha** | Symbolic engine | ✗ (closed) | limited | ✗ math only | ✗ | ✗ | ✗ |
| **Symbolab** | LLM steps | ✗ | ✗ | ✗ math only | ✗ | partial | ✗ |
| **Photomath** | Image OCR | ✗ | ✗ | ✗ math only | ✗ | image→math | ✗ |
| **Desmos** | Graphing | ✗ | ✓ graphs | ✗ math only | ✗ | ✗ | partial |
| **GeoGebra** | Geometry | ✗ | ✓ geometry | ✗ math only | ✗ | ✗ | partial |
| **MathCode** | Lean proofs | ✓ Lean | ✗ | ✗ math only | partial (vault) | ✗ | ✓ |
| **Khan Academy** | Teaching | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| **ChatGPT/o1** | LLM guess | ✗ | ✗ | ✓ any text | ✗ | ✓ | ✗ |
| **This Engine** | **SymPy+Desmos+Wolfram+NIM+Lean** | **✓ machine proof** | **✓ Desmos+GeoGebra** | **✓ any grammar** | **✓ grows forever** | **✓ text+image+PDF** | **✓** |

**Nobody has all five**: (1) symbolic computation (SymPy), (2) interactive graphs (Desmos/GeoGebra), (3) general knowledge (Wolfram), (4) verified proofs (Lean 4), and (5) a growing theorem graph (SurrealDB). Each competitor has at most two.

**Our moat**: The verify loop + the tool arsenal. Every problem routes to the right backend — algebraic problems hit SymPy for exact solutions, geometry hits GeoGebra for constructions, EVERY problem gets a Desmos graph. Then Lean verifies whatever can be formalized. Then the proof goes into SurrealDB. The system gets stronger with every use.

### Tool Routing Decision Tree

```mermaid
graph TB
    INPUT["Input Problem"]
    CLASSIFY["classify()"]
    
    INPUT --> CLASSIFY
    
    CLASSIFY -->|"Algebra · Calculus · ODE · Linear Algebra"| SYMPY["SymPy<br/>symbolic solve, integrate, dsolve"]
    CLASSIFY -->|"All problems"| DESMOS["Desmos<br/>interactive graph<br/>(always generated)"]
    CLASSIFY -->|"Geometry · Constructions"| GEOGEBRA["GeoGebra<br/>interactive geometry"]
    CLASSIFY -->|"General knowledge"| WOLFRAM["Wolfram Alpha<br/>computational knowledge"]
    CLASSIFY -->|"Numerical · Matrix · Optimization"| OCTAVE["GNU Octave<br/>numerical methods"]
    CLASSIFY -->|"Proofs · Decomposition · Explanation"| NIM["DSPy + NVIDIA NIM<br/>LLM generation"]
    
    SYMPY --> VERIFY["Lean 4<br/>verify (when possible)"]
    NIM --> VERIFY
    OCTAVE --> VERIFY
    
    DESMOS --> COMPOSE["compose()<br/>dual output: fast + step-by-step"]
    GEOGEBRA --> COMPOSE
    WOLFRAM --> COMPOSE
    VERIFY --> COMPOSE
    
    COMPOSE --> OUTPUT["Output:<br/>{ fast, step_by_step, graphs, proofs }"]
```

---

## Robust Math Processing Pipeline

This pipeline handles everything from `2+2` to advanced engineering mathematics (PDEs, complex analysis, graph theory, topology, abstract algebra).

### Stage 0: Input → AST

Any format → universal AST. This is already working at `src/parser.rs`.

### Stage 1: classify() — What kind of problem?

```
Input AST
  → extract structural features (operators, domains, patterns)
  → DSPy signature: "Classify this math problem"
  → Output: ProblemType + Difficulty

ProblemType variants:
  Arithmetic | Algebra | LinearAlgebra | Calculus
  | DiffEq | ComplexAnalysis | RealAnalysis
  | GraphTheory | Topology | AbstractAlgebra
  | NumberTheory | Probability | Statistics
  | Optimization | NumericalMethods
```

### Stage 2: decompose() — Break into sub-problems

Hard problems are rarely solved in one shot. MathCode's tree-of-subgoals approach:

```
Theorem: "Every continuous function on [a,b] attains its maximum"
  ├── Lemma 1: [a,b] is compact
  │   ├── Sub-lemma 1a: [a,b] is closed
  │   └── Sub-lemma 1b: [a,b] is bounded
  ├── Lemma 2: continuous image of compact set is compact
  └── Lemma 3: compact subset of ℝ has a maximum

Each lemma = independent verify loop.
Proved lemmas → stitched → final theorem.
```

DSPy drives the decomposition strategy. Lean verifies each piece. The compose step stitches them back together.

### Stage 3: retrieve() — Find relevant theorems

Before generating, we search SurrealDB for:
1. **Exact matches**: Has this exact theorem been proved before?
2. **Vector search**: Semantically similar theorems (embeddings)
3. **Dependency graph**: Theorems this problem's domain typically depends on
4. **Mathlib search**: Known lemmas from Lean's standard math library (via leansearch.net / Loogle)

```
SELECT * FROM theorem
WHERE domain = $domain
  AND vector::similarity::cosine(embedding, $query_embedding) > 0.8
  AND ¬(dependencies CONTAINS $problem_id)
ORDER BY used_count DESC
LIMIT 10;
```

### Stage 4: generate() → verify() → correct (the loop)

```
for attempt in 0..k:
    proof = dspy.generate(
        problem = ast,
        retrieved_theorems = ctx,
        previous_errors = errors,  // empty on first attempt
        strategy = "tactic_style" | "term_style",
    )
    
    result = lean.verify(proof)
    
    if result.verified:
        store_in_db(proof, dependencies)
        return Success(proof)
    
    errors = result.errors  // "type mismatch at line 12: expected ℝ, got ℕ"
    
return PartialSuccess(best_attempt, errors)
```

### Stage 5: compose() — Stitch verified sub-proofs

When decompose() produces multiple sub-goals, compose() does:
1. Collect all verified sub-proofs
2. Generate the top-level proof that references them
3. Final Lean verification of the complete proof
4. Store in SurrealDB with edges to all sub-proofs

This is MathCode's "stitch" phase — the skeleton filled in with proven bodies.

### Stage 6: Output

```
{
  "verified": true,
  "problem": "∫₀^∞ e^(-x²) dx",
  "result": "√π / 2",
  "proof_graph": {
    "theorem": "gaussian_integral",
    "depends_on": ["error_function", "polar_coordinates", "fubini"],
    "lean_code": "theorem gaussian_integral : ∫ x:ℝ, ..."
  },
  "explanation": "Step 1: Square the integral..."  // from DSPy Explain module
}
```

---

## Goals / Non-Goals

**Goals:**
- Single Rust binary with statically linked Lean 4 verification
- Multi-modal input: text, LaTeX, image (OCR), PDF
- Pure functional pipeline: `parse >>= classify >>= decompose >>= retrieve >>= (generate ⇄ verify) >>= compose`
- DSPy generation via HTTP bridge to existing Python kernel, with correction loop
- Theorem accumulation in SurrealDB as a growing knowledge graph
- Streaming SSE for progressive pipeline results
- Handles problems from arithmetic through advanced engineering mathematics

**Non-Goals:**
- Replacing the Python DSPy kernel (consume it as a service)
- Building a full Lean proof generator (rely on DSPy for proof generation, Lean for verification)
- Real-time collaborative editing
- Mobile client (the React frontend at `apps/web/` handles that)

## Decisions

### Decision 1: Rust as host language (over Clojure, Go, Nim)

**Rationale**: Rust is the convergence point for every dependency:
- `tree-sitter` grammars are Rust-first
- SurrealDB embedded mode is Rust
- Lean 4 FFI goes through C, and Rust's `bindgen`/`cc` crate is the best C FFI tooling available (proven by crush PR#120)
- `axum` + `tokio` provide HTTP/WS/SSE with zero-cost async

**Alternatives considered**:
- **Clojure**: Immutability and code-as-data are philosophically correct, but JNI → C FFI for Lean adds unacceptable friction. GraalVM native-image for single binary has limitations with C interop.
- **Go**: Single binary is easy, but lacks algebraic types for AST pattern matching. C FFI through cgo has performance cliffs. No `tree-sitter` first-class support.
- **Nim**: Compiles to C (good), metaprogramming (good), but ecosystem too small, no algebraic types, no precedent for Lean integration.

### Decision 2: Lean via subprocess first, static FFI later

**Rationale**: The subprocess approach (`std::process::Command`) works today with zero build complexity. It writes `.lean` files to temp, runs `lean`, parses stdout/stderr. This is the fast path to value.

The static FFI path (crush PR pattern: `lake build` → `libverifier.a` → `cc::Build` in `build.rs` → linked into binary) comes later for sub-millisecond verification latency.

**Trade-off**: Subprocess adds ~200ms per verification. Acceptable for the correction loop (3 retries max). Static FFI removes this overhead when latency matters.

### Decision 3: Universal AST with `#[serde(tag = "domain")]`

**Rationale**: A single `Node` enum with variants for `Math`, `Layout`, `Typography`, `Design` means the entire pipeline is domain-agnostic. Adding a new domain adds a variant — the parser, verifier, and generator dispatch on `domain`. Each domain has its own tree-sitter grammar, Lean theorems, and DSPy prompts, but the engine is unchanged.

**Trade-off**: The `Node` enum will grow. This is acceptable — the number of domains is small (<10) and the alternatives (trait objects, dynamic dispatch, separate pipelines per domain) add complexity without benefit at this scale.

### Decision 4: SurrealDB embedded (not PostgreSQL)

**Rationale**: SurrealDB compiles into the Rust binary (no external service), supports graph edges natively (theorem dependencies), has built-in vector search (theorem retrieval), and uses SurrealQL which is closer to the domain than SQL. No separate database to install.

**Trade-off**: Smaller ecosystem than PostgreSQL. The existing Python API uses PostgreSQL via SQLAlchemy — we keep that for the user/auth data. The theorem store is separate, purpose-built.

### Decision 5: DSPy bridge via HTTP (not PyO3)

**Rationale**: The Python kernel already has auth, session management, database, and DSPy module configuration. Embedding Python via PyO3 would duplicate this or require complex state sharing. HTTP is the simplest integration — the Rust engine is a client to the Python service.

**Trade-off**: Network overhead per DSPy call (~1ms localhost). Acceptable given LLM latency dominates (~1000ms). If latency becomes critical, PyO3 can replace the HTTP bridge for the subset of calls that don't need the full FastAPI stack.

### Decision 6: Correction loop bounded at k=3

**Rationale**: Each DSPy call costs LLM tokens. Each Lean verification costs CPU. Bounding at 3 retries prevents runaway loops. The user receives the best attempt (even if unverified) with all error diagnostics.

### Decision 7: tree-sitter grammars loaded at runtime (not compiled in)

**Rationale**: tree-sitter grammars compile to `.so`/`.dylib` shared objects. Loading them at runtime means adding a new domain (e.g., `layout.grammar`) is a file drop — no rebuild. The engine discovers grammars from `grammars/` directory.

### Decision 9: Tool routing with dual output

**Rationale**: Every math problem benefits from multiple perspectives — the exact symbolic answer (SymPy), the visual graph (Desmos), and the verified proof (Lean). Routing to the right tool per problem type gives the best of all worlds. The dual output pattern (fast solution first, then full step-by-step) ensures instant gratification while still providing deep learning value.

**Tool selection logic**:
| Problem Type | Primary Tool | Always |
|-------------|-------------|--------|
| Algebra, Equation Solving | SymPy `solve()` | Desmos graph |
| Calculus, Integration | SymPy `integrate()` | Desmos graph |
| Differential Equations | SymPy `dsolve()` | Desmos graph |
| Linear Algebra, Matrices | SymPy + Octave `eig()` | Desmos graph |
| Geometry, Constructions | GeoGebra applet | Desmos graph |
| General Knowledge | Wolfram Alpha API | — |
| Proofs, Theorems | DSPy/NIM → Lean 4 | — |
| Numerical Methods | GNU Octave | Desmos graph |

**Dual output structure**:
```json
{
  "fast": {
    "answer": "x = -1",
    "verified": true,
    "tools_used": ["sympy"],
    "graph_url": "https://www.desmos.com/calculator/abc123"
  },
  "step_by_step": [
    { "index": 1, "text": "Recognize quadratic form...", "tool": "dspy", "verified": false },
    { "index": 2, "text": "Discriminant Δ = 0", "tool": "sympy", "result": 0, "verified": false },
    { "index": 3, "text": "x = -b/(2a) = -1", "tool": "sympy", "result": -1, "verified": false },
    { "index": 4, "text": "Verify: (-1)² + 2(-1) + 1 = 0 ✓", "tool": "lean", "verified": true, "proof_id": "uuid" }
  ],
  "graphs": {
    "desmos": { "state": {...}, "screenshot_url": "..." }
  }
}
```

## Risks / Trade-offs

- **Lean toolchain required**: The engine depends on `lean` being installed on the host. Mitigation: graceful degradation — verification step returns `unavailable` rather than crashing. The `setup.sh` installs elan automatically.
- **Mathlib import latency**: Importing Mathlib adds ~90s cold start. Mitigation: MathCode's persistent REPL pattern — keep a warm Lean server process for sub-second checks. For the subprocess approach, use lightweight theorems that don't require Mathlib initially.
- **DSPy Python dependency**: The engine needs the Python kernel running. Mitigation: `generate` step is optional; parse + verify work standalone. Future: PyO3 embedding for core DSPy calls.
- **Theorem store growth**: The theorem graph grows unboundedly. Mitigation: SurrealDB's native graph queries scale well; archive policy can prune unused theorems after N days.
- **Image OCR quality**: Tesseract OCR on handwritten math is poor. Mitigation: vision LLM is the primary path; Tesseract is fallback. Flag images as `ocr_confidence: low` when accuracy is suspect.
- **Decomposition quality**: DSPy may produce bad sub-goal splits. Mitigation: Lean will catch unprovable sub-goals; the system falls back to direct proof generation with full context.

## Open Questions

1. **Vision LLM**: Which model? GPT-4V via OpenAI API, or local model? Decision deferred — the multi-modal input spec supports any backend via the DSPy bridge.
2. **Proof format**: Should DSPy generate tactic-style proofs (`by\n  intro x\n  ...`) or term-style (`λ x => ...`)? Start with tactic-style (easier for LLMs, more readable), support both.
3. **Grammar packaging**: Should grammars be compiled at build time (via `cc` crate) or loaded as `.dylib` at runtime? Runtime loading gives flexibility; build-time gives single-binary purity. Start with runtime, evaluate.
4. **Mathlib scope**: Should we ship a pre-built Mathlib cache to avoid the ~90s cold start? Lean for: deterministic builds, smaller binary. Against: 2+ GB of olean files.
