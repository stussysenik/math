## ADDED Requirements

### Requirement: Classify and route problems to computational backends
The system SHALL classify the parsed math problem by type and route it to the most appropriate computational backend: SymPy for symbolic algebra/calculus/ODEs, Desmos for interactive graphs, GeoGebra for geometry, Wolfram Alpha for general computational knowledge, and GNU Octave for numerical methods.

#### Scenario: Algebraic equation routes to SymPy
- **WHEN** problem is classified as `Algebra` or `EquationSolving`
- **THEN** the system SHALL invoke SymPy's `solve()` and include the symbolic solution in the output

#### Scenario: Definite integral routes to SymPy calculus
- **WHEN** problem is classified as `Calculus` with an integral
- **THEN** the system SHALL invoke SymPy's `integrate()` and return the exact symbolic result

#### Scenario: Differential equation routes to SymPy ODE
- **WHEN** problem is classified as `DiffEq` with an ODE
- **THEN** the system SHALL invoke SymPy's `dsolve()` and return the general solution

#### Scenario: Geometric construction routes to GeoGebra
- **WHEN** problem involves geometric construction (triangle, circle, angle)
- **THEN** the system SHALL generate a GeoGebra applet embed URL with the construction

### Requirement: Desmos graph generation for every solution
The system SHALL generate a Desmos graph for EVERY math problem that has a graphical interpretation, embedding it as a URL or base64 screenshot in the response.

#### Scenario: Function plot via Desmos
- **WHEN** problem involves a function `f(x)`
- **THEN** output SHALL include a Desmos API state with `setExpression({ latex: 'f(x)', ... })` that renders the graph

#### Scenario: Equation solution plot via Desmos
- **WHEN** problem is `x^2 + 2x + 1 = 0`
- **THEN** output SHALL include a Desmos graph showing both sides of the equation and the intersection point at `x = -1`

#### Scenario: Desmos screenshot for offline use
- **WHEN** a Desmos graph state is generated
- **THEN** the system SHALL also produce a PNG screenshot via `calculator.asyncScreenshot()` for embedding in non-JS contexts

### Requirement: Wolfram Alpha API integration (optional)
The system SHALL, when a Wolfram Alpha AppID is configured, query the Wolfram Alpha Full Results API with the problem input and extract structured pod data (plaintext, image, MathML) for inclusion in the response.

#### Scenario: Wolfram query for general knowledge
- **WHEN** problem is "population of France" and Wolfram AppID is set
- **THEN** the API SHALL be queried with `format=plaintext,image` and the Result pod SHALL be included in output

#### Scenario: Wolfram unavailable gracefully degrades
- **WHEN** Wolfram AppID is not configured or API is unreachable
- **THEN** the system SHALL skip the Wolfram backend and proceed with other available tools

### Requirement: GNU Octave for numerical methods
The system SHALL, when GNU Octave is installed on the host, invoke it via subprocess for numerical computation: matrix operations, numerical integration, ODE solving, optimization.

#### Scenario: Matrix eigenvalues via Octave
- **WHEN** problem involves a matrix and requires eigenvalues
- **THEN** the system SHALL invoke Octave `eig()` and return the numerical eigenvalues

#### Scenario: Octave unavailable gracefully degrades
- **WHEN** Octave binary is not found on PATH
- **THEN** the system SHALL fall back to SymPy for numerical approximation or mark the numerical result as unavailable

### Requirement: Tool results annotated in output
The system SHALL annotate every piece of output with its provenance — which tool produced it and whether it was verified by Lean.

#### Scenario: Tool provenance in step-by-step output
- **WHEN** a step uses SymPy to simplify an expression
- **THEN** that step SHALL be annotated with `{ tool: "sympy", verified: false }` (or `verified: true` if Lean checked it)

#### Scenario: Lean cannot verify tool output
- **WHEN** a SymPy/Octave/Wolfram result cannot be expressed as a Lean theorem
- **THEN** the output SHALL be marked `verified: false` with explanation "numerical/symbolic result — formal verification not available for this backend"

### Requirement: Desmos and GeoGebra embeddings in API responses
The system SHALL include embeddable graph data in API responses: a Desmos calculator state object (for `setState()`), a GeoGebra applet URL with base64-encoded construction, and a PNG screenshot URL for static contexts.

#### Scenario: API response includes graph data
- **WHEN** `POST /pipeline/run` completes for a function problem
- **THEN** response SHALL contain `graphs: { desmos: { state: {...}, screenshot_url: "..." }, geogebra: null }`
