## ADDED Requirements

### Requirement: Health check endpoint
The system SHALL expose `GET /health` returning `{ status, service, version, uptime_secs }`.

#### Scenario: Health check returns ok
- **WHEN** `GET /health` is called
- **THEN** response SHALL be `200 OK` with `status: "ok"` and `service: "math-engine"`

### Requirement: Parse endpoint
The system SHALL expose `POST /parse` accepting `{ input: String }` and returning `{ context: AstContext }` where `AstContext` contains the parsed AST with `id`, `input_format`, `root`, and `raw`.

#### Scenario: Parse LaTeX to AST JSON
- **WHEN** `POST /parse` with `{"input": "\\frac{a}{b}"}`
- **THEN** response SHALL contain `input_format: "latex"` and a `Node::Math` root with `kind: "expression"`

### Requirement: Full pipeline endpoint
The system SHALL expose `POST /pipeline/run` accepting `{ input: String, pipeline: Option<Vec<String>> }` and returning `{ context: AstContext, pipeline: String }` where the context includes `ProofState` if verification ran.

#### Scenario: Full pipeline returns verified context
- **WHEN** `POST /pipeline/run` with `{"input": "x^2 + 1 = 0"}`
- **THEN** response SHALL contain `root.proof` with `verified` boolean and `lean_code` string

#### Scenario: Custom pipeline steps
- **WHEN** `POST /pipeline/run` with `{"input": "...", "pipeline": ["parse", "verify"]}`
- **THEN** only parse and verify SHALL execute; generation SHALL be skipped

### Requirement: Streaming pipeline via SSE
The system SHALL expose `POST /pipeline/stream` that returns Server-Sent Events (SSE), emitting one event per pipeline stage with the partial `AstContext` at that stage, enabling progressive UI updates.

#### Scenario: Stream parse then verify
- **WHEN** `POST /pipeline/stream` is called
- **THEN** an SSE event `{"stage": "parse", "context": {...}}` SHALL be emitted first
- **THEN** an SSE event `{"stage": "verify", "context": {...}}` SHALL be emitted second
- **THEN** a final SSE event `{"stage": "complete", "context": {...}}` SHALL be emitted

### Requirement: Error responses
The system SHALL return `422 Unprocessable Entity` with a JSON error body when pipeline stages fail, and `400 Bad Request` for malformed input.

#### Scenario: Verification failure
- **WHEN** pipeline verification step fails (Lean exits non-zero)
- **THEN** response SHALL be `422` with `{ error: "verify error: <lean diagnostics>" }`

### Requirement: CORS enabled
The system SHALL accept cross-origin requests from any origin, method, and header for all endpoints.

#### Scenario: CORS preflight
- **WHEN** browser sends `OPTIONS /parse` with `Origin: http://localhost:5000`
- **THEN** response SHALL include `Access-Control-Allow-Origin: *`
