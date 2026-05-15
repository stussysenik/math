## 1. Image Pipeline (primary input — 90% of use cases)

- [ ] 1.1 Add `image_meta` field to `AstContext` with `ImageMeta { width, height, format, size_bytes }`
- [ ] 1.2 Create `src/extract.rs` — detect image format from magic bytes (PNG, JPEG, GIF, WebP), extract dimensions from headers
- [ ] 1.3 Create `src/extract.rs` — `extract_from_image(bytes, filename) -> AstContext` returning metadata + placeholder text
- [ ] 1.4 Add `POST /pipeline/image` endpoint accepting `multipart/form-data` file upload
- [ ] 1.5 Wire image pipeline: `extract_from_image()` → `parse()` → `verify()` → `generate()` → dual output
- [ ] 1.6 Stub for vision LLM extraction — configurable via `VISION_MODEL` env var, defaults to "unavailable" with graceful degradation
- [ ] 1.7 Test: `curl -F "file=@problem.png" localhost:3001/pipeline/image` returns full pipeline output

## 2. Step-by-Step Learning Output (pair-mathematics)

- [ ] 2.1 Add `Step` struct to `src/ast.rs` with fields: `index`, `text`, `tool`, `operation`, `result`, `definitions`, `theorems`, `verified`, `graph_url`
- [ ] 2.2 Add `Definition { term, meaning }` struct — each step references relevant definitions
- [ ] 2.3 Add `PipelineOutput { fast: FastAnswer, step_by_step: Vec<Step>, graphs: Vec<GraphEmbed> }` struct
- [ ] 2.4 Add `FastAnswer { answer, verified, tools_used, graph_url }` struct
- [ ] 2.5 Build step-by-step from pipeline stages: classify output → Step 1, verify output → Step N (with Lean status), DSPy output → explanation steps
- [ ] 2.6 Test: pipeline response includes both `fast` (immediate answer) and `step_by_step` (full learning walkthrough)

## 3. DSPy Bridge (close the verify loop)

- [ ] 3.1 Add `reqwest` to `Cargo.toml` for HTTP calls to Python kernel
- [ ] 3.2 Implement `generate()` in `src/generate.rs` — POST to `http://localhost:8000/kernel/run/text` with parsed AST
- [ ] 3.3 Parse DSPy response into `Step` structs for explain/tutor/check modes
- [ ] 3.4 Implement correction loop: on Lean verification failure, pass errors back to DSPy as `verification_errors` and retry (k=3)
- [ ] 3.5 DSPy proof generation mode: request Lean 4 proof block, verify, retry on failure
- [ ] 3.6 Test: text input → DSPy generates explanation → Lean verifies → output includes verification status

## 4. Desmos Graph Generation

- [ ] 4.1 Generate Desmos calculator state JSON for any function/equation in the AST
- [ ] 4.2 Embed graph URL in `Step.graph_url` at the relevant step
- [ ] 4.3 Always include at least one Desmos graph in every math response
- [ ] 4.4 Test: pipeline output for `x^2 + 2x + 1 = 0` includes Desmos graph state

## 5. Theorem Store (SurrealDB)

- [ ] 5.1 Add `surrealdb` to `Cargo.toml` with embedded mode
- [ ] 5.2 Define `theorem` table schema: `name`, `statement`, `proof`, `domain`, `dependencies` (edges), `created_at`
- [ ] 5.3 Persist verified theorems after successful Lean compilation
- [ ] 5.4 Query relevant theorems by domain and vector similarity before DSPy generation
- [ ] 5.5 Test: verified theorem appears in DB; subsequent query retrieves it

## 6. Frontend Integration

- [ ] 6.1 Update React frontend at `apps/web/` to call `math-engine:3001` instead of Python kernel directly
- [ ] 6.2 Add image upload UI (camera + file picker) as primary input mode
- [ ] 6.3 Render step-by-step output with expandable definitions, theorem links, and embedded Desmos graphs
- [ ] 6.4 Stream SSE events from `/pipeline/stream` for progressive step rendering
- [ ] 6.5 Test: upload photo of textbook problem → see progressive steps with definitions and graph

## 7. Lean Static FFI (performance)

- [ ] 7.1 Create `lean/` directory with Lake project (lakefile.toml, lean-toolchain)
- [ ] 7.2 Write `lean/Verifier.lean` — expose `verify_theorem` over C FFI with `@[export]`
- [ ] 7.3 Add `build.rs` invoking `lake build` and linking static `.a` archive (crush PR pattern)
- [ ] 7.4 Replace subprocess call in `verify.rs` with direct FFI call
- [ ] 7.5 Benchmark: subprocess (~200ms) vs FFI (<1ms) verification latency
