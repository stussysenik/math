## ADDED Requirements

### Requirement: Generate Lean theorem from AST
The system SHALL convert a `MathNode` containing an equation (with `=`) into a Lean 4 theorem statement of the form `theorem auto_generated : <left> = <right> := by\n  sorry`.

#### Scenario: Equation generates theorem
- **WHEN** AST contains `latex: "x^2 + 1 = 0"`
- **THEN** generated Lean code SHALL contain `theorem auto_generated : x^2 + 1 = 0 :=`

### Requirement: Compile-check Lean code
The system SHALL write the generated Lean code to a unique temp file, invoke `lean` on it, and return `verified: true` only when `lean` exits with code 0 and produces no errors.

#### Scenario: Well-typed theorem compiles
- **WHEN** Lean code is `theorem triv : 1 = 1 := by rfl`
- **THEN** `ProofState.verified` SHALL be `true` and `ProofState.errors` SHALL be empty

#### Scenario: Ill-typed theorem fails
- **WHEN** Lean code is `theorem bad : 1 = "hello" := by rfl`
- **THEN** `ProofState.verified` SHALL be `false` and `ProofState.errors` SHALL contain error diagnostics

### Requirement: Attach proof state to AST
The system SHALL attach the `ProofState` (verified, theorem_name, lean_code, errors) to the `MathNode.proof` field in the AST for every math node that undergoes verification.

#### Scenario: Proof attached after verification
- **WHEN** `verify(ctx)` is called on a math AST
- **THEN** the root `MathNode.proof` SHALL be `Some(ProofState { ... })`

### Requirement: Distinguish sorry from real proof
The system SHALL treat a theorem containing `sorry` as unverified (`verified: false`). Only theorems where Lean accepts all proof terms without `sorry`, `admit`, or `axiom` SHALL receive `verified: true`.

#### Scenario: Sorry flagged as unverified
- **WHEN** Lean code compiles but contains `sorry`
- **THEN** `ProofState.verified` SHALL be `false` with error "proof incomplete: sorry found"

### Requirement: Correction loop on failure
The system SHALL expose verification errors in a format consumable by the DSPy generation layer, enabling at most `k` retry attempts where each retry receives the prior error diagnostics.

#### Scenario: Error propagated for retry
- **WHEN** Lean reports `type mismatch, expected Nat, got String`
- **THEN** `ProofState.errors` SHALL contain this message verbatim
