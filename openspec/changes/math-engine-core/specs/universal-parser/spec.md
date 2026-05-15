## ADDED Requirements

### Requirement: Auto-detect input format
The system SHALL detect whether raw input is LaTeX, plain text, image bytes, or PDF bytes by inspecting content signatures and filename extensions.

#### Scenario: LaTeX detection
- **WHEN** input contains `\frac`, `\int`, `\sum`, `$$`, or `$` delimiters
- **THEN** format SHALL be classified as `latex`

#### Scenario: Plain text detection
- **WHEN** input contains no LaTeX commands or binary signatures
- **THEN** format SHALL be classified as `text`

#### Scenario: Image detection by magic bytes
- **WHEN** input bytes start with PNG (`\x89PNG`), JPEG (`\xff\xd8`), or GIF (`GIF89a`) signatures
- **THEN** format SHALL be classified as `image_ocr`

#### Scenario: PDF detection by magic bytes
- **WHEN** input bytes start with `%PDF`
- **THEN** format SHALL be classified as `pdf_extract`

### Requirement: LaTeX tokenization
The system SHALL tokenize LaTeX input into a flat token stream where backslash-commands, numbers, variables, and operators are individual tokens.

#### Scenario: Tokenize fraction expression
- **WHEN** input is `\frac{a}{b}`
- **THEN** tokens SHALL include `\frac`, `{`, `a`, `}`, `{`, `b`, `}` in order

#### Scenario: Tokenize integral expression
- **WHEN** input is `\int_0^\infty e^{-x} dx`
- **THEN** tokens SHALL include `\int`, `_`, `0`, `^`, `\infty`

### Requirement: Token classification
The system SHALL classify each token into a `MathKind` variant: `Fraction`, `Sqrt`, `Integral`, `Sum`, `Product`, `Limit`, `Greek`, `Number`, `Variable`, `Operator`, `Delimiter`, `Subscript`, `Superscript`, `Word`, or `Unknown`.

#### Scenario: Classify LaTeX command
- **WHEN** token is `\frac`
- **THEN** kind SHALL be `Fraction`

#### Scenario: Classify number
- **WHEN** token matches `[0-9]+(?:\.[0-9]*)?`
- **THEN** kind SHALL be `Number`

#### Scenario: Classify single letter
- **WHEN** token is a single ASCII letter
- **THEN** kind SHALL be `Variable`

### Requirement: AST construction
The system SHALL wrap classified tokens in a `Node::Math(MathNode)` tree with `kind: Expression`, producing a typed AST with `domain: "math"`.

#### Scenario: Parse yields typed AST
- **WHEN** `parse("\frac{a}{b}")` is called
- **THEN** result SHALL be `AstContext { input_format: latex, root: Node::Math { kind: Expression, children: [Fraction, Delimiter, Variable, Delimiter, Delimiter, Variable, Delimiter] } }`

### Requirement: Serialize AST to JSON
The system SHALL serialize any `Node` tree to JSON with `serde`, using `domain` as a tag field, `kind` as a snake_case string, and omitting empty `children` and `proof` arrays.

#### Scenario: Serialize fraction AST
- **WHEN** AST with `Node::Math(MathNode { kind: Fraction, value: Some("\frac"), .. })` is serialized
- **THEN** JSON SHALL contain `{"domain":"math","kind":"fraction","value":"\\frac"}`
