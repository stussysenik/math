## ADDED Requirements

### Requirement: Dual output modes in every response
The system SHALL return every solution in two modes: `fast` (the direct answer in minimal form) and `step_by_step` (a first-principles walkthrough with every intermediate step shown).

#### Scenario: Fast mode returns minimal verified answer
- **WHEN** problem is `solve x^2 + 2x + 1 = 0`
- **THEN** `fast` output SHALL contain `{ answer: "x = -1", verified: true, graph_url: "..." }`

#### Scenario: Step-by-step mode returns full walkthrough
- **WHEN** problem is `solve x^2 + 2x + 1 = 0`
- **THEN** `step_by_step` output SHALL contain at least these steps:
  1. Recognize quadratic form `ax^2 + bx + c = 0` with `a=1, b=2, c=1`
  2. Compute discriminant `Δ = b^2 - 4ac = 4 - 4 = 0`
  3. Since `Δ = 0`, there is one repeated root
  4. Apply formula `x = -b/(2a) = -2/2 = -1`
  5. Verify by substitution: `(-1)^2 + 2(-1) + 1 = 1 - 2 + 1 = 0 ✓`
  Each step SHALL include tool provenance and verification status.

### Requirement: Step annotations with tool provenance
The system SHALL annotate each step in the step-by-step output with: which tool produced the computation (`sympy`, `desmos`, `wolfram`, `octave`, `dspy`, `lean`), whether it was machine-verified, and (for Lean-verified steps) a link to the proof.

#### Scenario: SymPy step annotation
- **WHEN** SymPy computes `discriminant = 0`
- **THEN** the step SHALL include `{ tool: "sympy", operation: "discriminant", result: 0, verified: false, note: "symbolic computation" }`

#### Scenario: Lean-verified step annotation
- **WHEN** Lean verifies the factorization `(x+1)^2`
- **THEN** the step SHALL include `{ tool: "lean", operation: "factor", result: "(x+1)^2", verified: true, proof_id: "uuid" }`

### Requirement: Embedded graphs in step-by-step output
The system SHALL include at least one Desmos graph in every step-by-step math response, positioned at the relevant step. For geometry problems, SHALL include a GeoGebra construction.

#### Scenario: Graph at discriminant step
- **WHEN** step-by-step reaches the discriminant computation for `x^2 + 2x + 1 = 0`
- **THEN** a Desmos graph SHALL be embedded showing the parabola intersecting the x-axis at `x = -1`

#### Scenario: Geometry construction for triangle problem
- **WHEN** problem is "prove the Pythagorean theorem for a right triangle"
- **THEN** a GeoGebra embed SHALL be included with an interactive right triangle construction

### Requirement: Streaming step-by-step via SSE
The system SHALL emit steps progressively via Server-Sent Events as they are computed, allowing the UI to render the explanation as it builds.

#### Scenario: SSE step emission
- **WHEN** `POST /pipeline/stream` is called with a math problem
- **THEN** SSE events SHALL be emitted in order:
  1. `{ "stage": "classify", "data": { "type": "Algebra.Quadratic" } }`
  2. `{ "stage": "step", "data": { "index": 1, "text": "Recognize quadratic form...", "tool": "dspy" } }`
  3. `{ "stage": "step", "data": { "index": 2, "text": "Compute discriminant...", "tool": "sympy", "graph_url": "..." } }`
  4. ...remaining steps...
  5. `{ "stage": "complete", "data": { "fast": {...}, "step_by_step": [...] } }`

### Requirement: Fast mode always available first
The system SHALL compute and return the `fast` solution before beginning the full `step_by_step` explanation, ensuring the user gets the answer as quickly as possible.

#### Scenario: Fast answer delivered before steps
- **WHEN** pipeline processes `solve x^2 = 4`
- **THEN** the SSE stream SHALL emit the `fast` result within the first 2 events, then continue with step-by-step events

#### Scenario: Non-streaming endpoint returns both
- **WHEN** `POST /pipeline/run` is called (non-streaming)
- **THEN** response SHALL contain both `fast` and `step_by_step` fields in the final JSON
