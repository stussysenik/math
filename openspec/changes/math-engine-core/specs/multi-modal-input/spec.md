## ADDED Requirements

### Requirement: Image is the primary input modality
The system SHALL treat image upload as the default input path (90% of use cases). The image pipeline SHALL be the most optimized, lowest-latency path. Text input is a fallback, not the primary interface.

#### Scenario: Image upload is default
- **WHEN** user accesses the engine
- **THEN** the primary UI affordance SHALL be image capture/upload, with text input as secondary

#### Scenario: Phone photo of textbook problem
- **WHEN** a photo of a textbook problem (Kreyszig, Riley/Hobson/Bence, etc.) is uploaded
- **THEN** the system SHALL extract the math content and return a verified solution with step-by-step learning walkthrough

### Requirement: Vision LLM extracts LaTeX from images
The system SHALL, when a vision-capable LLM backend is configured (NVIDIA NIM vision or GPT-4V), send the image bytes and receive back extracted LaTeX in standard math notation, preserving all mathematical structure.

#### Scenario: Extracted LaTeX flows into standard pipeline
- **WHEN** vision LLM returns LaTeX `\frac{\partial u}{\partial t} = \alpha \frac{\partial^2 u}{\partial x^2}`
- **THEN** the extracted LaTeX SHALL be fed directly into `parse()` and proceed through the full pipeline

#### Scenario: Image contains PDE from Kreyszig
- **WHEN** image shows "Solve the heat equation ∂u/∂t = α ∂²u/∂x² with u(0,t)=u(L,t)=0"
- **THEN** vision extraction SHALL capture the PDE, boundary conditions, and initial condition as structured LaTeX

### Requirement: Graceful degradation when vision LLM unavailable
The system SHALL return basic image metadata (dimensions, format) and a "vision backend unavailable" message when no vision LLM is configured, allowing the pipeline to still respond rather than error.

#### Scenario: No vision LLM configured
- **WHEN** image is uploaded but no `VISION_MODEL` env var is set
- **THEN** response SHALL include `image_meta` with dimensions and format, and `extraction_status: "unavailable"`

### Requirement: Image dimension detection from magic bytes
The system SHALL detect image format (PNG, JPEG, GIF, WebP) and extract pixel dimensions from file headers without decoding the full image.

#### Scenario: PNG dimensions detected
- **WHEN** PNG bytes with IHDR chunk are processed
- **THEN** `image_meta` SHALL contain `{ width, height, format: "png", size_bytes }`

#### Scenario: JPEG dimensions detected
- **WHEN** JPEG bytes with SOF0 marker are processed
- **THEN** `image_meta` SHALL contain `{ width, height, format: "jpeg", size_bytes }`

### Requirement: Multipart file upload endpoint
The system SHALL accept image uploads via `POST /pipeline/image` as `multipart/form-data` with a `file` field, returning the full pipeline output.

#### Scenario: Upload PNG image
- **WHEN** `POST /pipeline/image` with multipart file field
- **THEN** response SHALL contain the full pipeline output with `image_meta` populated
