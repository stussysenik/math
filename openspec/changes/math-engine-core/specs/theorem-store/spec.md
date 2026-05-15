## ADDED Requirements

### Requirement: Store proved theorems
The system SHALL persist every theorem that passes Lean verification (`verified: true` and no `sorry`) into SurrealDB with fields: `name`, `statement` (raw Lean), `proof` (Lean proof block), `domain` (math/layout/typography/design), `dependencies` (list of theorem IDs it uses), and `created_at`.

#### Scenario: Persist verified theorem
- **WHEN** pipeline produces a verified `ProofState { verified: true, lean_code: "theorem sq_even : ...", ... }`
- **THEN** a new record SHALL be created in SurrealDB table `theorem` with all fields populated

#### Scenario: Do not persist unverified
- **WHEN** pipeline produces `ProofState { verified: false, ... }`
- **THEN** no record SHALL be created in the theorem store

### Requirement: Retrieve relevant theorems by vector search
The system SHALL support vector similarity search over stored theorem statements and names, returning the top-N most relevant theorems for a given query string or AST context.

#### Scenario: Find relevant theorems for equation
- **WHEN** query is `"quadratic equation roots"`
- **THEN** results SHALL include theorems about quadratic formulas, discriminants, and polynomial roots, ranked by relevance

### Requirement: Theorem dependency graph
The system SHALL maintain edges between theorems via the `dependencies` field, enabling graph queries that traverse what each theorem depends on and what depends on it.

#### Scenario: Query theorem dependencies
- **WHEN** querying `theorem:quadratic_formula` with depth 2
- **THEN** result SHALL include the theorem itself, its direct dependencies (e.g., `sqrt_mul_self`), and their dependencies

### Requirement: Domain-filtered queries
The system SHALL filter theorem retrieval by domain (`math`, `layout`, `typography`, `design`), returning only theorems in the specified domain when a filter is applied.

#### Scenario: Query only layout theorems
- **WHEN** domain filter is `layout` and query is `"grid constraints"`
- **THEN** results SHALL only include theorems with `domain: "layout"`
