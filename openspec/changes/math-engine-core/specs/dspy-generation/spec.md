## ADDED Requirements

### Requirement: Call Python DSPy kernel
The system SHALL send parsed AST context to the existing Python FastAPI kernel at `POST /kernel/run/text` as an HTTP request, receiving a structured DSPy response with mode-specific output fields.

#### Scenario: Explain mode call
- **WHEN** AST mode is `explain` and DSPy request is sent
- **THEN** response SHALL contain `{ topic, difficulty, plain_summary, steps, key_concepts, latex_normalized }`

#### Scenario: Tutor mode call
- **WHEN** AST mode is `tutor` and DSPy request includes session history
- **THEN** response SHALL contain `{ assessment, response, next_hint, follow_up_question, mastery_signal }`

#### Scenario: Check mode call
- **WHEN** AST mode is `check` with a student solution
- **THEN** response SHALL contain `{ is_correct, score, errors, correct_solution, feedback, concepts_to_review }`

### Requirement: Generate Lean proof via DSPy
The system SHALL include a `generate_proof` mode where the DSPy prompt requests a complete Lean 4 proof (not `sorry`) for the given theorem statement, receiving the proof block as a string.

#### Scenario: Proof generation request
- **WHEN** DSPy is called with `mode: "generate_proof"` and a Lean theorem statement
- **THEN** response SHALL contain a `proof: String` field with valid Lean 4 tactic block or proof term

### Requirement: Retry with verification feedback
The system SHALL, when verification fails, pass the `ProofState.errors` array back to DSPy as `verification_errors` in the next generation request. Generation SHALL stop after `k` retries (configurable, default 3).

#### Scenario: Retry on type mismatch
- **WHEN** Lean reports `type mismatch` and retry count < `k`
- **THEN** a new DSPy request SHALL be sent with `verification_errors: ["type mismatch, expected Nat, got String"]`
- **THEN** if retry count reaches `k`, the pipeline SHALL return the last error without further retries

### Requirement: Generation is optional in pipeline
The system SHALL allow the pipeline to run without DSPy generation (parse + verify only) and without verification (parse + generate only). The user SHALL control this via the API request fields.

#### Scenario: Verify-only pipeline
- **WHEN** API request includes `"pipeline": ["parse", "verify"]`
- **THEN** generation step SHALL be skipped and `ProofState` SHALL be populated

#### Scenario: Generate-only pipeline
- **WHEN** API request includes `"pipeline": ["parse", "generate"]`
- **THEN** verification step SHALL be skipped and DSPy result SHALL be returned unverified
